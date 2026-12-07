"""Replay every Rust fixture row with equal result bits and error fields.

The independent table preserves the numbered Rust stream order. Only pytest and
standard-library helpers are used; no expected numerical values are handwritten.
"""

from __future__ import annotations

import importlib.machinery
import importlib.util
import os
import re
import struct
import sys
from dataclasses import dataclass, replace
from pathlib import Path
from types import ModuleType, SimpleNamespace
from typing import TYPE_CHECKING, cast

if TYPE_CHECKING:
    from collections.abc import Sequence

import pyrmfluidchannel as channel
import pytest
from pyrmfluidchannel import _errors, _functions

PYO3 = "pyrmfluidchannel._native_pyo3"

# Each entry supplies the public function and zero-based integer argument positions
# in the flat Rust stream. Dict insertion order is the stream's function ID order.
FUNCTIONS = {
    function.__name__: (function, integers)
    for function, integers in (
        (channel.manning_discharge, (4,)),
        (channel.chezy_discharge, (4,)),
        (channel.critical_slope, (4,)),
        (channel.normal_depth, (4,)),
        (channel.chezy_normal_depth, (4,)),
        (channel.friction_slope, (4,)),
        (channel.gvf_slope, (4,)),
        (channel.standard_step_depth, (4,)),
        (channel.direct_step_length, (4, 12)),
        (channel.culvert_full_flow_loss, (6,)),
        (channel.culvert_outlet_control_headwater, (6,)),
        (channel.flow_area, (4,)),
        (channel.wetted_perimeter, (4,)),
        (channel.top_width, (4,)),
        (channel.hydraulic_radius, (4,)),
        (channel.centroid_depth, (4,)),
        (channel.froude_number, (4,)),
        (channel.critical_depth, (4,)),
        (channel.specific_energy, (4,)),
        (channel.alternate_depth, (4,)),
        (channel.specific_force, (4,)),
        (channel.sequent_depth, (4,)),
        (channel.jump_head_loss, (4,)),
        (channel.rectangular_weir_discharge, ()),
        (channel.v_notch_weir_discharge, ()),
        (channel.broad_crested_weir_discharge, ()),
        (channel.rectangular_weir_head, ()),
        (channel.culvert_full_flow_discharge, (6,)),
        (channel.culvert_outlet_control_discharge, (6,)),
        (channel.minimum_specific_energy, (4,)),
        (channel.energy_discharge, (4,)),
        (channel.max_discharge_at_energy, (4,)),
        (channel.profile_class, (4,)),
        (channel.standard_step_profile, (4, 11)),
        (channel.manning_roughness, (4,)),
        (channel.chezy_coefficient, (4,)),
        (channel.mean_boundary_shear_stress, (4,)),
        (channel.trapezoidal_weir_discharge, ()),
        (channel.trapezoidal_weir_head, ()),
        (channel.v_notch_weir_head, ()),
    )
}
NAMES = tuple(FUNCTIONS)


@dataclass(frozen=True)
class Row:
    """One decoded reference call, safe to share between replay threads."""

    precision: str
    name: str
    case: str
    arguments: tuple[float, ...]
    expected: str
    status: int
    field: str


def numbers(text: str) -> tuple[float, ...]:
    """Decode canonical binary64 bit strings, including widened binary32 values."""
    if text == "-":
        return ()
    assert re.fullmatch(r"[0-9a-f]{16}(,[0-9a-f]{16})*", text), f"invalid bits: {text}"
    return tuple(struct.unpack(">d", bytes.fromhex(value))[0] for value in text.split(","))


def decode_line(line: str) -> Row:
    """Validate and decode one R line without executing a binding call."""
    fields = line.split("\t")
    assert len(fields) == 8, f"R column count: {line}"
    tag, precision, identifier, case, args, expected, status, field = fields
    assert tag == "R", f"unexpected tag: {tag}"
    assert precision in {"f64", "f32"}, f"unexpected precision: {precision}"
    assert re.fullmatch(r"0|[1-9][0-9]*", identifier), f"invalid function ID: {identifier}"
    assert int(identifier) < len(NAMES), f"unknown function ID: {identifier}"
    assert re.fullmatch(r"0|[1-9][0-9]*", status), f"invalid status: {status}"
    numbers(expected)
    return Row(precision, NAMES[int(identifier)], case, numbers(args), expected, int(status), field)


def read_replay() -> tuple[list[Row], int]:
    """Read the explicitly configured stream; reject absent or malformed trailers."""
    selected = os.environ.get("RICEMATH_FLUID_CHANNEL_RESULTS")
    assert selected, "RICEMATH_FLUID_CHANNEL_RESULTS must name the Rust fixture_results.tsv"
    rows = []
    end = None
    for line in Path(selected).read_text(encoding="utf-8").splitlines():
        assert end is None, "row or duplicate END after END"
        if line.startswith("END "):
            assert re.fullmatch(r"END [0-9]+", line), f"invalid END: {line}"
            end = int(line[4:])
        else:
            rows.append(decode_line(line))
    assert end is not None, "missing END count"
    return rows, end


