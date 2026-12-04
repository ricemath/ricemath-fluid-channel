"""Named functions generated from the C-order argument table."""

import ctypes as ct
from collections.abc import Callable
from dataclasses import dataclass
from enum import IntEnum
from inspect import Parameter, Signature

from ._errors import check
from ._native import EXPORTS, LAYOUTS, LIB, STRUCTS, Detail


@dataclass(frozen=True)
class Section:
    width: float = 0.0
    bottom_width: float = 0.0
    side_slope: float = 0.0
    diameter: float = 0.0
    kind: int = 0


@dataclass(frozen=True)
class Reach:
    discharge: float = 0.0
    n: float = 0.0
    slope: float = 0.0
    k: float = 0.0
    g: float = 0.0


@dataclass(frozen=True)
class Culvert:
    diameter: float = 0.0
    span: float = 0.0
    rise: float = 0.0
    length: float = 0.0
    n: float = 0.0
    entrance_loss: float = 0.0
    barrel: int = 0


class SectionKind(IntEnum):
    RECTANGULAR = 0
    TRAPEZOIDAL = 1
    TRIANGULAR = 2
    CIRCULAR = 3


class Barrel(IntEnum):
    CIRCULAR = 0
    BOX = 1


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
            ct.byref(STRUCTS[arg, suffix](**vars(value))) if arg in LAYOUTS else value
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
