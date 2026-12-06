"""Draw fresh oracle points for the check row SVERIF-2 and write tests/sverif/generated/fresh_points.tsv.

Each public function of the original 27 gets 6 points that are not in tests/fixtures/: inside the
main range, near a range end and on each side of a regime change (circle at y/D 0.2298, 0.938).
Inputs are values of f32 (so the same row serves f32 and f64). The oracle value is route O of
tools/oracle/formulas.py (mpmath, 100 digits); the column x is route X (numpy or scipy) or `-`.
Usage: python3 -I tools/sverif/fresh_points.py [--upstream-src PATH]. No upstream code module exists
(PROVENANCE.md), so the upstream column is `-` and the header says `upstream none`.
"""

import importlib.util
import pathlib
import random
import sys

import mpmath as mp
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


def load_oracle() -> object:
    """Load tools/oracle/gen_fixtures.py (python -I does not add the folder)."""
    path = ROOT / "tools" / "oracle" / "gen_fixtures.py"
    spec = importlib.util.spec_from_file_location("gen_fixtures", path)
    module = importlib.util.module_from_spec(spec)
    sys.modules["gen_fixtures"] = module
    spec.loader.exec_module(module)
    return module


def f32(v: float) -> float:
    """Return v rounded to f32, as an exact float64."""
    return float(np.float32(v))


def fixture_keys() -> set:
    """Return the (function, variant, args) of every fixture row, args rounded to f32."""
    keys = set()
    for name in ("values.tsv", "values_f32.tsv"):
        for line in (ROOT / "tests" / "fixtures" / name).read_text().splitlines():
            if line.startswith("#") or line.startswith("function\t"):
                continue
            f = line.split("\t")
            keys.add((f[0], f[1], tuple(f32(float(x)) for x in f[2:10] if x != "-")))
    return keys


def pick_variant(rng: random.Random, fname: str, idx: int) -> tuple:
    """Return the variant text and, for a circle, its diameter."""
    kind = ["rect", "trap", "tri", "circ", "circ", "circ"][idx]
    steps = "@" + str(rng.choice([1, 2, 7, 64])) if fname == "direct_step_length" else ""
    if fname.startswith("culvert"):
        kind = "circ" if idx % 2 else "box"
    if kind == "rect":
        return "rect/%.9g" % f32(rng.uniform(0.8, 6)) + steps, None
    if kind == "trap":
        return "trap/%.9g/%.9g" % (f32(rng.uniform(0.8, 5)), f32(rng.uniform(0.2, 3))) + steps, None
    if kind == "tri":
        return "tri/%.9g" % f32(rng.uniform(0.3, 3)) + steps, None
    if kind == "box":
        return "box/%.9g/%.9g" % (f32(rng.uniform(1, 3)), f32(rng.uniform(1, 3))), None
    d = f32(rng.uniform(0.4, 3))
    return "circ/%.9g" % d + steps, d


def draw(rng: random.Random, name: str, idx: int, diam: float | None) -> float:
    """Draw one input of the argument `name` for point `idx` (0..5)."""
    def lg(lo: float, hi: float) -> float:
        return f32(float(mp.e ** rng.uniform(float(mp.log(lo)), float(mp.log(hi)))))
    if name in ("depth", "depth_start", "depth_end"):
        if diam is not None:
            frac = rng.choice(FRACS[idx]) if idx in FRACS else rng.uniform(0.05, 0.9)
            return f32(frac * diam)
        return lg(1e-6, 0.02) if idx == 4 else lg(0.05, 4)
    if name == "g":
        return f32(rng.choice([9.80665, 9.81, 32.174]))
    if name == "k":
        return f32(rng.choice([1.0, 1.486]))
    if name == "dx":
        return lg(1, 50) * rng.choice([-1, 1])
    if name == "angle":
        return f32(3.1 if idx == 4 else rng.uniform(0.3, 2.8))
    if name == "head" and idx == 4:
        return lg(1e-6, 1e-4)
    return lg(*RANGES[name])


def main() -> None:
    """Write the file."""
    gf = load_oracle()
    if "--upstream-src" in sys.argv:
        sys.stderr.write("SKIPPED: no upstream code module exists (PROVENANCE.md)\n")
    rng = random.Random(SEED)
    fixed = fixture_keys()
    skip = (gf.F.NoValueError, gf.F.NearBoundaryError, gf.F.OutOfRangeError,
            gf.F.InvalidInputError, ValueError, ZeroDivisionError, mp.libmp.NoConvergence)
    lines = []
    for name, fn in gf.FUNCS.items():
        done, tries = 0, 0
        while done < 6 and tries < 300:
            tries += 1
            variant, diam = ("-", None)
            if fn.sectioned:
                variant, diam = pick_variant(rng, name, done)
            if name.startswith("culvert") and "circ" in variant:
                diam = float(variant.split("/")[1])
            args = [draw(rng, a, done, diam) for a in fn.args]
            if name == "direct_step_length" and args[5] == args[6]:
                continue
            if (name, variant, tuple(args)) in fixed:
                continue
            try:
                am = [mp.mpf(a) for a in args]
                o = fn.o(variant, *am)
                sc = fn.scale(variant, *am) if fn.scale else abs(o)
                x = fn.x(variant, *args) if fn.x else None
            except skip:
                continue
            if abs(o) > 3e38 or (o != 0 and abs(o) < 1e-30):
                continue
            xs = "-" if x is None else repr(float(x))
            cols = [name, variant, *[repr(a) for a in args], *["-"] * (8 - len(args))]
            lines.append("\t".join([*cols, mp.nstr(o, 17), mp.nstr(sc, 17),
                                    "64" if fn.scale else "16", xs]))
            done += 1
        if done < 3:
            sys.stderr.write("only %d points for %s\n" % (done, name))
    head = "# generator: tools/sverif/fresh_points.py %s mpmath %s upstream none" % (
        DATE, mp.__version__)
    cols = ["function", "variant", *["a%d" % i for i in range(1, 9)], "o", "scale", "k", "x"]
    OUT.write_text("\n".join([head, "\t".join(cols), *lines]) + "\n")
    sys.stderr.write("%d rows\n" % len(lines))


if __name__ == "__main__":
    main()
