# pyright: reportOverlappingOverload=false
from collections.abc import MutableSequence, Sequence
from dataclasses import dataclass
from enum import IntEnum
from fractions import Fraction
from typing import Literal, Protocol, TypeAlias, TypeVar, overload

from ._native import LibraryNotFoundError as LibraryNotFoundError

__all__ = [
    "Barrel",
    "Culvert",
    "FluidChannelError",
    "InvalidInputError",
    "LibraryNotFoundError",
    "NearLimitWarning",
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
    "broad_crested_weir_discharge",
    "broad_crested_weir_discharge_f32",
    "centroid_depth",
    "centroid_depth_f32",
    "chezy_coefficient",
    "chezy_coefficient_f32",
    "chezy_discharge",
    "chezy_discharge_f32",
    "chezy_normal_depth",
    "chezy_normal_depth_f32",
    "critical_depth",
    "critical_depth_f32",
    "critical_slope",
    "critical_slope_f32",
    "culvert_full_flow_discharge",
    "culvert_full_flow_discharge_f32",
    "culvert_full_flow_loss",
    "culvert_full_flow_loss_f32",
    "culvert_outlet_control_discharge",
    "culvert_outlet_control_discharge_f32",
    "culvert_outlet_control_headwater",
    "culvert_outlet_control_headwater_f32",
    "direct_step_length",
    "direct_step_length_f32",
    "energy_discharge",
    "energy_discharge_f32",
    "flow_area",
    "flow_area_f32",
    "friction_slope",
    "friction_slope_f32",
    "froude_number",
    "froude_number_f32",
    "gvf_slope",
    "gvf_slope_f32",
    "hydraulic_radius",
    "hydraulic_radius_f32",
    "jump_head_loss",
    "jump_head_loss_f32",
    "manning_discharge",
    "manning_discharge_f32",
    "manning_roughness",
    "manning_roughness_f32",
    "max_discharge_at_energy",
    "max_discharge_at_energy_f32",
    "mean_boundary_shear_stress",
    "mean_boundary_shear_stress_f32",
    "minimum_specific_energy",
    "minimum_specific_energy_f32",
    "normal_depth",
    "normal_depth_f32",
    "profile_class",
    "profile_class_f32",
    "rectangular_weir_discharge",
    "rectangular_weir_discharge_f32",
    "rectangular_weir_head",
    "rectangular_weir_head_f32",
    "sequent_depth",
    "sequent_depth_f32",
    "specific_energy",
    "specific_energy_f32",
    "specific_force",
    "specific_force_f32",
    "standard_step_depth",
    "standard_step_depth_f32",
    "standard_step_profile",
    "standard_step_profile_f32",
    "top_width",
    "top_width_f32",
    "trapezoidal_weir_discharge",
    "trapezoidal_weir_discharge_f32",
    "trapezoidal_weir_head",
    "trapezoidal_weir_head_f32",
    "v_notch_weir_discharge",
    "v_notch_weir_discharge_f32",
    "v_notch_weir_head",
    "v_notch_weir_head_f32",
    "wetted_perimeter",
    "wetted_perimeter_f32",
]
__version__: str
# The layer in use: the compiled pyo3 module, else the ctypes fallback.
BACKEND: Literal["pyo3", "ctypes"]

class _Float32(Protocol):
    def __float__(self) -> float: ...

_Real: TypeAlias = float | int | Fraction | _Float32

class Uncertain(Protocol):
    nominal: float
    std_dev: float
    def __add__(self, other: Uncertain | float, /) -> Uncertain: ...
    def __sub__(self, other: Uncertain | float, /) -> Uncertain: ...
    def __mul__(self, other: float, /) -> Uncertain: ...

_U = TypeVar("_U", bound=Uncertain)

class NearLimitWarning(UserWarning): ...

@dataclass(frozen=True)
class Section:
    width: _Real = 0.0
    bottom_width: _Real = 0.0
    side_slope: _Real = 0.0
    diameter: _Real = 0.0
    kind: int = 0

@dataclass(frozen=True)
class Reach:
    discharge: _Real = 0.0
    n: _Real = 0.0
    slope: _Real = 0.0
    k: _Real = 0.0
    g: _Real = 0.0

