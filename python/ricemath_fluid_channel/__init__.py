"""Unit-neutral open-channel hydraulics through the Rust C library."""

from . import _errors, _functions, _native

__all__ = [
    "Barrel",
    "Culvert",
    "FluidChannelError",
    "InvalidInputError",
    "LibraryNotFoundError",
    "NoConvergenceError",
    "NoValueError",
    "NullPointerError",
    "OutOfRangeError",
    "PanicError",
    "Reach",
    "Section",
    "SectionKind",
    "UnknownError",
    "alternate_depth",
    "alternate_depth_f32",
    "centroid_depth",
    "centroid_depth_f32",
    "chezy_normal_depth",
    "chezy_normal_depth_f32",
    "critical_depth",
    "critical_depth_f32",
    "culvert_full_flow_discharge",
    "culvert_full_flow_discharge_f32",
    "culvert_full_flow_loss",
    "culvert_full_flow_loss_f32",
    "culvert_outlet_control_discharge",
    "culvert_outlet_control_discharge_f32",
    "culvert_outlet_control_headwater",
    "culvert_outlet_control_headwater_f32",
    "energy_discharge",
    "energy_discharge_f32",
    "flow_area",
    "flow_area_f32",
    "froude_number",
    "froude_number_f32",
    "hydraulic_radius",
    "hydraulic_radius_f32",
    "jump_head_loss",
    "jump_head_loss_f32",
    "max_discharge_at_energy",
    "max_discharge_at_energy_f32",
    "minimum_specific_energy",
    "minimum_specific_energy_f32",
    "normal_depth",
    "normal_depth_f32",
    "sequent_depth",
    "sequent_depth_f32",
    "specific_energy",
    "specific_energy_f32",
    "specific_force",
    "specific_force_f32",
    "top_width",
    "top_width_f32",
    "wetted_perimeter",
    "wetted_perimeter_f32",
]
__version__ = _native.LIB.rm_fluidchannel_version().decode()
for _name in __all__:
    globals()[_name] = next(
        getattr(module, _name)
        for module in (_errors, _functions, _native)
        if hasattr(module, _name)
    )
