"""Given the second binding set, when imported, then all names exist."""

import pytest
import ricemath_fluid_channel as channel

NAMES = [
    "friction_slope",
    "gvf_slope",
    "direct_step_length",
    "profile_class",
    "standard_step_depth",
    "standard_step_profile",
    "manning_discharge",
    "chezy_discharge",
    "critical_slope",
    "manning_roughness",
    "chezy_coefficient",
    "mean_boundary_shear_stress",
    "rectangular_weir_discharge",
    "v_notch_weir_discharge",
    "broad_crested_weir_discharge",
    "rectangular_weir_head",
    "trapezoidal_weir_discharge",
    "trapezoidal_weir_head",
    "v_notch_weir_head",
]


@pytest.mark.parametrize("name", NAMES)
@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_public_names(name: str, suffix: str) -> None:
    """Given either precision, when imported, then the function is public."""
    assert callable(getattr(channel, name + suffix))
