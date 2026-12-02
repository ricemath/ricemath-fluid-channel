"""Generate uniform inverse fixtures using the existing independent oracle infrastructure.

Run with the oracle Python and -I, passing --date YYYY-MM-DD. No crate code is called.
"""

import argparse
import importlib.util
import pathlib
import sys
from functools import partial

import mpmath as mp
import numpy as np

HERE = pathlib.Path(__file__).resolve().parent
SPEC = importlib.util.spec_from_file_location("uniform_oracle", HERE / "gen_fixtures.py")
if SPEC is None or SPEC.loader is None:
    msg = "cannot load oracle infrastructure"
    raise SystemExit(msg)
G = importlib.util.module_from_spec(SPEC)
sys.modules[SPEC.name] = G
SPEC.loader.exec_module(G)
F, M = G.F, G.M
NAMES = ["manning_roughness", "chezy_coefficient", "mean_boundary_shear_stress"]


def oracle(name: str, route: str, variant: str, *args: mp.mpf) -> mp.mpf:
    """Closed forms at 100 digits with textbook (O) or polygon/strip (S) geometry."""
    area, perimeter, _, _ = (F.geo_o if route == "o" else F.geo_s)(
        F.section(variant), args[0])
    r = area / perimeter
    if name == NAMES[0]:
        _, q, slope, k = args
        return k * area * r ** (mp.mpf(2) / 3) * mp.sqrt(slope) / q
    if name == NAMES[1]:
        _, q, slope = args
        return q / (area * mp.sqrt(r * slope))
    _, slope, density, g = args
    return density * g * r * slope


def mirror(name: str, dt: type, variant: str, *args: np.floating) -> np.floating:
    """Mirror the specified evaluation order, with every operation in the target type."""
    kind, dims, _ = F.split(variant)
    area, perimeter, _, _ = M.geo(dt, kind, [dt(v) for v in dims], args[0])
    if name == NAMES[0]:
        _, q, slope, k = args
        c = np.cbrt(area / perimeter)
        return k * area * (c * c) * np.sqrt(slope) / q
    if name == NAMES[1]:
        _, q, slope = args
        return q / (area * np.sqrt(area / perimeter * slope))
    _, slope, density, g = args
    return density * g * (area / perimeter) * slope


def route_x(name: str, variant: str, *args: float) -> float:
    """Numpy float64 textbook forms using geometry independent of the method mirror."""
    # Canonicalize dimensions to the fixture type before evaluating in float64.
    kind, dims = F.section(variant)
    rounded = "/".join([kind, *[repr(float(v)) for v in dims]])
    area = F.geometry_x("flow_area", rounded, args[0])
    r = F.geometry_x("hydraulic_radius", rounded, args[0])
    if name == NAMES[0]:
        return float(args[3] * area * np.power(r, 2.0 / 3.0) * np.sqrt(args[2]) / args[1])
    if name == NAMES[1]:
        return float(args[1] / (area * np.sqrt(r * args[2])))
    return float(args[2] * args[3] * r * args[1])


class Generator(G.Gen):
    """Apply geometry validation before later arguments, including simultaneous failures."""

    def outcome(self, fname: str, variant: str, ar: list[float]) -> str | mp.mpf | None:
        """Check section and depth before the common argument checks and oracle."""
        try:
            sec = F.section(variant)
            if not np.isfinite(ar[0]) or ar[0] <= 0:
                return "InvalidInput:depth"
            F.check_depth(sec, mp.mpf(ar[0]))
        except F.InvalidInputError as exc:
            return f"InvalidInput:{exc.name}"
        return super().outcome(fname, variant, ar)


def main() -> None:
    """Register the new relations in memory and write only the two new data files."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    G.DEFAULTS["density"] = 1000.0
    arguments = [["depth", "discharge", "slope", "k"], ["depth", "discharge", "slope"],
                 ["depth", "slope", "density", "g"]]
    for name, args in zip(NAMES, arguments, strict=True):
        rules = ["ge0" if a == "slope" and name == NAMES[2] else "gt0" for a in args]
        G.FUNCS[name] = G.Fn(args, rules, partial(oracle, name, "o"),
                             partial(oracle, name, "s"), partial(route_x, name),
                             partial(mirror, name))
    for dt, suffix in [(np.float64, ""), (np.float32, "_f32")]:
        typ = G.Typ(dt)
        F.CFG["round"] = typ.r
        gen = Generator(typ)
        for name in NAMES:
            for variant in G.SEC_MAIN:
                for depth in [0.1, 0.9]:
                    args = gen.defaults(name)
                    args[0] = depth
                    gen.row(name, variant, args)
            gen.bad_rows(name)
            args = gen.defaults(name)
            args[0:2] = [1.3, -1.0]
            gen.row(name, "circ/1.2", args, raw=True)
            # Valid inputs whose specified arithmetic produces an infinite result.
            args = gen.defaults(name)
            args[1 if name == NAMES[1] else 3] = typ.max
            if name == NAMES[0]:
                args[0], args[2] = 2.0, 1.0
            if name == NAMES[2]:
                args[1] = 1.0
            gen.row(name, "rect/3", args)
        gen.row(NAMES[2], "rect/3", [0.5, 0.0, 1000.0, 9.80665])
        gen.set_k()
        path = G.ROOT / "tests" / "data" / f"uniform_inverse{suffix}.tsv"
        path.parent.mkdir(parents=True, exist_ok=True)
        count = G.write(gen, path, date)
        header = path.read_text(encoding="utf-8").replace(
            "tools/oracle/gen_fixtures.py 1.0", "tools/oracle/gen_uniform_inverse.py 1.0")
        path.write_text(header, encoding="utf-8")
        print(f"{path.name}: {count} rows")


if __name__ == "__main__":
    main()
