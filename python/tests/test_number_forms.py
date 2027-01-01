"""Number dispatch preserves float bits and checks exact inputs before rounding."""

import csv
import importlib
import re
import struct
import sys
from collections.abc import Callable
from dataclasses import replace
from fractions import Fraction
from pathlib import Path
from types import ModuleType

import pyrmathfluidchannel as channel
import pytest
from pyrmathfluidchannel import _expansion, _functions, _number_forms, _numbers
from pyrmathfluidchannel._numbers import _convert as convert


def test_rounded_integer_rejects_loss() -> None:
    """Given an inexact integer, when rounded geometry runs, then it refuses the input."""
    with pytest.raises((ValueError, OverflowError)):
        channel.flow_area(channel.Section(width=1.0), 2**53 + 1)


def test_ratio_and_bool() -> None:
    """Given fractions or bool, when geometry runs, then fractions work and bool fails."""
    assert channel.flow_area(channel.Section(width=Fraction(3)), Fraction(2)) == 6.0
    with pytest.raises(TypeError):
        channel.flow_area(channel.Section(width=3.0), depth=True)


ROOT = Path(__file__).resolve().parents[2]
with (ROOT / "docs/number-forms.tsv").open() as stream:
    ROWS = {row["function"]: row for row in csv.DictReader(stream, delimiter="\t")}


def example(name: str) -> tuple:
    """Translate the table's small Rust literal grammar, without evaluating source code."""
    text = ROWS[name]["example"].replace("_f64", "")
    text = re.sub(r"&mut \[0\.0; 2\]", "[0.0, 0.0]", text)
    text = text.replace("&[", "[")
    constructors = {
        "Section::Rectangular": "Section",
        "Reach": "Reach",
        "Compound": "compound",
    }
    if "Culvert {" in text:
        fields = dict(re.findall(r"(span|rise|length|n|entrance_loss): ([0-9.]+)", text))
        end = text.rindex("}")
        record = channel.Culvert(
            barrel=channel.Barrel.BOX, **{k: float(v) for k, v in fields.items()}
        )
        return (record, *(float(x) for x in text[end + 2 :].split(", ")))
    for prefix, constructor in constructors.items():
        if prefix + " {" in text or "&" + prefix + " {" in text:
            end = text.index("}")
            fields = dict(re.findall(r"(\w+): ([0-9.]+)", text[:end]))
            tail = text[end + 2 :]
            if constructor == "compound":
                return (*map(float, fields.values()), *map(float, tail.split(", ")))
            record = getattr(channel, constructor)(**{k: float(v) for k, v in fields.items()})
            # Reach occurs only in the output-buffer example.
            if "Reach {" in tail:
                reach_end = tail.index("}")
                reach = channel.Reach(
                    **{k: float(v) for k, v in re.findall(r"(\w+): ([0-9.]+)", tail[:reach_end])}
                )
                return record, reach, 2.0, [1.0, 2.0], [0.0, 0.0]
            values = []
            for token in re.findall(r"\[[^]]+\]|[^,\s][^,]*", tail):
                item = token.strip()
                values.append(
                    [float(x) for x in item.strip("[]").split(",")]
                    if item.startswith("[")
                    else float(item)
                )
            if name == "direct_step_length":
                values[-1] = int(values[-1])
            return (record, *values)
    return tuple(float(x) for x in text.split(", "))


def binding(name: str) -> ModuleType:
    """Return the module that already exposes the function."""
    return _expansion if name in _expansion.EXPANSION_FUNCTIONS else channel


def mapped(name: str, args: tuple, transform: Callable) -> tuple:
    """Map all real inputs, keeping count and tag arguments unchanged."""
    return tuple(
        convert(key, value, transform)
        for key, value in zip(_number_forms.FORMS[name][0].split(), args, strict=True)
    )


def test_coverage() -> None:
    """Given the index, when coverage runs, then every bound form exists or has a reason."""
    bound = _functions.FUNCTIONS | _functions.PART2_FUNCTIONS | _expansion.EXPANSION_FUNCTIONS
    assert set(_number_forms.FORMS) == set(bound)
    page = (ROOT / "python/README.md").read_text()
    for name, row in ROWS.items():
        if row["f64"] == "-":
            continue
        if name not in bound:
            assert f"`{name}`" in page
            continue
        metadata = _number_forms.FORMS[name]
        assert metadata[1:4] == (row["f32"], row["ratio"], row["integer"])
        assert callable(getattr(binding(name), name))
        if row["f32"] != "-":
            assert callable(getattr(binding(name), name + "_f32"))
        if row["ratio"] == "-":
            assert f"`{name}`" in page


@pytest.mark.parametrize("name", sorted(_number_forms.FORMS))
def test_each_ratio_example(name: str) -> None:
    """Given each table example, when exact inputs run, then results agree with plain calls."""
    if ROWS[name]["ratio"] == "-":
        return
    args = example(name)
    function = getattr(binding(name), name)
    plain = function(*args)
    rational = function(*mapped(name, args, lambda x: Fraction(str(x))))
    assert float(rational) == pytest.approx(plain, rel=2e-14, abs=1e-14)
    assert isinstance(rational, Fraction) == (ROWS[name]["ratio"] == "exact")
    # An integral Fraction and an int must choose equivalent exact routes.
    integers = mapped(name, args, lambda x: int(x) if float(x).is_integer() else Fraction(str(x)))
    assert function(*integers) == rational


@pytest.mark.parametrize("name", sorted(_number_forms.FORMS))
def test_each_float32_example(name: str) -> None:
    """Given float32 arguments, when a plain name runs, then it uses the f32 backend."""
    numpy = pytest.importorskip("numpy")
    args = mapped(name, example(name), numpy.float32)
    module = binding(name)
    got = getattr(module, name)(*args)
    expected = getattr(module, name + "_f32")(*args)
    if got is not None:
        assert struct.pack("d", got) == struct.pack("d", expected)


def test_bounds_and_mixed_inputs() -> None:
    """Given boundary values, when dispatched, then invalid conversions fail before arithmetic."""
    section = channel.Section(width=1.0)
    with pytest.raises(ValueError, match=r"represent|exact|rounded"):
        channel.flow_area(channel.Section(width=1), 2**53 + 1)
    with pytest.raises(ValueError, match="exactly"):
        channel.flow_area(section, 2**53 + 1)
    with pytest.raises(ValueError, match="exactly"):
        channel.flow_area(replace(section, width=2**53 + 1), 1.0)
    with pytest.raises(ZeroDivisionError):
        channel.flow_area(section, Fraction(1, 0))
    with pytest.raises(OverflowError, match="float32"):
        channel.flow_area_f32(section, 1e40)
    with pytest.raises(TypeError, match="bool"):
        channel.flow_area(replace(section, width=True), 1.0)
    assert channel.flow_area(section, Fraction(1, 2)) == 0.5
    assert _expansion.shields_parameter(2**53 + 1, 2, 1, 1, 1) == Fraction(2**53 + 1)


def test_numpy_is_not_imported(monkeypatch: pytest.MonkeyPatch) -> None:
    """Given a clean interpreter, when the package loads, then numpy stays unloaded."""
    monkeypatch.setitem(sys.modules, "numpy", None)
    importlib.reload(_numbers)
    assert channel.flow_area(channel.Section(width=3.0), 2.0) == 6.0
    assert sys.modules["numpy"] is None