@dataclass(frozen=True)
class Culvert:
    diameter: _Real = 0.0
    span: _Real = 0.0
    rise: _Real = 0.0
    length: _Real = 0.0
    n: _Real = 0.0
    entrance_loss: _Real = 0.0
    barrel: int = 0

class SectionKind(IntEnum):
    RECTANGULAR = 0
    TRAPEZOIDAL = 1
    TRIANGULAR = 2
    CIRCULAR = 3

class Barrel(IntEnum):
    CIRCULAR = 0
    BOX = 1

@overload
def normal_depth(section: Section, discharge: _Real, n: _Real, slope: _Real, k: _Real) -> float: ...
@overload
def normal_depth(
    section: Section, discharge: _Real | _U, n: _Real | _U, slope: _Real | _U, k: _Real | _U
) -> _U: ...
@overload
def chezy_normal_depth(section: Section, discharge: _Real, c: _Real, slope: _Real) -> float: ...
@overload
def chezy_normal_depth(
    section: Section, discharge: _Real | _U, c: _Real | _U, slope: _Real | _U
) -> _U: ...
@overload
def culvert_full_flow_loss(culvert: Culvert, discharge: _Real, k: _Real, g: _Real) -> float: ...
@overload
def culvert_full_flow_loss(
    culvert: Culvert, discharge: _Real | _U, k: _Real | _U, g: _Real | _U
) -> _U: ...
@overload
def culvert_outlet_control_headwater(
    culvert: Culvert, discharge: _Real, k: _Real, g: _Real, outlet_depth: _Real, slope: _Real
) -> float: ...
@overload
def culvert_outlet_control_headwater(
    culvert: Culvert,
    discharge: _Real | _U,
    k: _Real | _U,
    g: _Real | _U,
    outlet_depth: _Real | _U,
    slope: _Real | _U,
) -> _U: ...
@overload
def flow_area(section: Section, depth: _Real) -> float: ...
@overload
def flow_area(section: Section, depth: _Real | _U) -> _U: ...
@overload
def froude_number(section: Section, depth: _Real, discharge: _Real, g: _Real) -> float: ...
@overload
def froude_number(
    section: Section, depth: _Real | _U, discharge: _Real | _U, g: _Real | _U
) -> _U: ...
@overload
def critical_depth(section: Section, discharge: _Real, g: _Real) -> float: ...
@overload
def critical_depth(section: Section, discharge: _Real | _U, g: _Real | _U) -> _U: ...
@overload
def culvert_full_flow_discharge(culvert: Culvert, loss: _Real, k: _Real, g: _Real) -> float: ...
@overload
def culvert_full_flow_discharge(
    culvert: Culvert, loss: _Real | _U, k: _Real | _U, g: _Real | _U
) -> _U: ...
@overload
def culvert_outlet_control_discharge(
    culvert: Culvert, headwater: _Real, k: _Real, g: _Real, outlet_depth: _Real, slope: _Real
) -> float: ...
@overload
def culvert_outlet_control_discharge(
    culvert: Culvert,
    headwater: _Real | _U,
    k: _Real | _U,
    g: _Real | _U,
    outlet_depth: _Real | _U,
    slope: _Real | _U,
) -> _U: ...
@overload
def energy_discharge(section: Section, depth: _Real, energy: _Real, g: _Real) -> float: ...
@overload
def energy_discharge(
    section: Section, depth: _Real | _U, energy: _Real | _U, g: _Real | _U
) -> _U: ...
@overload
def max_discharge_at_energy(section: Section, energy: _Real, g: _Real) -> float: ...
@overload
def max_discharge_at_energy(section: Section, energy: _Real | _U, g: _Real | _U) -> _U: ...

class FluidChannelError(Exception):
    status: int
    kind: int
    kind_name: str
    name: str
    reason: str
    position: int | None
    expected: int | None
    found: int | None
    index: int | None
    expected_value: _Real | None
    found_value: _Real | None

