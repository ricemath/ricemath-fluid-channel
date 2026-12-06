"""Draw fresh oracle points for the check row SVERIF-2 and write the fresh-point TSV.

Each of the 40 public functions gets 6 points that are not in tests/fixtures/: inside the
main range, near a range end and on each side of a regime change (circle at y/D 0.2298, 0.938).
Inputs are values of f32 (so the same row serves f32 and f64). The oracle value is route O of
tools/oracle/formulas.py (mpmath, 100 digits); the column x is route X (numpy or scipy) or `-`.
Usage: python3 -I tools/sverif/fresh_points.py [--upstream-src PATH]. No upstream code module exists
(PROVENANCE.md), so the upstream column is `-` and the header says `upstream none`.
"""

import importlib.util
import pathlib
import sys
from types import ModuleType

import mpmath as mp  # pyright: ignore[reportMissingImports]
import numpy as np

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parent.parent
OUT = ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv"
DATE = "2026-12-06"
SEED = 20261206
FRACS = {4: [1e-6, 0.999, 0.9995], 5: [0.2288, 0.2308, 0.9375, 0.9385]}
RANGES = {"discharge": (0.05, 30), "n": (0.009, 0.08), "slope": (1e-4, 1e-2), "c": (30, 90),
          "width": (0.5, 6), "head": (0.02, 1.5), "cd": (0.5, 0.7), "length": (5, 200),
          "entrance_loss": (0.05, 1), "outlet_depth": (0.1, 3)}


class Draw:
    """Deterministic sampling for numerical experiments, without cryptographic use."""

    def __init__(self) -> None:
        """Start from the recorded seed."""
        self.state = SEED

    def uniform(self, lo: float, hi: float) -> float:
        """Sample an interval with a fixed linear congruential sequence."""
        self.state = (1664525 * self.state + 1013904223) % (2**32)
        return lo + (hi - lo) * self.state / (2**32)

    def choice(self, values: list) -> object:
        """Select one element."""
        return values[int(self.uniform(0, len(values)))]


def load_oracle(name: str = "gen_fixtures") -> ModuleType:
    """Load tools/oracle/gen_fixtures.py (python -I does not add the folder)."""
    path = ROOT / "tools" / "oracle" / f"{name}.py"
    spec = importlib.util.spec_from_file_location(name, path)
    assert spec is not None
    assert spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


def f32(v: float) -> float:
    """Return v rounded to f32, as an exact float64."""
    with np.errstate(over="ignore"):
        return float(np.float32(v))


def fixture_keys() -> set:
    """Return the (function, variant, args) of every fixture row, args rounded to f32."""
    keys = set()
    paths = [* (ROOT / "tests" / "fixtures").glob("*.tsv"),
             * (ROOT / "tests" / "data").glob("*.tsv")]
    for path in paths:
        for line in path.read_text().splitlines():
            if line.startswith(("#", "function\t")):
                continue
            f = line.split("\t")
            keys.add((f[0], f[1], tuple(f32(float(x)) for x in f[2:10] if x != "-")))
    return keys


def pick_variant(rng: Draw, fname: str, idx: int) -> tuple:
    """Return the variant text and, for a circle, its diameter."""
    kind = ["rect", "trap", "tri", "circ", "circ", "circ"][idx]
    steps = f"@{rng.choice([1, 2, 7, 64])}" if fname == "direct_step_length" else ""
    if fname.startswith("culvert"):
        kind = "circ" if idx % 2 else "box"
    if kind == "rect":
        return f"rect/{f32(rng.uniform(0.8, 6)):.9g}{steps}", None
    if kind == "trap":
        return f"trap/{f32(rng.uniform(0.8, 5)):.9g}/{f32(rng.uniform(0.2, 3)):.9g}{steps}", None
    if kind == "tri":
        return f"tri/{f32(rng.uniform(0.3, 3)):.9g}{steps}", None
    if kind == "box":
        return f"box/{f32(rng.uniform(1, 3)):.9g}/{f32(rng.uniform(1, 3)):.9g}", None
    d = f32(rng.uniform(0.4, 3))
    return f"circ/{d:.9g}{steps}", d


def draw(rng: Draw, name: str, idx: int, diam: float | None) -> float:
    """Draw one input of the argument `name` for point `idx` (0..5)."""
    def lg(lo: float, hi: float) -> float:
        return f32(float(mp.e ** rng.uniform(float(mp.log(lo)), float(mp.log(hi)))))
    if name in ("depth", "depth_start", "depth_end"):
        if diam is not None:
            frac = rng.choice(FRACS[idx]) if idx in FRACS else rng.uniform(0.05, 0.9)
            return f32(frac * diam)
        return lg(1e-6, 0.02) if idx == 4 else lg(0.05, 4)
    if name in ("g", "k", "angle"):
        choices = {"g": [9.80665, 9.81, 32.174], "k": [1.0, 1.486],
                   "angle": [0.3, 1.2, 2.8, 3.1]}
        value = rng.choice(choices[name])
    elif name == "dx":
        value = lg(1, 50) * rng.choice([-1, 1])
    elif name == "head" and idx == 4:
        value = lg(1e-6, 1e-4)
    else:
        value = lg(*RANGES[name])
    return f32(value)


