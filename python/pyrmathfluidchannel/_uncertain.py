"""Uncertain-number arguments through the C ``_propagate`` entry points.

A caller-supplied number type has numeric ``nominal`` and ``std_dev`` attributes and the
operators ``+``, ``-`` and ``*``. The library never imports a number package. A call with such
an argument asks C for the value, the gradient and the note, then builds
``value + sum(g[i] * (x[i] - x[i].nominal))`` with the caller's own operators. A caller type
may have a ``covariance(other)`` method; its results give the correlation matrix.
"""

import ctypes as ct
import functools
import warnings
from collections.abc import Callable
from typing import Any, Protocol, cast

from . import _functions
from ._errors import ERRORS, check
from ._functions import (
    FUNCTIONS,
    NOT_UNCERTAIN,
    PART2_FUNCTIONS,
    Barrel,
    Culvert,
    Section,
)
from ._native import LIB, STRUCTS, Detail

# Types that cannot hold an uncertain number: the plain call runs with no attribute lookup.
STRUCTURED = ("section", "culvert")
# Gradient and deviation slots of a structure, in C order (an unused slot is ignored).
SECTION_FIELDS = (
    ("width", ""),
    ("bottom_width", "side_slope"),
    ("side_slope", ""),
    ("diameter", ""),
)
UNAVAILABLE = 2
NEAR_LIMIT = 1


class NearLimitWarning(UserWarning):
    """A propagated input lies at a limit or corner: the first-order result is unreliable."""


def is_uncertain(value: object) -> bool:
    """Return true when the object has the nominal and std_dev attributes."""
    return hasattr(value, "nominal") and hasattr(value, "std_dev")


def reject_batch(values: tuple[object, ...]) -> None:
    """Raise a type error when a batch array holds an uncertain element."""
    for value in values:
        if isinstance(value, (list, tuple)) or type(value).__name__ == "ndarray":
            for element in value:  # type: ignore[attr-defined]
                if is_uncertain(element):
                    message = "uncertain element in a batch array: arrays take plain numbers"
                    raise TypeError(message)


def find_uncertain(args: tuple[object, ...], kwargs: dict[str, object]) -> bool:
    """Return true for an uncertain scalar; raise a type error for an uncertain batch element."""
    values = (*args, *kwargs.values())
    reject_batch(values)
    return any(is_uncertain(value) for value in values)


def failure(kind: int, name: str, reason: str, position: int | None = None) -> Exception:
    """Build the binding error class for a failure that C reported as a note."""
    detail = Detail()
    detail.field, detail.reason = name.encode()[:31], reason.encode()[:127]
    status = kind if position is None else kind + 256 * (position + 1)
    return ERRORS[kind](status, detail)


def slots(parameters: dict[str, object]) -> list[tuple[str, object]]:
    """List (input name, argument) in the C order of the standard deviation array."""
    items: list[tuple[str, object]] = []
    for key, value in parameters.items():
        if isinstance(value, Section):
            fields = SECTION_FIELDS[vars_of(value).kind]
            items += [(field, getattr(value, field, 0.0) if field else 0.0) for field in fields]
        elif isinstance(value, Culvert):
            box = vars_of(value).barrel == Barrel.BOX
            first = ("span", "rise") if box else ("diameter", "")
            items += [(field, getattr(value, field) if field else 0.0) for field in first]
            items += [(field, getattr(value, field)) for field in ("length", "n", "entrance_loss")]
        else:
            items.append((key, value))
    return items


def correlation(values: list[object], deviations: list[float]) -> list[float] | None:
    """Build the row-major correlation matrix from the covariance method, else None."""
    size = len(values)
    matrix = [0.0] * (size * size)
    found = False
    for i in range(size):
        matrix[i * size + i] = 1.0
        for j in range(i):
            a, b = values[i], values[j]
            if not (is_uncertain(a) and is_uncertain(b)):
                continue
            if a is b:
                value = 1.0
            elif hasattr(a, "covariance") and deviations[i] > 0 and deviations[j] > 0:
                value = float(a.covariance(b)) / (deviations[i] * deviations[j])  # type: ignore[attr-defined]
            else:
                continue
            matrix[i * size + j] = matrix[j * size + i] = value
            found = found or value != 0.0
    return matrix if found else None


def configure(native: object, arguments: list[type], result: type) -> None:
    """Set the ctypes prototype of a C function."""
    for attribute, value in (("argtypes", arguments), ("restype", result)):
        setattr(native, attribute, value)


