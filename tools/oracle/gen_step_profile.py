"""Write the fixtures of the standard step profile.

Run from the repository root with the oracle Python (mpmath, numpy, scipy):

    nice -n 10 <python> -I tools/oracle/gen_step_profile.py --date YYYY-MM-DD

Writes tests/data/step_profile.tsv and tests/data/step_profile_f32.tsv. It imports
tools/oracle/formulas.py and gen_fixtures.py read only. Columns a1..a8 are discharge, n, slope,
k, g, depth, h, m: the stations are h, 2h, .., m h (h exact in both types). Route O: m chained
formulas.standard_step at 100 digits; route X: the same chain with scipy brentq in float64;
scale: the scale of each step carried through the later steps by dy_j / dy_(j-1), summed.
"""

import argparse
import importlib.util
import pathlib
from types import ModuleType

import mpmath as mp
import numpy as np
from scipy import optimize

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parent.parent
OUT = ROOT / "tests" / "data"
VERSION = "1.0"
K_SOLVER = 64
EDGE = 1e-9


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

Q, N, K, G0 = 1.0, 0.013, 1.0, G.G0
# (variant, slope, start depth, h): subcritical upstream, supercritical downstream.
CASES = [
    ("rect/3", 1e-4, 0.85, 50.0), ("trap/2/1.5", 1e-3, 0.6, 50.0), ("circ/1.2", 1e-3, 0.7, 50.0),
    ("rect/3", 0.02, 0.1, -10.0), ("trap/2/1.5", 0.02, 0.1, -10.0),
    ("circ/1.2", 0.02, 0.1, -10.0),
]


def step_o(v: str, a: list[mp.mpf], y: mp.mpf, dx: mp.mpf) -> mp.mpf:
    """One step of route O."""
    return F.standard_step("o", v, a[0], a[1], a[2], a[3], a[4], y, dx)


def chain_o(v: str, a: list[mp.mpf], h: mp.mpf, m: int) -> tuple[mp.mpf, mp.mpf]:
    """Return the depth at m h and its scale."""
    ys = [a[5]]
    for _ in range(m):
        ys.append(step_o(v, a, ys[-1], h))
    scale = mp.mpf(0)
    for i in range(1, m + 1):
        s = F.standard_step_scale(v, *a[:5], ys[i - 1], h)
        for j in range(i + 1, m + 1):
            s *= abs(mp.diff(lambda y, j=j: step_o(v, a, y, h), ys[j - 1]))
        scale += s
    return ys[m], max(scale, abs(ys[m]))


def x_step(v: str, a: list[float], y: float, dx: float) -> float | None:
    """Route X of one step: brentq on the energy balance."""
    q, n, s0, k, g = a[:5]
    kind, d, _ = F.split(v)
    gx = F.geometry_x

    def fr(z: float) -> float:
        return float(np.log(q * q * gx("top_width", v, z) / (g * gx("flow_area", v, z) ** 3)))

    def f(z: float) -> float:
        ar, p = gx("flow_area", v, z), gx("wetted_perimeter", v, z)
        sf = (n * q / (k * ar * (ar / p) ** (2 / 3))) ** 2
        return z + q * q / (2 * g * ar * ar) - dx * sf / 2

    top = d[0] * (1 - 1e-15) if kind == "circ" else 1e3
    low = d[0] * 1e-12 if kind == "circ" else 1e-9
    eps = 4 * np.finfo(float).eps
    try:
        yc = float(optimize.brentq(fr, low, top, xtol=1e-300, rtol=eps, maxiter=500))
        ar, p = gx("flow_area", v, y), gx("wetted_perimeter", v, y)
        sf1 = (n * q / (k * ar * (ar / p) ** (2 / 3))) ** 2
        rhs = y + q * q / (2 * g * ar * ar) + dx * sf1 / 2 - s0 * dx
        lo, hi = (yc, top) if dx > 0 else (low, yc)
        return float(optimize.brentq(lambda z: f(z) - rhs, lo, hi, xtol=1e-300, rtol=eps,
                                     maxiter=500))
    except ValueError:
        return None


