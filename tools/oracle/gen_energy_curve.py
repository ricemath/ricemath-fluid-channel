"""Write the fixtures of the energy discharge curve functions.

Run from the repository root with the oracle Python (mpmath, numpy, scipy):

    nice -n 10 <python> -I tools/oracle/gen_energy_curve.py --date YYYY-MM-DD

Writes tests/data/energy_curve.tsv and tests/data/energy_curve_f32.tsv with the columns of
tests/fixtures/values.tsv. It imports tools/oracle/ (formulas.py, gen_fixtures.py) and changes
nothing there. Functions: minimum_specific_energy, energy_discharge, max_discharge_at_energy.
Route O: mpmath at 100 digits; route S: the same with the polygon geometry; route X: numpy
float64 and scipy brentq. The tolerance factor k is 64 (a solver result, design point C8).
"""

import argparse
import importlib.util
import pathlib
from collections.abc import Callable
from types import ModuleType

import mpmath as mp
import numpy as np
from scipy import optimize

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parent.parent
OUT = ROOT / "tests" / "data"
VERSION = "1.1"
K_SOLVER = 64


def load(name: str) -> ModuleType:
    """Load a sibling module of this script (python -I does not add the script folder)."""
    spec = importlib.util.spec_from_file_location(name, HERE / f"{name}.py")
    if spec is None or spec.loader is None:
        msg = f"cannot load {name}"
        raise SystemExit(msg)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


G = load("gen_fixtures")
F = G.F

SECTIONS = ["rect/3", "trap/2/1.5", "tri/0.75", "circ/1.2"]
Q_VALUES = [0.5, 5.0]
E_VALUES = [0.4, 2.5]
YE_PAIRS = [(0.6, 1.0), (0.3, 2.0)]


def geo(route: str) -> Callable[..., tuple[mp.mpf, ...]]:
    """Return the geometry function of a route."""
    return F.geo_o if route == "o" else F.geo_s


def min_energy(route: str, v: str, q: mp.mpf, g: mp.mpf) -> mp.mpf:
    """Return E at the critical depth."""
    sec = F.section(v)
    yc = F.critical(F.geo_o, sec, q, g)
    if route == "s":
        yc = F.critical_s(sec, q, g, yc)
    return F.energy(geo(route), sec, yc, q, g)


def energy_q(route: str, v: str, y: mp.mpf, e: mp.mpf, g: mp.mpf) -> mp.mpf:
    """Return A sqrt(2 g (E - y))."""
    sec = F.section(v)
    area = geo(route)(sec, y)[0]
    if e < y:
        name = "energy"
        raise F.InvalidInputError(name)
    return area * mp.sqrt(2 * g * (e - y))


def curve_f(route: str, sec: F.Sec, y: mp.mpf) -> mp.mpf:
    """Return y + A / (2 T)."""
    a, _, t, _ = geo(route)(sec, y)
    return y + a / (2 * t)


def max_root(route: str, sec: F.Sec, e: mp.mpf) -> mp.mpf:
    """Return the depth where y + A / (2 T) = E."""

    def f(y: mp.mpf) -> mp.mpf:
        return curve_f("o", sec, y) / e - 1

    if sec[0] == "circ":
        d = sec[1][0]
        y = F.root(f, d * mp.mpf(10) ** -30, d * (1 - mp.mpf(10) ** -60))
    else:
        y = F.root(f, 2 * e / 3, e)
    if route == "o":
        return y
    return F.polish(lambda z: curve_f("s", sec, z) / e - 1, y)


def max_q(route: str, v: str, e: mp.mpf, g: mp.mpf) -> mp.mpf:
    """Return A sqrt(g A / T) at the depth of critical flow."""
    sec = F.section(v)
    y = max_root(route, sec, e)
    a, _, t, _ = geo(route)(sec, y)
    return a * mp.sqrt(g * a / t)


def max_scale(v: str, e: mp.mpf, g: mp.mpf) -> mp.mpf:
    """Return |Q| + |E dQ/dE|: the condition of the result in E."""
    q = max_q("o", v, e, g)
    return abs(q) + abs(e * mp.diff(lambda z: max_q("o", v, z, g), e))


def x_min(v: str, q: float, g: float) -> float | None:
    """Route X of the minimum energy."""
    kind, d, _ = F.split(v)
    lo, hi = (d[0] * 1e-14, d[0] * (1 - 1e-15)) if kind == "circ" else (1e-30, 1e6)

    def f(y: float) -> float:
        a = F.geometry_x("flow_area", v, y)
        t = F.geometry_x("top_width", v, y)
        return float(2 * np.log(q) + np.log(t) - np.log(g) - 3 * np.log(a))

    try:
        yc = float(
            optimize.brentq(f, lo, hi, xtol=1e-300, rtol=4 * np.finfo(float).eps, maxiter=500)
        )
    except ValueError:
        return None
    return G.x_energy(v, yc, q, g)


