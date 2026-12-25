"""Generate uniform inverse fixtures using the existing independent oracle infrastructure.

Run with the oracle Python and -I, passing --date YYYY-MM-DD. No crate code is called.
"""

import argparse
import importlib.util
import pathlib
import sys
from functools import partial

import numpy as np

HERE = pathlib.Path(__file__).resolve().parent
SPEC = importlib.util.spec_from_file_location("uniform_oracle", HERE / "gen_fixtures.py")
if SPEC is None or SPEC.loader is None:
    msg = "cannot load oracle infrastructure"
    raise SystemExit(msg)
G = importlib.util.module_from_spec(SPEC)
sys.modules[SPEC.name] = G
SPEC.loader.exec_module(G)
F, M, mp = G.F, G.M, G.mp
NAMES = ["manning_roughness", "chezy_coefficient", "mean_boundary_shear_stress"]


def evaluate(name: str, route: str, dt: type, variant: str, *args: np.floating) -> object:
    """Evaluate independent O/S/X geometry or the specified target-type method mirror."""
    if route == "m":
        kind, dims, _ = F.split(variant)
        area, perimeter, _, _ = M.geo(dt, kind, [dt(v) for v in dims], args[0])
        r = area / perimeter
        c = np.cbrt(r)
        power, sqrt = c * c, np.sqrt
    elif route == "x":
        # Canonicalize dimensions to the fixture type before evaluating in float64.
        kind, dims = F.section(variant)
        rounded = "/".join([kind, *[repr(float(v)) for v in dims]])
        area = F.geometry_x("flow_area", rounded, args[0])
        r = F.geometry_x("hydraulic_radius", rounded, args[0])
        power, sqrt = np.power(r, 2.0 / 3.0), np.sqrt
    else:
        area, perimeter, _, _ = (F.geo_o if route == "o" else F.geo_s)(F.section(variant), args[0])
        r = area / perimeter
        power, sqrt = r ** (mp.mpf(2) / 3), mp.sqrt
    if name == NAMES[0]:
        result = args[3] * area * power * sqrt(args[2]) / args[1]
    elif name == NAMES[1]:
        result = args[1] / (area * sqrt(r * args[2]))
    else:
        result = args[2] * args[3] * r * args[1]
    return float(result) if route == "x" else result


class Generator(G.Gen):
    """Apply geometry validation before later arguments, including simultaneous failures."""

    def outcome(self, fname: str, variant: str, ar: list[float]) -> object:
        """Check section and depth before the common argument checks and oracle."""
        try:
            sec = F.section(variant)
            if not np.isfinite(ar[0]) or ar[0] <= 0:
                return "InvalidInput:depth"
            F.check_depth(sec, mp.mpf(ar[0]))
        except F.InvalidInputError as exc:
            return f"InvalidInput:{exc.name}"
        return super().outcome(fname, variant, ar)


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    G.DEFAULTS["density"] = 1000.0
    arguments = [
        ["depth", "discharge", "slope", "k"],
        ["depth", "discharge", "slope"],
        ["depth", "slope", "density", "g"],
    ]
    for name, args in zip(NAMES, arguments, strict=True):
        rules = ["ge0" if a == "slope" and name == NAMES[2] else "gt0" for a in args]
        G.FUNCS[name] = G.Fn(
            args,
            rules,
            partial(evaluate, name, "o", np.float64),
            partial(evaluate, name, "s", np.float64),
            partial(evaluate, name, "x", np.float64),
            partial(evaluate, name, "m"),
        )
    for dt, suffix in ((np.float64, ""), (np.float32, "_f32")):
        typ = G.Typ(dt)
        F.CFG["round"] = typ.r
        gen = Generator(typ)
        for name in NAMES:
            for variant in G.SEC_MAIN:
                for depth in (0.1, 0.9):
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
            "tools/oracle/gen_fixtures.py 1.0", "tools/oracle/gen_uniform_inverse.py 1.0"
        )
        path.write_text(header, encoding="utf-8")
        print(f"{path.name}: {count} rows")