def prototype(symbol: str, parameters: str, suffix: str) -> Callable[..., int]:
    """Return the C function with its ctypes prototype set."""
    scalar = ct.c_float if suffix else ct.c_double
    arguments: list[type] = []
    for key in parameters.split():
        if key in ("section", "culvert", "reach"):
            arguments.append(ct.POINTER(STRUCTS[key, suffix]))
        else:
            arguments.append(scalar)
    arguments += [ct.POINTER(scalar)] * 2 + [ct.POINTER(scalar)] * 2
    arguments += [ct.POINTER(ct.c_int32), ct.POINTER(scalar), ct.POINTER(Detail)]
    native = getattr(LIB, symbol)
    configure(native, arguments, ct.c_int32)
    return native


def make(name: str, suffix: str, plain: Callable[..., float]) -> Callable[..., Any]:
    """Return the uncertain-number call of one function."""
    parameters = (FUNCTIONS | PART2_FUNCTIONS)[name]
    signature = plain.__signature__  # type: ignore[attr-defined]
    symbol = f"rm_fluidchannel_{name}_propagate{suffix}"
    if not hasattr(LIB, symbol):
        return plain
    scalar = ct.c_float if suffix else ct.c_double
    # The C order: the structure first, then the scalars; standard_step_depth takes a reach.
    c_parameters = "section reach depth dx" if name == "standard_step_depth" else parameters
    native = prototype(symbol, c_parameters, suffix)

    def call(*args: object, **kwargs: object) -> object:
        bound = dict(signature.bind(*args, **kwargs).arguments)
        items = slots(bound)
        nominals = [float(item.nominal) if is_uncertain(item) else float(item) for _, item in items]  # type: ignore[arg-type,attr-defined]
        deviations = [float(item.std_dev) if is_uncertain(item) else 0.0 for _, item in items]  # type: ignore[arg-type,attr-defined]
        values = [item for _, item in items]
        size = len(items)
        sd_array = (scalar * size)(*deviations)
        matrix = correlation(values, deviations)
        corr_array = None if matrix is None else (scalar * (size * size))(*matrix)
        natives: list[object] = []
        for key, value in bound.items():
            if key in STRUCTURED:
                natives.append(ct.byref(STRUCTS[key, suffix](**vars(value))))
        if name == "standard_step_depth":
            natives = [natives[0], ct.byref(STRUCTS["reach", suffix](*nominals[2:7]))]
            natives += nominals[7:]
        else:
            lead = 2 if "section" in bound else 5 if "culvert" in bound else 0
            natives += nominals[lead:]
        value_out, sd_out, note, grad = scalar(), scalar(), ct.c_int32(), (scalar * size)()
        detail = Detail()
        status = native(
            *natives,
            sd_array,
            corr_array,
            ct.byref(value_out),
            ct.byref(sd_out),
            ct.byref(note),
            grad,
            ct.byref(detail),
        )
        check(status, detail)
        names = [label for label, _ in items]
        kind, position = note.value & 255, (note.value >> 8) - 1
        label = names[position] if 0 <= position < size and names[position] else None
        if kind == UNAVAILABLE:
            reason = "unavailable: " + (LIB.rm_fluidchannel_note_text(note.value) or b"").decode()
            raise failure(3, label or "value", reason, position if label else None)
        if kind == NEAR_LIMIT:
            text = f"{name}: near_limit at input {label or 'of the call'}"
            warnings.warn(NearLimitWarning(text), stacklevel=3)
        result: Any = value_out.value
        for index, item in enumerate(values):
            if is_uncertain(item):
                result = result + grad[index] * (item - item.nominal)  # type: ignore[attr-defined]
        return result

    return call


configure(LIB.rm_fluidchannel_note_text, [ct.c_int32], ct.c_char_p)


def install(name: str, suffix: str) -> Callable[..., object]:
    """Register the handler of one ctypes function and return it."""
    plain = getattr(_functions, name + suffix)
    slow = make(name, suffix, plain)

    def hook(args: tuple[object, ...], kwargs: dict[str, object]) -> object:
        if not find_uncertain(args, kwargs):
            return NOT_UNCERTAIN
        if slow is plain:
            message = f"{name} takes plain numbers: it has no uncertain-number call"
            raise TypeError(message)
        return slow(*args, **kwargs)

    _functions.HOOKS[name + suffix] = hook
    return hook


def wrap_native(native: Callable[..., float], hook: Callable[..., object]) -> Callable[..., object]:
    """Wrap a compiled function: a refused argument goes to the handler, else it is raised again."""

    @functools.wraps(native)
    def function(*args: object, **kwargs: object) -> object:
        try:
            return native(*args, **kwargs)
        except TypeError:
            handled = hook(args, kwargs)
            if handled is NOT_UNCERTAIN:
                raise
            return handled

    return function


class Fields(Protocol):
    """The two integer fields that are read from a structure argument."""

    kind: int
    barrel: int


def vars_of(value: object) -> Fields:
    """Return a structure argument as an object with the fields that are read."""
    return cast("Fields", value)