class InvalidInputError(FluidChannelError, ValueError): ...
class OutOfRangeError(FluidChannelError, ValueError): ...
class NoValueError(FluidChannelError, ArithmeticError): ...
class NoConvergenceError(FluidChannelError, ArithmeticError): ...
class NullPointerError(FluidChannelError, ValueError): ...
class PanicError(FluidChannelError, ArithmeticError): ...
class UnknownError(FluidChannelError): ...

normal_depth_f32 = normal_depth
chezy_normal_depth_f32 = chezy_normal_depth
culvert_full_flow_loss_f32 = culvert_full_flow_loss
culvert_outlet_control_headwater_f32 = culvert_outlet_control_headwater
wetted_perimeter = flow_area
top_width = flow_area
hydraulic_radius = flow_area
centroid_depth = flow_area
flow_area_f32 = flow_area
wetted_perimeter_f32 = flow_area
top_width_f32 = flow_area
hydraulic_radius_f32 = flow_area
centroid_depth_f32 = flow_area
specific_energy = froude_number
alternate_depth = froude_number
specific_force = froude_number
sequent_depth = froude_number
jump_head_loss = froude_number
froude_number_f32 = froude_number
specific_energy_f32 = froude_number
alternate_depth_f32 = froude_number
specific_force_f32 = froude_number
sequent_depth_f32 = froude_number
jump_head_loss_f32 = froude_number
minimum_specific_energy = critical_depth
critical_depth_f32 = critical_depth
minimum_specific_energy_f32 = critical_depth
culvert_full_flow_discharge_f32 = culvert_full_flow_discharge
culvert_outlet_control_discharge_f32 = culvert_outlet_control_discharge
energy_discharge_f32 = energy_discharge
max_discharge_at_energy_f32 = max_discharge_at_energy

@overload
def friction_slope(
    section: Section, depth: _Real, discharge: _Real, n: _Real, k: _Real
) -> float: ...
@overload
def friction_slope(
    section: Section, depth: _Real | _U, discharge: _Real | _U, n: _Real | _U, k: _Real | _U
) -> _U: ...

friction_slope_f32 = friction_slope

@overload
def gvf_slope(
    section: Section, depth: _Real, discharge: _Real, n: _Real, slope: _Real, k: _Real, g: _Real
) -> float: ...
@overload
def gvf_slope(
    section: Section,
    depth: _Real | _U,
    discharge: _Real | _U,
    n: _Real | _U,
    slope: _Real | _U,
    k: _Real | _U,
    g: _Real | _U,
) -> _U: ...

gvf_slope_f32 = gvf_slope

def direct_step_length(
    section: Section,
    discharge: _Real,
    n: _Real,
    slope: _Real,
    k: _Real,
    g: _Real,
    depths: tuple[float, float],
    steps: int,
) -> float: ...

direct_step_length_f32 = direct_step_length

def profile_class(
    section: Section, depth: _Real, discharge: _Real, n: _Real, slope: _Real, k: _Real, g: _Real
) -> float: ...

profile_class_f32 = profile_class

@overload
def standard_step_depth(
    section: Section,
    discharge: _Real,
    n: _Real,
    slope: _Real,
    k: _Real,
    g: _Real,
    depth: _Real,
    dx: _Real,
) -> float: ...
@overload
def standard_step_depth(
    section: Section,
    discharge: _Real | _U,
    n: _Real | _U,
    slope: _Real | _U,
    k: _Real | _U,
    g: _Real | _U,
    depth: _Real | _U,
    dx: _Real | _U,
) -> _U: ...

standard_step_depth_f32 = standard_step_depth

def standard_step_profile(
    section: Section,
    reach: Reach,
    depth: _Real,
    stations: Sequence[_Real],
    depths: MutableSequence[_Real],
) -> None: ...

standard_step_profile_f32 = standard_step_profile

@overload
def manning_discharge(
    section: Section, depth: _Real, n: _Real, slope: _Real, k: _Real
) -> float: ...
@overload
def manning_discharge(
    section: Section, depth: _Real | _U, n: _Real | _U, slope: _Real | _U, k: _Real | _U
) -> _U: ...

manning_discharge_f32 = manning_discharge

@overload
def chezy_discharge(section: Section, depth: _Real, c: _Real, slope: _Real) -> float: ...
@overload
def chezy_discharge(
    section: Section, depth: _Real | _U, c: _Real | _U, slope: _Real | _U
) -> _U: ...

