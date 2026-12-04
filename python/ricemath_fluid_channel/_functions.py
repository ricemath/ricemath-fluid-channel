"""Named functions generated from the C-order argument table."""

import ctypes as ct
from collections.abc import Callable
from dataclasses import make_dataclass
from enum import IntEnum
from inspect import Parameter, Signature

from ._errors import check
from ._native import EXPORTS, LAYOUTS, LIB, STRUCTS, Detail

SectionKind = IntEnum("SectionKind", "RECTANGULAR TRAPEZOIDAL TRIANGULAR CIRCULAR", start=0)
Barrel = IntEnum("Barrel", "CIRCULAR BOX", start=0)
TYPES = {
    name: make_dataclass(
        name.title(),
        [(field[0], float if field[1] is ct.c_double else int, 0) for field in structure._fields_],
        frozen=True,
    )
    for (name, suffix), structure in STRUCTS.items()
    if not suffix
}
Section, Reach, Culvert = (TYPES[name] for name in ("section", "reach", "culvert"))
# The public subset contains geometry, critical flow, energy, jump, normal and culvert.
FUNCTIONS = {
    name: args
    for name, args in EXPORTS.items()
    if args.split()[0] in LAYOUTS
    and not any(
        word in name
        for word in ("manning_", "chezy_discharge", "critical_slope", "friction_", "gvf_", "step_")
    )
}


def factory(name: str, parameters: str, suffix: str) -> Callable[..., float]:
    """Bind Python arguments before making one call with fresh local outputs."""
    signature = Signature(
        [
            Parameter(arg, Parameter.POSITIONAL_OR_KEYWORD, annotation=TYPES.get(arg, float))
            for arg in parameters.split()
        ],
        return_annotation=float,
    )
    scalar = ct.c_float if suffix else ct.c_double

    def function(*args: object, **kwargs: object) -> float:
        bound = signature.bind(*args, **kwargs)
        inputs = [
            ct.byref(STRUCTS[arg, suffix](**vars(value))) if arg in LAYOUTS else value
            for arg, value in bound.arguments.items()
        ]
        output, detail = scalar(), Detail()
        native = getattr(LIB, "rm_fluidchannel_" + name + suffix)
        check(native(*inputs, ct.byref(output), ct.byref(detail)), detail)
        return output.value

    for attribute, value in (
        ("__name__", name + suffix),
        ("__doc__", f"Compute {name.replace('_', ' ')} in caller-supplied consistent units."),
        ("__signature__", signature),
    ):
        setattr(function, attribute, value)
    return function


for _name, _parameters in FUNCTIONS.items():
    for _suffix in ("", "_f32"):
        globals()[_name + _suffix] = factory(_name, _parameters, _suffix)
