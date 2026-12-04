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
Section, Reach, Culvert = (
    make_dataclass(
        name.title(),
        [(field, float, 0.0) for field in floats.split()]
        + [(field, int, 0) for field in integers.split()],
        frozen=True,
    )
    for name, (floats, integers) in LAYOUTS.items()
)
FUNCTIONS = {
    name: args
    for name, args in EXPORTS.items()
    if name
    not in [
        "manning_discharge",
        "chezy_discharge",
        "critical_slope",
        "friction_slope",
        "gvf_slope",
        "standard_step_depth",
        "direct_step_length",
        "rectangular_weir_discharge",
        "v_notch_weir_discharge",
        "broad_crested_weir_discharge",
        "rectangular_weir_head",
    ]
}


def factory(name: str, parameters: str, suffix: str) -> Callable[..., float]:
    """Bind Python arguments before making one call with fresh local outputs."""
    signature = Signature(
        [
            Parameter(
                arg,
                Parameter.POSITIONAL_OR_KEYWORD,
                annotation=Section if arg == "section" else Culvert if arg == "culvert" else float,
            )
            for arg in parameters.split()
        ],
        return_annotation=float,
    )
    scalar = ct.c_float if suffix else ct.c_double

    def function(*args: object, **kwargs: object) -> float:
        bound = signature.bind(*args, **kwargs)
        inputs = [
            ct.byref(
                STRUCTS[arg, suffix](
                    *(getattr(value, field) for field, _ in STRUCTS[arg, suffix]._fields_)
                )
            )
            if arg in LAYOUTS
            else value
            for arg, value in bound.arguments.items()
        ]
        output, detail = scalar(), Detail()
        check(
            getattr(LIB, "rm_fluidchannel_" + name + suffix)(
                *inputs, ct.byref(output), ct.byref(detail)
            ),
            detail,
        )
        return output.value

    function.__name__ = name + suffix
    function.__doc__ = f"Compute {name.replace('_', ' ')} in caller-supplied consistent units."
    function.__signature__ = signature
    return function


for _name, _parameters in FUNCTIONS.items():
    for _suffix in ("", "_f32"):
        globals()[_name + _suffix] = factory(_name, _parameters, _suffix)
