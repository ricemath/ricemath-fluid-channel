"""Given ctypes bindings, when called, then preserve Rust bits and C details."""

import ast
import ctypes as ct
import inspect
import os
import struct
import subprocess
import sys
from pathlib import Path

import pytest
import ricemath_fluid_channel as channel
from ricemath_fluid_channel import _errors, _functions, _native

ROOT = Path(__file__).resolve().parents[2]
# The native Rust fixture_results run writes hexadecimal f64 bits; f32 results
# are widened exactly by Rust. No expected numerical value is handwritten here.
RESULTS = Path(
    os.environ.get("RICEMATH_FLUID_CHANNEL_RESULTS", ROOT / "target/python/fixture_results.tsv")
)
ROWS = [line.split("\t") for line in RESULTS.read_text().splitlines() if line.startswith("R\t")]
NAMES = list(_native.EXPORTS)
PUBLIC = [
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
]


def numbers(text: str) -> list[float]:
    """Decode Rust's hexadecimal reference bit patterns."""
    return [struct.unpack("<d", bytes.fromhex(value)[::-1])[0] for value in text.split(",")]


@pytest.mark.parametrize("name", _functions.FUNCTIONS)
@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_core_bits(name: str, suffix: str) -> None:
    """Given Rust results, when every valid fixture runs, then match bits."""
    count = 0
    for _, precision, identifier, _, args, expected, status, _ in ROWS:
        if (
            precision != ("f32" if suffix else "f64")
            or NAMES.index(name) != int(identifier)
            or status != "0"
        ):
            continue
        flat = numbers(args)
        shape = channel.Culvert if name.startswith("culvert_") else channel.Section
        width = 7 if shape is channel.Culvert else 5
        values = [
            getattr(channel, shape.__name__)(*flat[: width - 1], int(flat[width - 1])),
            *flat[width:],
        ]
        result = getattr(channel, name + suffix)(*values)
        fmt = "<f" if suffix else "<d"
        assert struct.pack(fmt, result) == struct.pack(fmt, numbers(expected)[0])
        if count == 0:
            keywords = dict(zip(_functions.FUNCTIONS[name].split(), values, strict=True))
            assert getattr(channel, name + suffix)(**keywords) == result
        count += 1
    assert count >= 2

    first, *rest = _functions.FUNCTIONS[name].split()
    shape = channel.Culvert() if first == "culvert" else channel.Section()
    native_shape, detail = _native.STRUCTS[first, suffix](), _native.Detail()
    output = (ct.c_float if suffix else ct.c_double)()
    args = [1.0] * len(rest)
    status = getattr(_native.LIB, "rm_fluidchannel_" + name + suffix)(
        ct.byref(native_shape), *args, ct.byref(output), ct.byref(detail)
    )
    with pytest.raises(channel.InvalidInputError) as caught:
        getattr(channel, name + suffix)(shape, *args)
    error = caught.value
    assert (error.status, error.name, error.reason, error.position) == (
        status,
        detail.field.decode(),
        detail.reason.decode(),
        (status >> 8) - 1,
    )
    assert (error.expected, error.found, error.index) == (None, None, None)
    assert (error.expected_value, error.found_value) == (None, None)
    assert isinstance(error, ValueError)
    assert (error.kind, error.kind_name) == (status & 255, "invalid_input")


def test_package(tmp_path: Path) -> None:
    """Given the package, when inspected, then names, signatures and version agree."""
    stub = (ROOT / "python/ricemath_fluid_channel/__init__.pyi").read_text()
    tree = ast.parse(stub)
    definitions = {node.name: node for node in tree.body if isinstance(node, ast.FunctionDef)}
    for node in tree.body:
        if isinstance(node, ast.Assign) and isinstance(node.value, ast.Name):
            for target in node.targets:
                assert isinstance(target, ast.Name)
                definitions[target.id] = definitions[node.value.id]
    declared = {node.name for node in tree.body if isinstance(node, ast.ClassDef)}
    declared.update(definitions)
    declared.update(
        alias.asname or alias.name
        for node in tree.body
        if isinstance(node, ast.ImportFrom)
        for alias in node.names
    )
    for name in vars(channel)["__all__"]:
        assert name in declared
        definition = definitions.get(name)
        if definition:
            assert list(inspect.signature(getattr(channel, name)).parameters) == [
                arg.arg for arg in definition.args.args
            ]
    assert f'version = "{channel.__version__}"' in (ROOT / "Cargo.toml").read_text()
    assert ct.sizeof(_native.Detail) == 208

    missing = str(tmp_path / "missing.so")
    result = subprocess.run(
        [sys.executable, "-c", "import ricemath_fluid_channel"],
        env=os.environ | {"RICEMATH_FLUID_CHANNEL_LIB": missing},
        capture_output=True,
        text=True,
        check=False,
    )
    assert result.returncode != 0
    for message in ("LibraryNotFoundError", missing, "target/release"):
        assert message in result.stderr


def test_public_functions() -> None:
    """Given this row, when exporting functions, then expose exactly its 21 pairs."""
    assert set(_functions.FUNCTIONS) == set(PUBLIC)
    for name in PUBLIC:
        function = getattr(channel, name)
        assert function.__name__ == name
        assert function.__doc__
        assert getattr(channel, name + "_f32").__name__ == name + "_f32"


@pytest.mark.parametrize("kind", range(1, 8))
def test_error_kinds(kind: int) -> None:
    """Given every C kind and set bit, when checked, then copy the local detail."""
    detail = _native.Detail(
        set=31, expected=2, found=3, index=4, expected_value=5.0, found_value=6.0
    )
    with pytest.raises(_errors.ERRORS[kind]) as caught:
        _errors.check(kind, detail)
    error = caught.value
    assert (error.status, error.kind, error.position) == (kind, kind, None)
    assert error.kind_name == _native.LIB.rm_fluidchannel_error_kind_name(kind).decode()
    assert (error.expected, error.found, error.index) == (2, 3, 4)
    assert (error.expected_value, error.found_value) == (5.0, 6.0)