def make_row(gf: ModuleType, rng: Draw, name: str, done: int, fixed: set) -> str | None:
    """Return one tsv row for function `name`, or None when the draw is not usable."""
    fn = gf.FUNCS[name]
    skip = (gf.F.NoValueError, gf.F.NearBoundaryError, gf.F.OutOfRangeError,
            gf.F.InvalidInputError, ValueError, ZeroDivisionError, mp.libmp.NoConvergence)
    variant, diam = ("-", None)
    if fn.sectioned:
        variant, diam = pick_variant(rng, name, done)
    if name.startswith("culvert") and "circ" in variant:
        diam = float(variant.split("/")[1])
    args = [draw(rng, a, done, diam) for a in fn.args]
    if ((name == "direct_step_length" and args[5] == args[6])
            or (name, variant, tuple(args)) in fixed):
        return None
    try:
        am = [mp.mpf(a) for a in args]
        o = fn.o(variant, *am)
        sc = fn.scale(variant, *am) if fn.scale else abs(o)
        x = fn.x(variant, *args) if fn.x else None
    except skip:
        return None
    if abs(o) > 3e38 or (o != 0 and abs(o) < 1e-30):
        return None
    xs = "-" if x is None else repr(float(x))
    cols = [name, variant, *[repr(a) for a in args], *["-"] * (8 - len(args))]
    return "\t".join([*cols, mp.nstr(o, 17), mp.nstr(sc, 17), "64" if fn.scale else "16", xs])


def extra_rows() -> list[str]:
    """Perturb existing input seeds and recompute later functions with repository oracles."""
    modules = {n: load_oracle(f"gen_{n}") for n in
               ("energy_curve", "uniform_inverse", "culvert_inverse", "weir_heads",
                "step_profile", "profile_class")}
    rows, counts = [], {}
    for group, module in modules.items():
        path = ROOT / "tests" / "data" / f"{group}.tsv"
        for line in path.read_text().splitlines():
            if line.startswith(("#", "function")):
                continue
            r = line.split("\t")
            name, v = r[:2]
            if r[10] != "-" or counts.get(name, 0) >= 6:
                continue
            if any(abs(float(x)) > 1e20 for x in r[2:10] if x != "-"):
                continue
            a = [f32(float(x)) for x in r[2:10] if x != "-"]
            a[0] = f32(a[0] * 1.03125 + 0.000123)
            try:
                o, scale, x = extra_reference(module, group, name, v, a)
            except (ArithmeticError, ValueError, TypeError):
                continue
            counts[name] = counts.get(name, 0) + 1
            cols = [name, v, *map(repr, a), *["-"] * (8 - len(a))]
            rows.append("\t".join([*cols, mp.nstr(o, 17), mp.nstr(scale, 17), "64",
                                    "-" if x is None else repr(float(x))]))
    return rows


def extra_reference(m: ModuleType, group: str, name: str, v: str, a: list) -> tuple:
    """Evaluate O, conditioned scale and X without calling Rust."""
    am = list(map(mp.mpf, a))
    if group == "energy_curve":
        m.register()
        fn = m.G.FUNCS[name]
        o = fn.o(v, *am)
        return o, fn.scale(v, *am) if fn.scale else abs(o), fn.x(v, *a)
    if group == "uniform_inverse":
        o = m.evaluate(name, "o", np.float64, v, *am)
        return o, abs(o), m.evaluate(name, "x", np.float64, v, *a)
    if group == "culvert_inverse":
        o, x, _ = m.reference(m.NAMES.index(name), np.float64, v, a)
        return o, abs(o), x
    if group == "weir_heads":
        return m.reference(m.NAMES.index(name), a)
    if group == "step_profile":
        o, scale = m.chain_o(v, am[:6], am[6], int(a[7]))
        return o, scale, m.x_chain(v, a[:6], a[6], int(a[7]))
    o = m.classify(am, *m.roots(v, am, oracle=True))
    return o, abs(o), m.classify(a, *m.roots(v, a, oracle=False))


def main() -> None:
    """Write the file."""
    gf = load_oracle()
    if "--upstream-src" in sys.argv:
        sys.stderr.write("SKIPPED: no upstream code module exists (PROVENANCE.md)\n")
    rng = Draw()
    fixed = fixture_keys()
    lines: list[str] = []
    for name in gf.FUNCS:
        done, tries = 0, 0
        while done < 6 and tries < 300:
            tries += 1
            row = make_row(gf, rng, name, done, fixed)
            if row is not None:
                lines.append(row)
                done += 1
        assert done >= 3, f"only {done} points for {name}"
    lines.extend(extra_rows())
    counts = {}
    for line in lines:
        name = line.split("\t")[0]
        counts[name] = counts.get(name, 0) + 1
    assert len(counts) == 40
    assert all(3 <= n <= 6 for n in counts.values())
    lines = [line + "\t-" for line in lines]
    head = f"# generator: tools/sverif/fresh_points.py {DATE} mpmath {mp.__version__} upstream none"
    cols = ["function", "variant", *[f"a{i}" for i in range(1, 9)],
            "o", "scale", "k", "x", "upstream"]
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text("\n".join([head, "\t".join(cols), *lines]) + "\n")
    sys.stderr.write(f"{len(lines)} rows\n")


if __name__ == "__main__":
    main()
