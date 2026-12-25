"""Generate independent O/X points; f32-exact inputs, seed 20261206, 100-digit oracle."""

import importlib.util
import pathlib
import platform
import sys
from collections import Counter
from types import ModuleType

import mpmath as mp  # pyright: ignore[reportMissingImports]
import numpy as np
import scipy

ROOT = pathlib.Path(__file__).resolve().parents[2]
OUT = ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv"
FRACS = {4: [1e-6, 0.999, 0.9995], 5: [0.2288, 0.2308, 0.9375, 0.9385]}
RANGES = {
    "discharge": (0.05, 30),
    "n": (0.009, 0.08),
    "slope": (1e-4, 1e-2),
    "c": (30, 90),
    "width": (0.5, 6),
    "head": (0.02, 1.5),
    "cd": (0.5, 0.7),
    "length": (5, 200),
    "entrance_loss": (0.05, 1),
    "outlet_depth": (0.1, 3),
}


class Draw:
    """Deterministic sampling for numerical experiments, without cryptographic use."""

    state = 20261206

    def uniform(self, lo: float, hi: float) -> float:
        """Sample an interval with a fixed linear congruential sequence."""
        self.state = (1664525 * self.state + 1013904223) % (2**32)
        return lo + (hi - lo) * self.state / (2**32)

    def choice(self, values: list[float]) -> float:
        """Select one element."""
        return values[int(self.uniform(0, len(values)))]


def load_oracle(name: str = "gen_fixtures") -> ModuleType:
    """Load tools/oracle/gen_fixtures.py (python -I does not add the folder)."""
    spec = importlib.util.spec_from_file_location(name, ROOT / "tools/oracle" / f"{name}.py")
    assert spec is not None
    assert spec.loader is not None
    sys.modules[name] = module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def f32(v: float) -> float:
    """Return v rounded to f32, as an exact float64."""
    with np.errstate(over="ignore"):
        return float(np.float32(v))


def fixture_keys() -> set:
    """Return the (function, variant, args) of every fixture row, args rounded to f32."""
    paths = [
        *(ROOT / "tests" / "fixtures").glob("*.tsv"),
        *(
            p
            for p in (ROOT / "tests" / "data").glob("*.tsv")
            # tests/uncertain.rs replays uncertain_reference.tsv; it holds no plain results.
            if p.name != "uncertain_reference.tsv"
        ),
    ]
    fields = (
        line.split("\t")
        for path in paths
        for line in path.read_text().splitlines()
        if not line.startswith(("#", "function\t"))
    )
    return {(f[0], f[1], tuple(f32(float(x)) for x in f[2:10] if x != "-")) for f in fields}


def pick_variant(rng: Draw, fname: str, idx: int) -> tuple:
    """Return the variant text and, for a circle, its diameter."""
    kind = ["rect", "trap", "tri", "circ", "circ", "circ"][idx]
    steps = f"@{rng.choice([1, 2, 7, 64])}" if fname == "direct_step_length" else ""
    if fname.startswith("culvert"):
        kind = "circ" if idx % 2 else "box"
    ranges = {
        "rect": [(0.8, 6)],
        "trap": [(0.8, 5), (0.2, 3)],
        "tri": [(0.3, 3)],
        "box": [(1, 3), (1, 3)],
        "circ": [(0.4, 3)],
    }
    dims = [f32(rng.uniform(*bounds)) for bounds in ranges[kind]]
    return "/".join([kind, *[f"{d:.9g}" for d in dims]]) + steps, (
        dims[0] if kind == "circ" else None
    )


def draw(rng: Draw, name: str, idx: int, diam: float | None) -> float:
    """Draw one input of the argument `name` for point `idx` (0..5)."""

    def lg(lo: float, hi: float) -> float:
        return f32(float(mp.e ** rng.uniform(float(mp.log(lo)), float(mp.log(hi)))))

    if name in ("depth", "depth_start", "depth_end"):
        if diam is not None:
            frac = rng.choice(FRACS[idx]) if idx in FRACS else rng.uniform(0.05, 0.9)
            return f32(frac * diam)
        return lg(1e-6, 0.02) if idx == 4 else lg(0.05, 4)
    choices = {"g": [9.80665, 9.81, 32.174], "k": [1.0, 1.486], "angle": [0.3, 1.2, 2.8, 3.1]}
    if name in choices:
        return f32(rng.choice(choices[name]))
    if name == "dx":
        return f32(lg(1, 50) * rng.choice([-1, 1]))
    return lg(1e-6, 1e-4) if name == "head" and idx == 4 else lg(*RANGES[name])


def make_row(gf: ModuleType, rng: Draw, name: str, done: int, fixed: set) -> str | None:
    """Return one tsv row for function `name`, or None when the draw is not usable."""
    fn = gf.FUNCS[name]
    skip = (
        gf.F.NoValueError,
        gf.F.NearBoundaryError,
        gf.F.OutOfRangeError,
        gf.F.InvalidInputError,
        ValueError,
        ZeroDivisionError,
        mp.libmp.NoConvergence,
    )
    variant, diam = pick_variant(rng, name, done) if fn.sectioned else ("-", None)
    if name.startswith("culvert") and "circ" in variant:
        diam = float(variant.split("/")[1])
    args = [draw(rng, a, done, diam) for a in fn.args]
    if (name == "direct_step_length" and args[5] == args[6]) or (
        name,
        variant,
        tuple(args),
    ) in fixed:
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
    groups = (
        "energy_curve",
        "uniform_inverse",
        "culvert_inverse",
        "weir_heads",
        "step_profile",
        "profile_class",
    )
    rows, counts = [], {}
    for group in groups:
        module = load_oracle(f"gen_{group}")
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
            rows.append(
                "\t".join(
                    [
                        *cols,
                        mp.nstr(o, 17),
                        mp.nstr(scale, 17),
                        "64",
                        "-" if x is None else repr(float(x)),
                    ]
                )
            )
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
    gf, rng, fixed = load_oracle(), Draw(), fixture_keys()
    if "--upstream-src" in sys.argv:
        sys.stderr.write("SKIPPED: no upstream code module exists (PROVENANCE.md)\n")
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
    counts = Counter(line.split("\t")[0] for line in lines)
    assert len(counts) == 40
    assert all(3 <= n <= 6 for n in counts.values())
    head = (
        "# generator: tools/sverif/fresh_points.py 2026-12-06 "
        f"python {platform.python_version()} mpmath {mp.__version__} "
        f"numpy {np.__version__} scipy {scipy.__version__} precision {mp.mp.dps} upstream none"
    )
    cols = [
        "function",
        "variant",
        *[f"a{i}" for i in range(1, 9)],
        "o",
        "scale",
        "k",
        "x",
        "upstream",
    ]
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text("\n".join([head, "\t".join(cols), *[line + "\t-" for line in lines]]) + "\n")
    sys.stderr.write(f"{len(lines)} rows\n")


if __name__ == "__main__":
    main()
