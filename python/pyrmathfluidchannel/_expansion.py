"""Expansion functions (parabola, compound section, sediment) over the C expansion exports.

Each function takes plain floats in the order of ``capi/include/ricemath_fluidchannel_expansion.h``;
a compound section is passed as five floats. Every name has an ``_f32`` twin.
"""

import ctypes as ct
from collections.abc import Callable

from ._errors import check
from ._native import LIB, Detail

_COMPOUND = "bottom_width side_slope bank_height left_width right_width"
_SEDIMENT = "sediment_density water_density grain_diameter g"
EXPANSION_FUNCTIONS = {
    "parabola_area": "c depth",
    "parabola_wetted_perimeter": "c depth",
    "parabola_top_width": "c depth",
    "parabola_hydraulic_radius": "c depth",
    "compound_flow_area": _COMPOUND + " depth",
    "compound_wetted_perimeter": _COMPOUND + " depth",
    "compound_top_width": _COMPOUND + " depth",
    "compound_hydraulic_radius": _COMPOUND + " depth",
    "compound_conveyance_dcm": _COMPOUND + " depth n_main n_plain k",
    "compound_conveyance_scm": _COMPOUND + " depth n_main n_plain k",
    "shields_parameter": "shear_stress " + _SEDIMENT,
    "critical_shear_stress": "critical_shields " + _SEDIMENT,
    "bedload_mpm": "shear_stress critical_shields " + _SEDIMENT,
    "bedload_eb": "shear_stress critical_shields " + _SEDIMENT + " viscosity",
}


def _bind(name: str, parameters: str, suffix: str) -> Callable[..., float]:
    scalar = ct.c_float if suffix else ct.c_double
    names = parameters.split()
    native = getattr(LIB, "rm_fluidchannel_" + name + suffix)
    native.argtypes = [*([scalar] * len(names)), ct.POINTER(scalar), ct.POINTER(Detail)]
    native.restype = ct.c_int32

    def function(*args: float, **kwargs: float) -> float:
        values = dict(zip(names, args, strict=False)) | kwargs
        if sorted(values) != sorted(names) or len(args) > len(names):
            raise TypeError(name + "() takes the arguments: " + ", ".join(names))
        output, detail = scalar(), Detail()
        check(native(*(values[arg] for arg in names), ct.byref(output), ct.byref(detail)), detail)
        return output.value

    function.__name__ = name + suffix
    function.__doc__ = "Compute " + name.replace("_", " ") + " from (" + ", ".join(names) + ")."
    return function


for _name, _parameters in EXPANSION_FUNCTIONS.items():
    for _suffix in ("", "_f32"):
        globals()[_name + _suffix] = _bind(_name, _parameters, _suffix)
