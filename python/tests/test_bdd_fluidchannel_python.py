# pyright: reportArgumentType=false, reportCallIssue=false
"""Scenarios of tests/features/fluidchannel_python.feature, one plain test function each.

pytest-bdd is not installed on the gate machine: the Given, When and Then steps are comments.
"""

import inspect
import math
import re
import sys
from pathlib import Path

import pyrmathfluidchannel as channel
import pytest
from pyrmathfluidchannel import _functions, _uncertain

ROOT = Path(__file__).resolve().parents[2]
RECT = channel.Section(width=3.0, kind=0)
ARGS = {
    "depth": 0.5, "discharge": 1.2, "g": 9.81, "n": 0.013, "slope": 0.001, "k": 1.0, "c": 50.0,
    "energy": 1.5, "dx": 5.0, "loss": 0.2, "headwater": 1.5, "outlet_depth": 0.4, "density": 1000.0,
    "width": 2.0, "head": 0.3, "cd": 0.6, "angle": 1.2, "side_slope": 1.5,
}  # fmt: skip
CULVERT = channel.Culvert(diameter=1.0, length=20.0, n=0.013, entrance_loss=0.5, barrel=0)
IN_SCOPE = [
    name
    for name, parameters in (_functions.FUNCTIONS | _functions.PART2_FUNCTIONS).items()
    if hasattr(_functions.LIB, f"rm_fluidchannel_{name}_propagate")
]


class Num:
    """A caller number: an affine form over independent unit sources, with its covariance."""

    def __init__(
        self, nominal: float, terms: dict[object, float] | None = None, sd: float = 0.0
    ) -> None:
        """Init."""
        self.nominal = nominal
        self.fixed: float | None = None
        self.terms = dict(terms) if terms is not None else {self: sd}

    @property
    def std_dev(self) -> float:
        """Std dev."""
        if self.fixed is not None:
            return self.fixed
        return math.sqrt(sum(c * c for c in self.terms.values()))

    def covariance(self, other: "Num") -> float:
        """Covariance."""
        return sum(c * other.terms.get(key, 0.0) for key, c in self.terms.items())

    def combine(self, other: object, sign: float, scale: float = 1.0) -> "Num":
        """Combine."""
        if not isinstance(other, Num):
            return Num(self.nominal + sign * scale * float(other), self.terms)  # type: ignore[arg-type]
        keys = self.terms.keys() | other.terms.keys()
        terms = {k: self.terms.get(k, 0.0) + sign * other.terms.get(k, 0.0) for k in keys}
        return Num(self.nominal + sign * other.nominal, terms)

    def __add__(self, other: object) -> "Num":
        """Add."""
        return self.combine(other, 1.0)

    __radd__ = __add__

    def __sub__(self, other: object) -> "Num":
        """Sub."""
        return self.combine(other, -1.0)

    def __mul__(self, factor: float) -> "Num":
        """Mul."""
        return Num(self.nominal * factor, {k: c * factor for k, c in self.terms.items()})

    __rmul__ = __mul__


def case(name: str) -> dict[str, object]:
    """Return valid plain arguments by the plain signature of the function."""
    arguments: dict[str, object] = {}
    for key in inspect.signature(getattr(_functions, name)).parameters:
        arguments[key] = RECT if key == "section" else CULVERT if key == "culvert" else ARGS[key]
    return arguments


def plain_cases() -> list[tuple[str, dict[str, object]]]:
    """Return the in-scope functions with an argument set that the plain call accepts."""
    found = []
    for name in IN_SCOPE:
        arguments = case(name)
        try:
            getattr(channel, name)(**arguments)
        except channel.FluidChannelError:
            continue
        found.append((name, arguments))
    return found


