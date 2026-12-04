"""Given ctypes bindings, when called, then preserve Rust bits and C details."""

import ast
import ctypes as ct
import inspect
import os
import struct
import subprocess
import sys
from dataclasses import fields
from pathlib import Path

import pytest
import ricemath_fluid_channel as channel
from ricemath_fluid_channel import _functions, _native

ROOT = Path(__file__).resolve().parents[2]
# The native Rust fixture_results run writes hexadecimal f64 bits; f32 results
# are widened exactly by Rust. No expected numerical value is handwritten here.
ROWS = [
    line.split("\t")
    for line in Path(
        os.environ.get("RICEMATH_FLUID_CHANNEL_RESULTS", ROOT / "target/python/fixture_results.tsv")
    )
    .read_text()
    .splitlines()
    if line.startswith("R\t")
]
NAMES = list(_native.EXPORTS)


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
            shape(**dict(zip([field.name for field in fields(shape)], flat[:width], strict=True))),
            *flat[width:],
        ]
        result = getattr(channel, name + suffix)(*values)
        fmt = "<f" if suffix else "<d"
        assert struct.pack(fmt, result) == struct.pack(fmt, numbers(expected)[0])
        count += 1
    assert count >= 2


@pytest.mark.parametrize(
    "name",
    [
        "culvert_full_flow_loss",
        "flow_area",
        "critical_depth",
        "specific_energy",
        "specific_force",
        "normal_depth",
    ],
)
@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_error_details(name: str, suffix: str) -> None:
    """Given invalid input, when called, then copy the C status and detail."""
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
    assert isinstance(error, ValueError)
    assert (error.status, error.name, error.reason, error.position) == (
        status,
        detail.field.decode(),
        detail.reason.decode(),
        (status >> 8) - 1,
    )
    assert (error.kind, error.kind_name) == (status & 255, "invalid_input")


def test_package() -> None:
    """Given the package, when inspected, then names, signatures and version agree."""
    stub = (ROOT / "python/ricemath_fluid_channel/__init__.pyi").read_text()
    tree = ast.parse(stub)
    definitions = {node.name: node for node in tree.body if isinstance(node, ast.FunctionDef)}
    for name in channel.__all__:
        assert name in stub
        definition = definitions.get(name.removesuffix("_f32"))
        if definition:
            assert list(inspect.signature(getattr(channel, name)).parameters) == [
                arg.arg for arg in definition.args.args
            ]
    assert channel.__version__ == next(
        line.split('"')[1]
        for line in (ROOT / "Cargo.toml").read_text().splitlines()
        if line.startswith("version =")
    )
    assert ct.sizeof(_native.Detail) == 208


def test_missing_library(tmp_path: Path) -> None:
    """Given a missing override, when imported, then identify both library paths."""
    missing = str(tmp_path / "missing.so")
    result = subprocess.run(
        [sys.executable, "-c", "import ricemath_fluid_channel"],
        env=os.environ | {"RICEMATH_FLUID_CHANNEL_LIB": missing},
        capture_output=True,
        text=True,
        check=False,
    )
    assert result.returncode != 0
    assert "LibraryNotFoundError" in result.stderr
    assert missing in result.stderr
    assert "target/release" in result.stderr
