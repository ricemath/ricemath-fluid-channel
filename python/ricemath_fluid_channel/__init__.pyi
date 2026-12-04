from dataclasses import dataclass
from enum import IntEnum

from ._native import LibraryNotFoundError as LibraryNotFoundError

__version__: str
__all__ = ["__version__"]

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

def normal_depth(section: Section, discharge: float, n: float, slope: float, k: float) -> float: ...
def chezy_normal_depth(section: Section, discharge: float, c: float, slope: float) -> float: ...
def culvert_full_flow_loss(culvert: Culvert, discharge: float, k: float, g: float) -> float: ...
def culvert_outlet_control_headwater(
    culvert: Culvert, discharge: float, k: float, g: float, outlet_depth: float, slope: float
) -> float: ...
def flow_area(section: Section, depth: float) -> float: ...
def wetted_perimeter(section: Section, depth: float) -> float: ...
def top_width(section: Section, depth: float) -> float: ...
def hydraulic_radius(section: Section, depth: float) -> float: ...
def centroid_depth(section: Section, depth: float) -> float: ...
def froude_number(section: Section, depth: float, discharge: float, g: float) -> float: ...
def critical_depth(section: Section, discharge: float, g: float) -> float: ...
def specific_energy(section: Section, depth: float, discharge: float, g: float) -> float: ...
def alternate_depth(section: Section, depth: float, discharge: float, g: float) -> float: ...
def specific_force(section: Section, depth: float, discharge: float, g: float) -> float: ...
def sequent_depth(section: Section, depth: float, discharge: float, g: float) -> float: ...
def jump_head_loss(section: Section, depth: float, discharge: float, g: float) -> float: ...
def culvert_full_flow_discharge(culvert: Culvert, loss: float, k: float, g: float) -> float: ...
def culvert_outlet_control_discharge(
    culvert: Culvert, headwater: float, k: float, g: float, outlet_depth: float, slope: float
) -> float: ...
def minimum_specific_energy(section: Section, discharge: float, g: float) -> float: ...
def energy_discharge(section: Section, depth: float, energy: float, g: float) -> float: ...
def max_discharge_at_energy(section: Section, energy: float, g: float) -> float: ...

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
    expected_value: float | None
    found_value: float | None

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
flow_area_f32 = flow_area
wetted_perimeter_f32 = wetted_perimeter
top_width_f32 = top_width
hydraulic_radius_f32 = hydraulic_radius
centroid_depth_f32 = centroid_depth
froude_number_f32 = froude_number
critical_depth_f32 = critical_depth
specific_energy_f32 = specific_energy
alternate_depth_f32 = alternate_depth
specific_force_f32 = specific_force
sequent_depth_f32 = sequent_depth
jump_head_loss_f32 = jump_head_loss
culvert_full_flow_discharge_f32 = culvert_full_flow_discharge
culvert_outlet_control_discharge_f32 = culvert_outlet_control_discharge
minimum_specific_energy_f32 = minimum_specific_energy
energy_discharge_f32 = energy_discharge
max_discharge_at_energy_f32 = max_discharge_at_energy