def test_plain_python_compatibility(monkeypatch: pytest.MonkeyPatch) -> None:
    """Test plain python compatibility."""
    # Given plain arguments for every in-scope Python function
    cases = plain_cases()
    assert len(cases) >= 25
    reads: list[object] = []
    monkeypatch.setattr(_uncertain, "is_uncertain", reads.append)
    for name, arguments in cases:
        # When the existing API runs
        public, direct = getattr(channel, name), getattr(_functions, name)
        # Then signature, result bits and attribute reads are those of the plain call
        assert inspect.signature(public) == inspect.signature(direct)
        assert public.__name__ == name
        assert public(**arguments).hex() == direct(**arguments).hex()
        assert type(public(**arguments)) is float
    assert reads == []
    assert "pyrmathuncertain" not in sys.modules
    source = (ROOT / "python/pyrmathfluidchannel/_uncertain.py").read_text()
    assert "import pyrmathuncertain" not in source


def test_mixed_python_arguments() -> None:
    """Test mixed python arguments."""
    # Given an offline number class with nominal, std_dev and arithmetic operators
    for name, arguments in plain_cases():
        function = getattr(channel, name)
        base = function(**arguments)
        numeric = [k for k, v in arguments.items() if isinstance(v, float)]
        for combination in ([numeric[0]], numeric[-1:], numeric[:2], numeric):
            # When scalar arguments are replaced in their positions
            replaced = dict(arguments)
            steps = {}
            for key in combination:
                steps[key] = 1e-3 * abs(arguments[key])  # type: ignore[arg-type]
                replaced[key] = Num(arguments[key], sd=steps[key])  # type: ignore[arg-type]
            result = function(**replaced)
            # Then the nominal keeps the plain bits and the deviation follows the gradient
            assert result.nominal.hex() == base.hex(), name
            slopes = []
            for key in combination:
                up, down = dict(arguments), dict(arguments)
                half = steps[key] * 1e-3  # a small difference: the gradient, not the curvature
                up[key] = arguments[key] + half  # type: ignore[operator]
                down[key] = arguments[key] - half  # type: ignore[operator]
                slopes.append((function(**up) - function(**down)) / (2.0 * half) * steps[key])
            expected = math.sqrt(sum(s * s for s in slopes))
            assert result.std_dev == pytest.approx(expected, rel=1e-3, abs=1e-12), (
                name,
                combination,
            )


@pytest.mark.filterwarnings("ignore::pyrmathfluidchannel.NearLimitWarning")
def test_mixed_arguments_match_reference_file() -> None:
    """Test mixed arguments match reference file."""
    # Given the reference rows of flow_area and top_width with unit deviations
    kinds = {"rect": 0, "trap": 1, "tri": 2, "circ": 3}
    rows = [
        line.split("\t")
        for line in (ROOT / "tests/data/uncertain_reference.tsv").read_text().splitlines()
        if line and not line.startswith("#")
    ]
    checked = 0
    for row in rows:
        if row[0] != "flow_area" or row[1] not in ("rect", "trap"):
            continue
        p1, p2, depth = float(row[2]), float(row[3]), float(row[4])
        gradient = [float(x) for x in row[5:8]]
        unit = {"width": p1} if row[1] == "rect" else {"bottom_width": p1, "side_slope": p2}
        # When the depth alone is replaced by a number with deviation one
        result = channel.flow_area(channel.Section(**unit, kind=kinds[row[1]]), Num(depth, sd=1.0))
        # Then the value and the depth gradient of the reference are met
        assert result.nominal == pytest.approx(float(row[8]), rel=1e-12)
        assert result.std_dev == pytest.approx(abs(gradient[2]), rel=1e-9)
        checked += 1
    assert checked == 5


