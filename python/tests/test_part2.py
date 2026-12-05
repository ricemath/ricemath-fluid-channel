"""Given the second binding set, when called, then preserve Rust bits and C details."""

import ctypes as ct
import struct

import pytest
import ricemath_fluid_channel as channel
from ricemath_fluid_channel import _functions, _native
from test_part1 import ROWS, numbers

NAMES = [*_native.EXPORTS, *_functions.ADDITIONS]


def arguments(name: str, flat: list[float]) -> list[object]:
    """Convert Rust reference arguments into the public Rust-order signatures."""
    if name.endswith(("_weir_discharge", "_weir_head")):
        return flat
    section = channel.Section(*flat[:4], int(flat[4]))
    rest = flat[5:]
    if name == "direct_step_length":
        return [section, *rest[:5], tuple(rest[5:7]), int(rest[7])]
    if name == "standard_step_profile":
        count = int(rest[6])
        return [section, channel.Reach(*rest[:5]), rest[5], rest[7 : 7 + count], rest[7 + count :]]
    return [section, *rest]


@pytest.mark.parametrize("name", _functions.PART2_FUNCTIONS)
@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_core_bits(name: str, suffix: str) -> None:
    """Given Rust reference runs, when valid inputs run, then match both precision bits."""
    # fixture_results runs Rust core functions and writes their bits as hex.
    # Expected values come only from that run; f32 is compared using struct.pack("<f", v).
    count = 0
    for _, precision, identifier, _, args, expected, status, _ in ROWS:
        if (
            precision != ("f32" if suffix else "f64")
            or NAMES[int(identifier)] != name
            or status != "0"
        ):
            continue
        values = arguments(name, numbers(args))
        function = getattr(channel, name + suffix)
        result = function(*values)
        results = values[-1] if name == "standard_step_profile" else [result]
        fmt = "<f" if suffix else "<d"
        assert [struct.pack(fmt, v) for v in results] == [
            struct.pack(fmt, v) for v in numbers(expected)
        ]
        if count == 0:
            assert (
                function(**dict(zip(_functions.PART2_FUNCTIONS[name].split(), values, strict=True)))
                == result
            )
        count += 1
    assert count >= 2


@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize(
    ("name", "args"),
    [
        ("friction_slope", [channel.Section(width=3), -1, 1, 0.013, 1]),
        ("standard_step_depth", [channel.Section(width=3), 1, 0.013, 0.001, 1, 9.81, 1, 0]),
        ("manning_discharge", [channel.Section(width=3), 1, 0, 0.001, 1]),
        ("rectangular_weir_discharge", [0, 1, 0.6, 9.81]),
    ],
)
def test_error_details(name: str, args: list[object], suffix: str) -> None:
    """Given an invalid input in each module, when called, then preserve C error details."""
    values = dict(zip(_functions.PART2_FUNCTIONS[name].split(), args, strict=True))
    if name == "standard_step_depth":
        values["reach"] = channel.Reach(
            *(values.pop(arg) for arg in ["discharge", "n", "slope", "k", "g"])
        )
        values = {arg: values[arg] for arg in _native.EXPORTS[name].split()}
    native = [
        ct.byref(_native.STRUCTS[arg, suffix](**vars(v))) if arg in _native.LAYOUTS else v
        for arg, v in values.items()
    ]
    out, detail = (ct.c_float if suffix else ct.c_double)(), _native.Detail()
    status = getattr(_native.LIB, "rm_fluidchannel_" + name + suffix)(
        *native, ct.byref(out), ct.byref(detail)
    )
    with pytest.raises(channel.InvalidInputError) as caught:
        getattr(channel, name + suffix)(*args)
    error = caught.value
    assert (error.status, error.name, error.reason, error.position) == (
        status,
        detail.field.decode(),
        detail.reason.decode(),
        (status >> 8) - 1,
    )


def test_public_functions() -> None:
    """Given part 2, when inspected, then expose all 19 named pairs independently of the table."""
    expected = {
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
    }
    assert set(_functions.PART2_FUNCTIONS) == expected
    for name in expected:
        for suffix in ("", "_f32"):
            exported = name + suffix
            assert exported in channel.__all__
            function = getattr(channel, exported)
            assert callable(function)
            assert function.__name__ == exported
            assert function.__doc__
