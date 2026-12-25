"""Named functions generated from the C-order argument table."""

import ctypes as ct
from collections.abc import Callable
from dataclasses import make_dataclass
from enum import IntEnum
from inspect import Parameter, Signature

from ._errors import check
from ._native import EXPORTS, LAYOUTS, LIB, PROTOTYPES, STRUCTS, Detail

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
# Keep the public set fixed when later rows append C exports.
FUNCTIONS = {
    name: EXPORTS[name]
    for name in (
        "culvert_full_flow_loss",
        "culvert_outlet_control_headwater",
        "culvert_full_flow_discharge",
        "culvert_outlet_control_discharge",
        "flow_area",
        "wetted_perimeter",
        "top_width",
        "hydraulic_radius",
        "centroid_depth",
        "froude_number",
        "critical_depth",
        "specific_energy",
        "alternate_depth",
        "minimum_specific_energy",
        "energy_discharge",
        "max_discharge_at_energy",
        "specific_force",
        "sequent_depth",
        "jump_head_loss",
        "normal_depth",
        "chezy_normal_depth",
    )
}

PART2_FUNCTIONS = {
    "friction_slope": "section depth discharge n k",
    "gvf_slope": "section depth discharge n slope k g",
    "direct_step_length": "section discharge n slope k g depths steps",
    "profile_class": "section depth discharge n slope k g",
    "standard_step_depth": "section discharge n slope k g depth dx",
    "standard_step_profile": "section reach depth stations depths",
    "manning_discharge": "section depth n slope k",
    "chezy_discharge": "section depth c slope",
    "critical_slope": "section discharge n k g",
    "manning_roughness": "section depth discharge slope k",
    "chezy_coefficient": "section depth discharge slope",
    "mean_boundary_shear_stress": "section depth slope density g",
    "rectangular_weir_discharge": "width head cd g",
    "v_notch_weir_discharge": "angle head cd g",
    "broad_crested_weir_discharge": "width head cd g",
    "rectangular_weir_head": "width discharge cd g",
    "trapezoidal_weir_discharge": "width side_slope head cd g",
    "trapezoidal_weir_head": "width side_slope discharge cd g",
    "v_notch_weir_head": "angle discharge cd g",
}
# C exports added by this row, in the same append order as capi/src/lib.rs.
ADDITIONS = {
    name: PART2_FUNCTIONS[name]
    for name in (
        "profile_class",
        "standard_step_profile",
        "manning_roughness",
        "chezy_coefficient",
        "mean_boundary_shear_stress",
        "trapezoidal_weir_discharge",
        "trapezoidal_weir_head",
        "v_notch_weir_head",
    )
}
for _name, _parameters in ADDITIONS.items():
    for _suffix, _scalar in (("", ct.c_double), ("_f32", ct.c_float)):
        _args: list[type] = [
            ct.POINTER(STRUCTS[arg, _suffix]) if arg in LAYOUTS else _scalar
            for arg in _parameters.split()
        ]
        if _name == "standard_step_profile":
            _args = [*_args[:3], ct.POINTER(_scalar), ct.c_size_t, ct.c_size_t, ct.POINTER(_scalar)]
        else:
            _args.append(ct.POINTER(ct.c_int32 if _name == "profile_class" else _scalar))
        _args.append(ct.POINTER(Detail))
        _symbol = "rm_fluidchannel_" + _name + _suffix
        PROTOTYPES[_symbol] = (_args, ct.c_int32)
        for _attribute, _value in (("argtypes", _args), ("restype", ct.c_int32)):
            setattr(getattr(LIB, _symbol), _attribute, _value)


# Types that cannot hold an uncertain number: a call with only these types runs with no lookup.
PLAIN = frozenset({float, int, bool, Section, Reach, Culvert})
NOT_UNCERTAIN = object()
# Name -> handler of an argument of another type, set by the uncertain-number layer.
HOOKS: dict[str, Callable[[tuple[object, ...], dict[str, object]], object]] = {}


def divert(key: str, args: tuple[object, ...], kwargs: dict[str, object]) -> object:
    """Hand an argument of another type to the handler; plain arguments cost one class test each."""
    for value in (*args, *kwargs.values()) if kwargs else args:
        if value.__class__ not in PLAIN:
            hook = HOOKS.get(key)
            return NOT_UNCERTAIN if hook is None else hook(args, kwargs)
    return NOT_UNCERTAIN


def factory(name: str, parameters: str, suffix: str) -> Callable[..., float | None]:
    """Bind Python arguments before making one call with fresh local outputs."""
    signature = Signature(
        [
            Parameter(arg, Parameter.POSITIONAL_OR_KEYWORD, annotation=TYPES.get(arg, float))
            for arg in parameters.split()
        ],
        return_annotation=None if name == "standard_step_profile" else float,
    )
    scalar = ct.c_float if suffix else ct.c_double

    def function(*args: object, **kwargs: object) -> float | None:
        handled = divert(name + suffix, args, kwargs)
        if handled is not NOT_UNCERTAIN:
            return handled  # type: ignore[return-value]
        bound = signature.bind(*args, **kwargs)
        values = dict(bound.arguments)
        depths = []
        depths_array = None
        if name in {"standard_step_depth", "direct_step_length"}:
            values["reach"] = Reach(
                *(values.pop(arg) for arg in ["discharge", "n", "slope", "k", "g"])
            )
            if name == "direct_step_length":
                values["depth_start"], values["depth_end"] = values.pop("depths")
            values = {arg: values[arg] for arg in EXPORTS[name].split()}
        if name == "standard_step_profile":
            stations, depths = values["stations"], values["depths"]
            stations_array = (scalar * len(stations))(*stations)
            depths_array = (scalar * len(depths))(*depths)
            values = {
                "section": values["section"],
                "reach": values["reach"],
                "depth": values["depth"],
                "stations": stations_array,
                "stations_len": len(stations),
                "depths_len": len(depths),
                "depths": depths_array,
            }
        inputs = [
            ct.byref(STRUCTS[arg, suffix](**vars(value))) if arg in LAYOUTS else value
            for arg, value in values.items()
        ]
        output, detail = (ct.c_int32() if name == "profile_class" else scalar()), Detail()
        native = getattr(LIB, "rm_fluidchannel_" + name + suffix)
        if depths_array is not None:
            check(native(*inputs, ct.byref(detail)), detail)
            depths[:] = depths_array
            return None
        check(native(*inputs, ct.byref(output), ct.byref(detail)), detail)
        if name == "profile_class":
            # C codes start at one; the Python API follows the Rust profile index.
            return float(output.value - 1)
        return output.value

    for attribute, value in (
        ("__name__", name + suffix),
        ("__doc__", f"Compute {name.replace('_', ' ')} in caller-supplied consistent units."),
        ("__signature__", signature),
    ):
        setattr(function, attribute, value)
    return function


for _name, _parameters in (FUNCTIONS | PART2_FUNCTIONS).items():
    for _suffix in ("", "_f32"):
        globals()[_name + _suffix] = factory(_name, _parameters, _suffix)