def arguments(row: Row) -> Sequence[object]:
    """Adapt flat stream values to public records, pairs and mutable profile output."""
    _, integers = FUNCTIONS[row.name]
    flat = list(row.arguments)
    for index in integers:
        value = flat[index]
        assert value == int(value), "nonintegral argument"
        assert 0 <= value <= 0xFFFF_FFFF, "integer out of range"
        flat[index] = int(value)
    if row.name.startswith("culvert_"):
        return [channel.Culvert(*flat[:6], barrel=int(flat[6])), *flat[7:]]
    if "_weir_" in row.name:
        return flat
    section, rest = channel.Section(*flat[:4], kind=int(flat[4])), flat[5:]
    if row.name == "direct_step_length":
        return [section, *rest[:5], tuple(rest[5:7]), rest[7]]
    if row.name == "standard_step_profile":
        count = int(rest[6])
        assert len(rest) == 7 + 2 * count, "invalid profile array lengths"
        return [section, channel.Reach(*rest[:5]), rest[5], rest[7 : 7 + count], rest[7 + count :]]
    return [section, *rest]


def compiled() -> ModuleType | None:
    """Return the pyo3 module: the one in use, else the build named by RICEMATH_FLUID_CHANNEL_PYO3."""
    if channel.BACKEND == "pyo3" or PYO3 in sys.modules:
        return sys.modules[PYO3]
    path = os.environ.get("RICEMATH_FLUID_CHANNEL_PYO3")
    if not path:
        return None
    loader = importlib.machinery.ExtensionFileLoader(PYO3, path)
    spec = importlib.util.spec_from_file_location(PYO3, path, loader=loader)
    assert spec is not None
    module = importlib.util.module_from_spec(spec)
    sys.modules[PYO3] = module
    loader.exec_module(module)
    return module


def layer(backend: str) -> SimpleNamespace:
    """Return the functions and the root error class of one backend: ctypes or pyo3."""
    if backend == "ctypes":
        source: ModuleType | None = _functions
        error = _errors.FluidChannelError
    else:
        source = compiled()
        if source is None:
            pytest.skip("the pyo3 module is not installed and RICEMATH_FLUID_CHANNEL_PYO3 is unset")
        error = source.FluidChannelError
    names = [name + suffix for name in FUNCTIONS for suffix in ("", "_f32")]
    return SimpleNamespace(error=error, **{name: getattr(source, name) for name in names})


@pytest.fixture(params=["ctypes", "pyo3"])
def backend(request: pytest.FixtureRequest) -> SimpleNamespace:
    """Each replay test runs through the ctypes layer and through the pyo3 module."""
    return layer(request.param)


def compare_call(row: Row, backend: SimpleNamespace | None = None) -> str | None:
    """Execute one independent public call; return a diagnostic only on mismatch."""
    # The table and adapter pair each heterogeneous signature with its arguments.
    calls = backend if backend is not None else channel
    function = getattr(calls, row.name + ("_f32" if row.precision == "f32" else ""))
    root = calls.error if backend is not None else channel.FluidChannelError
    values = arguments(row)
    status, field, actual = 0, "-", "-"
    try:
        result = function(*values)
        if row.name == "standard_step_profile":
            results = cast("list[float]", values[-1])
        else:
            assert result is not None, "scalar function returned no result"
            results = [result]
        actual = ",".join(struct.pack(">d", value).hex() for value in results) or "-"
    except root as error:
        status, field = error.status, error.name or "-"
    if (status, actual, field) == (row.status, row.expected, row.field):
        return None
    return (
        f"{row.precision} {row.name} {row.case}: "
        f"expected {row.status} {row.expected} {row.field}; got {status} {actual} {field}"
    )


def test_fixture_rows_replay(backend: SimpleNamespace) -> None:
    """Given a Rust stream, when every row runs, then status, bits and fields agree."""
    rows, _ = read_replay()
    differences = [
        difference for row in rows if (difference := compare_call(row, backend)) is not None
    ]
    assert not differences, f"{len(differences)} replay differences:\n" + "\n".join(
        differences[:10]
    )


def test_every_function_covered() -> None:
    """Given the stream, when counted, then all function pairs exist and END agrees."""
    rows, end = read_replay()
    assert len(rows) == end, f"END count {end}; read {len(rows)}"
    expected = {(precision, name) for precision in ("f64", "f32") for name in FUNCTIONS}
    assert {(row.precision, row.name) for row in rows} == expected


def test_results_environment_required(monkeypatch: pytest.MonkeyPatch) -> None:
    """Given no results variable, when read, then fail and name the missing variable."""
    monkeypatch.delenv("RICEMATH_FLUID_CHANNEL_RESULTS", raising=False)
    with pytest.raises(AssertionError, match="RICEMATH_FLUID_CHANNEL_RESULTS"):
        read_replay()


@pytest.mark.parametrize("member", ["expected", "status", "field"])
def test_comparison_detects_changes(member: str, backend: SimpleNamespace) -> None:
    """Given a changed bit, code or field, when compared, then report the fixture case."""
    rows, _ = read_replay()
    row = next(row for row in rows if row.status == 0 and row.expected != "-")
    changed = {
        "expected": f"{int(row.expected, 16) ^ 1:016x}",
        "status": row.status + 1,
        "field": row.field + "changed",
    }
    difference = compare_call(replace(row, **{member: changed[member]}), backend)
    assert difference is not None
    assert row.case in difference