def chain_x(v: str, a: list[float], h: float, m: int) -> float | None:
    """Route X of the chain."""
    y: float | None = a[5]
    for _ in range(m):
        if y is None:
            return None
        y = x_step(v, a, y, h)
    return y


class Profile(G.Gen):
    """The rows of one fixture file."""

    def profile_row(self, v: str, s0: float, y0: float, h: float, m: int) -> None:
        """Add one value row of the chain, or an error row."""
        r = self.typ.r
        a = [r(Q), r(N), r(s0), r(K), r(G0), r(y0)]
        hh = r(h)
        am = [mp.mpf(z) for z in a]
        try:
            o, sc = chain_o(v, am, mp.mpf(hh), m)
        except F.OutOfRangeError as e:
            self.add("standard_step_profile", v, [*a, hh, float(m)], error=f"OutOfRange:{e.name}")
            return
        x = chain_x(v, a, hh, m)
        if x is not None and abs(x - float(o)) > 1e-6 * float(sc):
            x = None
        self.add("standard_step_profile", v, [*a, hh, float(m)], o=o, scale=sc, k=K_SOLVER, x=x)

    def error_row(self, v: str, args: list[float], error: str) -> None:
        """Add an error row that the Rust function must give."""
        self.add("standard_step_profile", v, [self.typ.r(z) for z in args], error=error)

    def run(self) -> None:
        """Make every row."""
        for v, s0, y0, h in CASES:
            for m in range(1, 5):
                self.profile_row(v, s0, y0, h, m)
        base = [Q, N, 1e-4, K, G0, 0.85, 50.0, 3.0]
        self.error_row("rect/3", [*base[:6], 50.0, 0.0], "InvalidInput:stations")
        self.error_row("rect/3", [*base[:6], -50.0, 3.0], "OutOfRange:dx")
        self.error_row("rect/3", [0.0, *base[1:]], "InvalidInput:discharge")
        self.error_row("rect/3", [*base[:5], float("nan"), 50.0, 3.0], "InvalidInput:depth")


def write(gen: Profile, path: pathlib.Path, date: str) -> int:
    """Write one fixture file; return its number of data rows."""
    lines = [
        f"# generator: tools/oracle/gen_step_profile.py {VERSION}; {G.versions()}; date {date}",
        f"# type: {gen.typ.name}; eps = {gen.typ.eps!r}; mpmath at {mp.mp.dps} digits",
        "# Route O: |y - o| <= k * eps * scale; route X: |y - x| <= k * eps * scale + |x - o|.",
        f"# bound: k = {K_SOLVER}; stations h, 2h, .., m h with h = a7 and m = a8.",
        "# Column error: InvalidInput:<argument> or OutOfRange:<argument>; o, scale and k are - there.",
        "\t".join(G.COLUMNS),
    ]
    for row in gen.rows:
        o = row["o"]
        fields = [row["function"], row["variant"], *[G.text(z) for z in row["a"]], row["error"],
                  "-" if o is None else G.text(float(o)),
                  "-" if o is None else mp.nstr(o, 40, strip_zeros=False),
                  "-" if o is None else G.text(float(row["scale"])),
                  "-" if row["k"] is None else str(row["k"]), G.text(row["x"]), row["mono"]]
        lines.append("\t".join(str(f) for f in fields))
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")
    return len(gen.rows)


def main() -> None:
    """Write both fixture files."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    OUT.mkdir(parents=True, exist_ok=True)
    for dt, name in [(np.float64, "step_profile.tsv"), (np.float32, "step_profile_f32.tsv")]:
        typ = G.Typ(dt)
        F.CFG["round"] = typ.r
        gen = Profile(typ)
        gen.run()
        print(f"{name}: {write(gen, OUT / name, args.date)} rows")


if __name__ == "__main__":
    main()
