"""Given the expansion functions, when the Rust tables replay, Python agrees at Rust's tolerance."""

from pathlib import Path

import pytest
from pyrmathfluidchannel import _expansion

DATA = Path(__file__).resolve().parents[2] / "tests/data"


def rows(name: str) -> list[list[str]]:
    """Return the data rows of one table file, split on tabs."""
    lines = (DATA / name).read_text().splitlines()
    return [line.split("\t") for line in lines if not line.startswith("#")][1:]


def number(text: str) -> float:
    """Return the value of one table cell; a dash is zero."""
    return 0.0 if text == "-" else float(text)


@pytest.mark.parametrize(("suffix", "rel"), [("", 1e-13), ("_f32", 2e-5)])
def test_shapes_agree_with_rust(suffix: str, rel: float) -> None:
    """Each shape row agrees with the Rust value."""
    table = rows("shapes.tsv")
    assert len(table) == 40
    for row in table:
        count = len(_expansion.EXPANSION_FUNCTIONS[row[0]].split())
        if row[0].startswith("parabola"):
            args = [number(x) for x in row[1:3]]
        else:
            # Compound rows: columns 1-5 are the section, 6 the depth, 7-9 the roughness set.
            args = [number(x) for x in row[1:10]][:count]
        got = getattr(_expansion, row[0] + suffix)(*args)
        want = number(row[10])
        assert abs(got - want) <= rel * abs(want), row


@pytest.mark.parametrize(("suffix", "rel"), [("", 1e-13), ("_f32", 2e-5)])
def test_sediment_agrees_with_rust(suffix: str, rel: float) -> None:
    """Each sediment row agrees with the Rust value."""
    table = rows("sediment.tsv")
    assert len(table) == 24
    for row in table:
        tau, tc, rs, r, d, g, nu, want = (number(x) for x in row[1:9])
        by_name = {
            "shields_parameter": (tau, rs, r, d, g),
            "critical_shear_stress": (tc, rs, r, d, g),
            "bedload_mpm": (tau, tc, rs, r, d, g),
            "bedload_eb": (tau, tc, rs, r, d, g, nu),
        }
        got = getattr(_expansion, row[0] + suffix)(*by_name[row[0]])
        assert abs(got - want) <= rel * abs(want), row


def test_error_is_raised() -> None:
    """A bad input raises an error."""
    with pytest.raises(Exception, match=r"."):
        getattr(_expansion, "parabola_area" + "")(-1.0, 1.0)
