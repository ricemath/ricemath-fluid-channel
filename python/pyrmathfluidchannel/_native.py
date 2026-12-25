"""C layouts, ordered prototypes and repository-local library loading."""

import ctypes as ct
import importlib.util
import os
import sys
from pathlib import Path


class LibraryNotFoundError(OSError):
    """Neither the override, the wheel library nor the repository library could be loaded."""


def library_name() -> str:
    """Return the file name of the C library on this platform."""
    if sys.platform == "win32":
        return "ricemath_fluid_channel_capi.dll"
    extension = "dylib" if sys.platform == "darwin" else "so"
    return f"libricemath_fluid_channel_capi.{extension}"


def module_file() -> str | None:
    """Return the file of the pyo3 module, found without an import, or None."""
    spec = importlib.util.find_spec(f"{__package__}._native_pyo3")
    return spec.origin if spec is not None else None


def load() -> ct.CDLL:
    """Load an override, else _lib/, else target/release, else the file of the pyo3 module."""
    filename = library_name()
    bundled = Path(__file__).resolve().parent / "_lib" / filename
    default = Path(__file__).resolve().parents[2] / "target/release" / filename
    override = os.environ.get("RICEMATH_FLUID_CHANNEL_LIB")
    # An explicit override is the only candidate: a wrong override must fail, not fall back.
    module = module_file()
    candidates = [override] if override else [str(bundled), str(default)]
    if module and not override:
        candidates.append(module)
    errors = []
    for selected in candidates:
        try:
            return ct.CDLL(selected)
        except OSError as error:
            errors.append(f"{selected}: {error}")
    message = (
        f"RICEMATH_FLUID_CHANNEL_LIB={override}; wheel library={bundled}; "
        f"repository library={default}; pyo3 module file={module}; " + "; ".join(errors)
    )
    raise LibraryNotFoundError(message)


LAYOUTS = {
    "section": ("width bottom_width side_slope diameter", "kind"),
    "reach": ("discharge n slope k g", ""),
    "culvert": ("diameter span rise length n entrance_loss", "barrel"),
}


def structure(name: str, groups: list[tuple[type, str]]) -> type[ct.Structure]:
    """Build a C structure from ordered groups of fields of the same type."""
    fields = [(field, kind) for kind, names in groups for field in names.split()]
    return type(name, (ct.Structure,), {"_fields_": fields})


STRUCTS = {
    (name, suffix): structure(name.title() + suffix, [(scalar, floats), (ct.c_int32, integers)])
    for name, (floats, integers) in LAYOUTS.items()
    for suffix, scalar in (("", ct.c_double), ("_f32", ct.c_float))
}


class Detail(ct.Structure):
    """Caller-owned error detail, with the exact C header layout."""

    _fields_ = [
        ("code", ct.c_int32),
        ("set", ct.c_uint32),
        ("expected", ct.c_uint64),
        ("found", ct.c_uint64),
        ("index", ct.c_uint64),
        ("expected_value", ct.c_double),
        ("found_value", ct.c_double),
        ("field", ct.c_char * 32),
        ("reason", ct.c_char * 128),
    ]


EXPORTS = {
    "manning_discharge": "section depth n slope k",
    "chezy_discharge": "section depth c slope",
    "critical_slope": "section discharge n k g",
    "normal_depth": "section discharge n slope k",
    "chezy_normal_depth": "section discharge c slope",
    "friction_slope": "section depth discharge n k",
    "gvf_slope": "section depth discharge n slope k g",
    "standard_step_depth": "section reach depth dx",
    "direct_step_length": "section reach depth_start depth_end steps",
    "culvert_full_flow_loss": "culvert discharge k g",
    "culvert_outlet_control_headwater": "culvert discharge k g outlet_depth slope",
    "flow_area": "section depth",
    "wetted_perimeter": "section depth",
    "top_width": "section depth",
    "hydraulic_radius": "section depth",
    "centroid_depth": "section depth",
    "froude_number": "section depth discharge g",
    "critical_depth": "section discharge g",
    "specific_energy": "section depth discharge g",
    "alternate_depth": "section depth discharge g",
    "specific_force": "section depth discharge g",
    "sequent_depth": "section depth discharge g",
    "jump_head_loss": "section depth discharge g",
    "rectangular_weir_discharge": "width head cd g",
    "v_notch_weir_discharge": "angle head cd g",
    "broad_crested_weir_discharge": "width head cd g",
    "rectangular_weir_head": "width discharge cd g",
    "culvert_full_flow_discharge": "culvert loss k g",
    "culvert_outlet_control_discharge": "culvert headwater k g outlet_depth slope",
    "minimum_specific_energy": "section discharge g",
    "energy_discharge": "section depth energy g",
    "max_discharge_at_energy": "section energy g",
}
PROTOTYPES = {}
for _name, _parameters in EXPORTS.items():
    for _suffix, _scalar in (("", ct.c_double), ("_f32", ct.c_float)):
        _kinds: dict[str, type] = {
            key: ct.POINTER(value) for (key, suffix), value in STRUCTS.items() if suffix == _suffix
        }
        _kinds["steps"] = ct.c_uint32
        _args = [_kinds.get(arg, _scalar) for arg in _parameters.split()]
        PROTOTYPES["rm_fluidchannel_" + _name + _suffix] = (
            [*_args, ct.POINTER(_scalar), ct.POINTER(Detail)],
            ct.c_int32,
        )
PROTOTYPES["rm_fluidchannel_error_kind"] = ([ct.c_int32], ct.c_int32)
PROTOTYPES["rm_fluidchannel_error_kind_name"] = ([ct.c_int32], ct.c_char_p)
PROTOTYPES["rm_fluidchannel_version"] = ([], ct.c_char_p)
LIB = load()
for _name, (_args, _result) in PROTOTYPES.items():
    _function = getattr(LIB, _name)
    for _attribute, _value in (("argtypes", _args), ("restype", _result)):
        setattr(_function, _attribute, _value)