def test_python_correlation_survives_calls() -> None:
    """Test python correlation survives calls."""
    # Given two correlated inputs and one shared input used in two calls
    source = Num(0.0, {"s": 1.0})
    depth_a = Num(0.5, {"s": 0.01, "a": 0.002})
    depth_b = Num(0.6, {"s": 0.01, "b": 0.002})
    assert source.std_dev == 1.0
    # When the binding invokes _propagate and the caller subtracts the results
    first = channel.flow_area(RECT, depth_a)
    second = channel.flow_area(RECT, depth_b)
    difference = second - first
    # Then the difference has the combined-derivative deviation (width times the depth change)
    assert difference.std_dev == pytest.approx(3.0 * math.hypot(0.002, 0.002), rel=1e-9)
    # And identical calls on the shared input give zero
    same = channel.flow_area(RECT, depth_a) - channel.flow_area(RECT, depth_a)
    assert same.std_dev == pytest.approx(0.0, abs=1e-15)
    # And C receives the correlation matrix of two correlated inputs in one call
    right = Num(0.3, {"s": 0.004, "c": 0.003})
    left = Num(0.3, {"s": 0.004, "d": 0.003})
    matrix = _uncertain.correlation([left, right], [left.std_dev, right.std_dev])
    assert matrix is not None
    assert matrix[1] == pytest.approx(0.16 / 0.25)
    assert matrix[2] == matrix[1]
    jointly = channel.rectangular_weir_discharge(2.0, left, 0.6, 9.81)
    assert jointly.std_dev > 0.0


def test_python_near_limit() -> None:
    """Test python near limit."""
    # Given a C near_limit note at an input limit
    head = Num(0.3, sd=0.2)
    assert issubclass(channel.NearLimitWarning, UserWarning)
    # When Python returns the result
    with pytest.warns(channel.NearLimitWarning, match="head") as caught:
        result = channel.rectangular_weir_discharge(Num(2.0, sd=0.02), head, 0.6, 9.81)
    # Then the warning names the input and the result keeps its uncertainty
    assert len(caught) == 1
    assert result.std_dev > 0.0


def test_python_unavailable_outputs() -> None:
    """Test python unavailable outputs."""
    # Given a C failure
    with pytest.raises(channel.FluidChannelError, match="depth") as failed:
        channel.flow_area(RECT, Num(-0.5, sd=0.01))
    # Then the binding error class names the input
    assert failed.value.name == "depth"
    # Given an unavailable note: the error names the input and carries a printable reason
    error = _uncertain.failure(3, "depth", "unavailable: input 2", 1)
    assert isinstance(error, channel.NoValueError)
    assert error.name == "depth"
    assert "unavailable" in error.reason
    assert error.position == 1


@pytest.mark.parametrize("deviation", [-1.0, math.inf, math.nan])
def test_python_rejected_arguments(deviation: float) -> None:
    """Test python rejected arguments."""
    # Given a bad deviation
    # When Python evaluates the call
    bad = Num(0.5)
    bad.fixed = deviation
    with pytest.raises(channel.InvalidInputError, match="std_dev"):
        channel.flow_area(RECT, bad)


def test_python_rejected_batch_array() -> None:
    """Test python rejected batch array."""
    # Given an uncertain element in a batch array
    reach = channel.Reach(1.0, 0.013, 0.001, 1.0, 9.81)
    # When Python evaluates the call
    # Then a type error explains the rule
    with pytest.raises(TypeError, match="batch array"):
        channel.standard_step_profile(RECT, reach, 0.5, [Num(1.0, sd=0.1)], [0.5])


def test_python_signatures_and_examples() -> None:
    """Test python signatures and examples."""
    # Given the Python stubs and user pages
    stub = (ROOT / "python/pyrmathfluidchannel/__init__.pyi").read_text()
    pages = [(ROOT / "docs/python.md").read_text(), (ROOT / "python/README.md").read_text()]
    # When their signatures and examples are checked
    aliases = dict(re.findall(r"^(\w+) = (\w+)$", stub, re.MULTILINE))
    for scoped in IN_SCOPE:
        # Then each plain stub signature precedes its uncertain overload
        name = aliases.get(scoped, scoped)
        first = stub.index(f"def {name}(")
        assert "@overload" in stub[max(0, first - 12) : first]
        second = stub.index(f"def {name}(", first + 1)
        assert "-> float" in stub[first:second]
        assert "_U" in stub[second : second + 400]
    for page in pages:
        section = page.index("## Uncertain numbers")
        assert "uncertain" not in page[:section].lower().replace("uncertain.", "")
        assert "plain calls do not change" in page[section:].lower()
