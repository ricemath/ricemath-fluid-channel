"""Dispatch numeric inputs without importing an optional number package."""

import ctypes as ct
import functools
import inspect
import math
import sys
from collections.abc import Callable, Iterable
from fractions import Fraction
from typing import Protocol, SupportsFloat, cast

from . import _functions
from ._errors import check
from ._native import LAYOUTS, LIB, Detail, structure
from ._number_forms import FORMS


class _Ratio(ct.Structure):
    """The two signed integers of the C ratio ABI."""

    _fields_ = [("num", ct.c_int64), ("den", ct.c_int64)]


_STRUCTS = {
    name: structure(name + "Ratio", [(_Ratio, floats), (ct.c_int32, integers)])
    for name, (floats, integers) in LAYOUTS.items()
}
_SECTION_FIELDS = (("width",), ("bottom_width", "side_slope"), ("side_slope",), ("diameter",))


class _SectionTag(Protocol):
    """The section discriminant used to select active fields."""

    kind: int


class _CulvertTag(Protocol):
    """The barrel discriminant used to select active fields."""

    barrel: int


def _float32(value: object) -> bool:
    """Recognize numpy's scalar only when numpy is already loaded."""
    numpy = sys.modules.get("numpy")
    return numpy is not None and type(value) is getattr(numpy, "float32", None)


def _fields(name: str, value: object) -> tuple[str, ...]:
    """Select real input fields, excluding unused zero defaults and integer tags."""
    if name == "section":
        kind = cast("_SectionTag", value).kind
        return _SECTION_FIELDS[kind] if 0 <= kind < len(_SECTION_FIELDS) else ()
    if name == "culvert":
        return (("diameter",) if cast("_CulvertTag", value).barrel == 0 else ("span", "rise")) + (
            "length",
            "n",
            "entrance_loss",
        )
    return tuple(LAYOUTS[name][0].split())


def _leaves(name: str, value: object) -> list[object]:
    """Flatten real inputs to select one form for the whole call."""
    if name in LAYOUTS:
        return [getattr(value, field) for field in _fields(name, value)]
    if name == "stations":
        return [] if isinstance(value, bytes) else list(cast("Iterable[object]", value))
    if name == "steps" or (name == "depths" and not isinstance(value, tuple | list)):
        return []
    if isinstance(value, tuple | list):
        return list(value)
    return [value]


def _double(value: object) -> float:
    """Refuse integers that binary64 cannot represent exactly before conversion."""
    number = float(cast("SupportsFloat", value))
    if isinstance(value, int) and (not math.isfinite(number) or int(number) != value):
        message = "integer cannot be represented exactly as float"
        raise ValueError(message)
    return number


def _single(value: object) -> float:
    """Reject finite inputs outside binary32 instead of silently producing infinity."""
    number = _double(value)
    rounded = ct.c_float(number).value
    if math.isfinite(number) and not math.isfinite(rounded):
        message = "value is outside the float32 range"
        raise OverflowError(message)
    return rounded


def _ratio(value: object) -> _Ratio:
    """Convert an integer or Fraction after checking the signed 64-bit ABI limits."""
    exact = Fraction(cast("int | Fraction", value))
    if not -(2**63) <= exact.numerator < 2**63 or not 0 < exact.denominator < 2**63:
        message = "ratio numerator or denominator is outside the signed 64-bit range"
        raise OverflowError(message)
    return _Ratio(exact.numerator, exact.denominator)


def _convert(name: str, value: object, convert: Callable) -> object:
    """Convert active real fields or sequence elements, preserving integer arguments."""
    if name in LAYOUTS:
        changes = {field: convert(getattr(value, field)) for field in _fields(name, value)}
        return type(value)(**(vars(value) | changes))
    if name == "steps":
        if isinstance(value, bool):
            message = "bool is not a step count"
            raise TypeError(message)
        return value
    if name == "stations" and not isinstance(value, tuple | list):
        return value
    if isinstance(value, tuple | list):
        return [convert(item) for item in value]
    return convert(value)


def _call_ratio(name: str, values: dict[str, object]) -> object:
    """Call a generated C ratio entry point with local, caller-owned storage."""
    form = FORMS[name]
    if name in {"standard_step_depth", "direct_step_length"}:
        values = values.copy()
        values["reach"] = _functions.Reach(
            *(values.pop(key) for key in LAYOUTS["reach"][0].split())
        )
        if name == "direct_step_length":
            values["depth_start"], values["depth_end"] = cast(
                "Iterable[object]", values.pop("depths")
            )
    inputs, types = [], []
    for key in form[6]:
        value = values[key]
        if key in LAYOUTS:
            record = _STRUCTS[key](**{field: _Ratio(0, 1) for field in LAYOUTS[key][0].split()})
            for field in _fields(key, value):
                setattr(record, field, _ratio(getattr(value, field)))
            for field in LAYOUTS[key][1].split():
                setattr(record, field, getattr(value, field))
            inputs.append(ct.byref(record))
            types.append(ct.POINTER(_STRUCTS[key]))
        else:
            inputs.append(value if key == "steps" else _ratio(value))
            types.append(ct.c_uint32 if key == "steps" else _Ratio)
    output_type = _Ratio if form[2] == "exact" else ct.c_double
    if name == "profile_class":
        output_type = ct.c_int32
    output, detail = output_type(), Detail()
    native = ct.CFUNCTYPE(ct.c_int32, *types, ct.POINTER(output_type), ct.POINTER(Detail))(
        ("rm_fluidchannel_" + form[4], LIB)
    )
    check(native(*inputs, ct.byref(output), ct.byref(detail)), detail)
    if isinstance(output, _Ratio):
        return Fraction(output.num, output.den)
    return float(output.value - 1) if name == "profile_class" else output.value


def _wrap(name: str, plain: Callable, single: Callable, *, force_single: bool = False) -> Callable:
    """Keep the original signature and backend for every plain-float call."""
    parameters = FORMS[name][0].split()
    signature = inspect.Signature(
        [inspect.Parameter(key, inspect.Parameter.POSITIONAL_OR_KEYWORD) for key in parameters]
    )

    @functools.wraps(plain)
    def function(*args: object, **kwargs: object) -> object:
        values = signature.bind(*args, **kwargs).arguments.copy()
        leaves = [
            item
            for key, value in values.items()
            if not (name == "standard_step_profile" and key == "depths")
            for item in _leaves(key, value)
        ]
        if any(isinstance(item, bool) for item in leaves) or isinstance(values.get("steps"), bool):
            message = "bool is not a real-number input"
            raise TypeError(message)
        # Caller-defined measured numbers keep the established uncertainty route.
        if any(hasattr(item, "nominal") for item in leaves):
            return plain(*args, **kwargs)
        is_single = force_single or (bool(leaves) and all(_float32(item) for item in leaves))
        if is_single:
            converted = {key: _convert(key, value, _single) for key, value in values.items()}
            if name == "standard_step_profile":
                converted["depths"] = values["depths"]
            return single(**converted)
        exact = any(isinstance(item, int | Fraction) for item in leaves)
        if exact and not any(isinstance(item, float) or _float32(item) for item in leaves):
            if FORMS[name][2] == "-":
                message = name + " has no ratio form"
                raise TypeError(message)
            return _call_ratio(name, values)
        if exact or any(_float32(item) for item in leaves):
            converted = {key: _convert(key, value, _double) for key, value in values.items()}
            if name == "standard_step_profile":
                converted["depths"] = values["depths"]
            return plain(**converted)
        return plain(*args, **kwargs)

    return function