def x_energy_q(v: str, y: float, e: float, g: float) -> float:
    """Route X of the discharge at a depth and an energy."""
    return F.geometry_x("flow_area", v, y) * float(np.sqrt(2 * g * (e - y)))


def x_max(v: str, e: float, g: float) -> float | None:
    """Route X of the largest discharge: brentq on y + A / (2 T) = E."""
    kind, d, _ = F.split(v)

    def f(y: float) -> float:
        return y + F.geometry_x("flow_area", v, y) / (2 * F.geometry_x("top_width", v, y)) - e

    lo, hi = (d[0] * 1e-14, d[0] * (1 - 1e-15)) if kind == "circ" else (1e-300, e)
    try:
        y = float(
            optimize.brentq(f, lo, hi, xtol=1e-300, rtol=4 * np.finfo(float).eps, maxiter=500)
        )
    except ValueError:
        return None
    a, t = F.geometry_x("flow_area", v, y), F.geometry_x("top_width", v, y)
    return float(a * np.sqrt(g * a / t))


def mp_pair(fn: Callable[..., mp.mpf]) -> tuple[Callable[..., mp.mpf], Callable[..., mp.mpf]]:
    """Return (o, s) of a routed function fn(route, variant, *args)."""
    return (lambda v, *a: fn("o", v, *a), lambda v, *a: fn("s", v, *a))


def register() -> None:
    """Add the three functions to the table of gen_fixtures."""

    def no_mirror(*_: object) -> None:
        return None

    G.FUNCS["minimum_specific_energy"] = G.Fn(
        ["discharge", "g"], ["gt0", "gt0"], *mp_pair(min_energy), x_min, no_mirror
    )
    G.FUNCS["energy_discharge"] = G.Fn(
        ["depth", "energy", "g"],
        ["gt0", "finite", "gt0"],
        *mp_pair(energy_q),
        x_energy_q,
        no_mirror,
    )
    G.FUNCS["max_discharge_at_energy"] = G.Fn(
        ["energy", "g"], ["gt0", "gt0"], *mp_pair(max_q), x_max, no_mirror, scale=max_scale
    )
    G.DEFAULTS["energy"] = 1.0


class Curve(G.Gen):
    """The rows of one energy curve fixture file."""

    def run(self) -> None:
        """Make every row, then the tolerance factors."""
        g = G.G0
        for v in SECTIONS:
            for q in Q_VALUES:
                self.row("minimum_specific_energy", v, [q, g])
            for y, e in YE_PAIRS:
                self.row("energy_discharge", v, [y, e, g])
            for e in E_VALUES:
                self.row("max_discharge_at_energy", v, [e, g])
        self.row("energy_discharge", "rect/3", [1.0, 0.5, g])
        for name in ["minimum_specific_energy", "energy_discharge", "max_discharge_at_energy"]:
            self.bad_rows(name)
        for row in self.rows:
            if row["o"] is not None:
                row["k"] = K_SOLVER


def write(gen: Curve, path: pathlib.Path, date: str) -> int:
    """Write one fixture file; return its number of data rows."""
    lines = [
        f"# generator: tools/oracle/gen_energy_curve.py {VERSION}; {G.versions()}; date {date}",
        f"# type: {gen.typ.name}; eps = {gen.typ.eps!r}; mpmath at {mp.mp.dps} digits",
        "# Route O: |y - o| <= k * eps * scale; route X: |y - x| <= k * eps * scale + |x - o|.",
        (
            f"# bound: k = {K_SOLVER} (a solver result, design point C8); route S agrees with route O"
            f" to {mp.nstr(gen.s_diff, 3)} relative (limit {mp.nstr(G.S_TOL, 3)})."
        ),
        "# Column error: InvalidInput:<argument> or NoValue; o, scale and k are - there.",
        "\t".join(G.COLUMNS),
    ]
    for row in gen.rows:
        o = row["o"]
        fields = [
            row["function"],
            row["variant"],
            *[G.text(z) for z in row["a"]],
            row["error"],
            "-" if o is None else G.text(float(o)),
            "-" if o is None else mp.nstr(o, 40, strip_zeros=False),
            "-" if o is None else G.text(float(row["scale"])),
            "-" if row["k"] is None else str(row["k"]),
            G.text(row["x"]),
            row["mono"],
        ]
        lines.append("\t".join(str(f) for f in fields))
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")
    return len(gen.rows)


def main() -> None:
    """Write both fixture files."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    OUT.mkdir(parents=True, exist_ok=True)
    register()
    for dt, name in [(np.float64, "energy_curve.tsv"), (np.float32, "energy_curve_f32.tsv")]:
        typ = G.Typ(dt)
        F.CFG["round"] = typ.r
        gen = Curve(typ)
        gen.run()
        print(f"{name}: {write(gen, OUT / name, args.date)} rows; {gen.counts}")


if __name__ == "__main__":
    main()