chezy_discharge_f32 = chezy_discharge

@overload
def critical_slope(section: Section, discharge: _Real, n: _Real, k: _Real, g: _Real) -> float: ...
@overload
def critical_slope(
    section: Section, discharge: _Real | _U, n: _Real | _U, k: _Real | _U, g: _Real | _U
) -> _U: ...

critical_slope_f32 = critical_slope

@overload
def manning_roughness(
    section: Section, depth: _Real, discharge: _Real, slope: _Real, k: _Real
) -> float: ...
@overload
def manning_roughness(
    section: Section, depth: _Real | _U, discharge: _Real | _U, slope: _Real | _U, k: _Real | _U
) -> _U: ...

manning_roughness_f32 = manning_roughness

@overload
def chezy_coefficient(section: Section, depth: _Real, discharge: _Real, slope: _Real) -> float: ...
@overload
def chezy_coefficient(
    section: Section, depth: _Real | _U, discharge: _Real | _U, slope: _Real | _U
) -> _U: ...

chezy_coefficient_f32 = chezy_coefficient

@overload
def mean_boundary_shear_stress(
    section: Section, depth: _Real, slope: _Real, density: _Real, g: _Real
) -> float: ...
@overload
def mean_boundary_shear_stress(
    section: Section, depth: _Real | _U, slope: _Real | _U, density: _Real | _U, g: _Real | _U
) -> _U: ...

mean_boundary_shear_stress_f32 = mean_boundary_shear_stress

@overload
def rectangular_weir_discharge(width: _Real, head: _Real, cd: _Real, g: _Real) -> float: ...
@overload
def rectangular_weir_discharge(
    width: _Real | _U, head: _Real | _U, cd: _Real | _U, g: _Real | _U
) -> _U: ...

rectangular_weir_discharge_f32 = rectangular_weir_discharge

@overload
def v_notch_weir_discharge(angle: _Real, head: _Real, cd: _Real, g: _Real) -> float: ...
@overload
def v_notch_weir_discharge(
    angle: _Real | _U, head: _Real | _U, cd: _Real | _U, g: _Real | _U
) -> _U: ...

v_notch_weir_discharge_f32 = v_notch_weir_discharge

@overload
def broad_crested_weir_discharge(width: _Real, head: _Real, cd: _Real, g: _Real) -> float: ...
@overload
def broad_crested_weir_discharge(
    width: _Real | _U, head: _Real | _U, cd: _Real | _U, g: _Real | _U
) -> _U: ...

broad_crested_weir_discharge_f32 = broad_crested_weir_discharge

@overload
def rectangular_weir_head(width: _Real, discharge: _Real, cd: _Real, g: _Real) -> float: ...
@overload
def rectangular_weir_head(
    width: _Real | _U, discharge: _Real | _U, cd: _Real | _U, g: _Real | _U
) -> _U: ...

rectangular_weir_head_f32 = rectangular_weir_head

@overload
def trapezoidal_weir_discharge(
    width: _Real, side_slope: _Real, head: _Real, cd: _Real, g: _Real
) -> float: ...
@overload
def trapezoidal_weir_discharge(
    width: _Real | _U, side_slope: _Real | _U, head: _Real | _U, cd: _Real | _U, g: _Real | _U
) -> _U: ...

trapezoidal_weir_discharge_f32 = trapezoidal_weir_discharge

@overload
def trapezoidal_weir_head(
    width: _Real, side_slope: _Real, discharge: _Real, cd: _Real, g: _Real
) -> float: ...
@overload
def trapezoidal_weir_head(
    width: _Real | _U, side_slope: _Real | _U, discharge: _Real | _U, cd: _Real | _U, g: _Real | _U
) -> _U: ...

trapezoidal_weir_head_f32 = trapezoidal_weir_head

@overload
def v_notch_weir_head(angle: _Real, discharge: _Real, cd: _Real, g: _Real) -> float: ...
@overload
def v_notch_weir_head(
    angle: _Real | _U, discharge: _Real | _U, cd: _Real | _U, g: _Real | _U
) -> _U: ...

v_notch_weir_head_f32 = v_notch_weir_head
