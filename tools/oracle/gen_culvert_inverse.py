"""Generate culvert inverse references; run with oracle Python -I and --date YYYY-MM-DD."""

import argparse
import importlib.util
import math
import pathlib
import platform

import mpmath as mp
import numpy as np
import scipy
from scipy.optimize import brentq

HERE = pathlib.Path(__file__).resolve().parent
SPEC = importlib.util.spec_from_file_location("culvert_formulas", HERE / "formulas.py")
if SPEC is None or SPEC.loader is None:
    msg = "cannot load forward formulas"
    raise SystemExit(msg)
F = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(F)
NAMES = ["culvert_full_flow_discharge", "culvert_outlet_control_discharge"]
COLUMNS = ["function", "variant", *[f"a{i}" for i in range(1, 9)],
           "error", "o", "o_dec", "scale", "k", "x", "mono"]


def geometry(variant: str, cast: object, pi: object) -> tuple:
    """Evaluate full-barrel geometry in the requested arithmetic."""
    dims = [cast(float(v)) for v in variant.split("/")[1:]]
    if variant.startswith("circ/"):
        d = dims[0]
        return pi * cast(0.25) * (d * d), pi * d
    span, rise = dims
    return span * rise, (span + rise) * cast(2)


def reference(kind: int, variant: str, a: list[float]) -> tuple:
    """Return closed-form O checked by the forward oracle and independent brentq X."""
    head, length, n, ke, k, g = map(mp.mpf, a[:6])
    loss = head if kind == 0 else head - mp.mpf(a[6]) + length * mp.mpf(a[7])
    area, perimeter = geometry(variant, mp.mpf, mp.pi)
    coefficient = 1 + ke + 2 * g * n**2 * length / (k**2 * (area / perimeter)**(mp.mpf(4) / 3))
    o = area * mp.sqrt(2 * g * loss / coefficient)
    forward = [o, length, n, ke, k, g, *map(mp.mpf, a[6:])]
    assert abs(F.culvert("o", variant, *forward) - head) <= mp.mpf("1e-40")
    ar, p = geometry(variant, np.float64, np.float64(np.pi))
    # Solve for the available loss, avoiding headwater cancellation in the root residual.
    target = a[0] if kind == 0 else a[0] - a[6] + a[1] * a[7]
    length, n, ke, k, g = map(np.float64, a[1:6])
    def residual(q: float) -> float:
        velocity = q / ar
        friction = length * (n * q / (k * ar * (ar / p)**(2.0 / 3.0)))**2
        return float((1 + ke) * velocity**2 / (2 * g) + friction) - target
    x = brentq(residual, 0.0, max(1.0, float(o) * 2), xtol=1e-100, rtol=1e-14) if loss else 0.0
    return o, x


def mirror(kind: int, dt: type, variant: str, a: list[float]) -> float:
    """Mirror the specified closed form solely to derive C8 tolerance factors."""
    head, length, n, ke, k, g = map(dt, a[:6])
    loss = head if kind == 0 else head - dt(a[6]) + length * dt(a[7])
    area, perimeter = geometry(variant, dt, dt(np.pi))
    c = np.cbrt(area / perimeter)
    fric = (g + g) * (n * n) * length / (k * k * (c * c * c * c))
    return float(area * np.sqrt((g + g) * loss / (dt(1) + ke + fric)))


def headwater_args(dt: type, loss: float, a: list[float]) -> list[float]:
    """Construct rounded headwaters, with an exact representable zero-flow boundary."""
    a.extend([float(dt(1.0)), float(dt(0.01))])
    if loss == 0:
        fall = mp.mpf(a[1]) * mp.mpf(a[7])
        rounded = dt(float(fall))
        if mp.mpf(float(rounded)) > fall:
            rounded = np.nextafter(rounded, dt(0))
        a[6] = float(fall - mp.mpf(float(rounded)))
    head = mp.mpf(a[0]) + mp.mpf(a[6]) - mp.mpf(a[1]) * mp.mpf(a[7])
    a[0] = float(dt(float(head)))
    # Round heads upward to remain in the nonnegative-loss domain.
    if mp.mpf(a[0]) < head:
        a[0] = float(np.nextafter(dt(a[0]), dt(np.inf)))
    return a


def generate(dt: type, date: str, path: pathlib.Path) -> None:
    """Write eight value rows and four named error rows for each inverse."""
    rows = []
    for kind, name in enumerate(NAMES):
        values = []
        for base_variant in ("circ/1.2", "box/2/1.5"):
            parts = base_variant.split("/")
            variant = "/".join([parts[0], *[repr(float(dt(v))) for v in parts[1:]]])
            for loss in (0.0, 0.01, 0.5, 3.0):
                a = [float(dt(v)) for v in (loss, 30.0, 0.013, 0.5, 1.0, 9.80665)]
                if kind:
                    a = headwater_args(dt, loss, a)
                o, x = reference(kind, variant, a)
                values.append((variant, a, o, x))
        worst = max((float(abs(mp.mpf(mirror(kind, dt, v, a)) - o) / abs(o))
                     / np.finfo(dt).eps for v, a, o, _ in values if o), default=0)
        k = max(16, 2 ** math.ceil(math.log2(max(1, 4 * worst))))
        for variant, a, o, x in values:
            assert abs(mp.mpf(x) - o) <= mp.mpf("1e-6") * abs(o)
            rows.append([name, variant, *map(repr, a), *["-"] * (8 - len(a)), "-",
                         repr(float(o)), mp.nstr(o, 100), repr(float(abs(o))),
                         str(k), repr(x), "up"])
        errors = [(0, -1.0, "InvalidInput:loss"), (4, 0.0, "InvalidInput:k"),
                  (0, float("nan"), "InvalidInput:loss"), (5, 0.0, "InvalidInput:g")]
        if kind:
            errors = [(0, float("nan"), "InvalidInput:headwater"),
                      (0, -1.0, "NoValue"), (4, 0.0, "InvalidInput:k"),
                      (6, -1.0, "InvalidInput:outlet_depth")]
        for index, bad, error in errors:
            a = [1.0, 30.0, 0.013, 0.5, 1.0, 9.80665, *([1.0, 0.01] if kind else [])]
            a = [float(dt(v)) for v in a]
            a[index] = bad
            rows.append([name, "box/2/1.5", *map(repr, a), *["-"] * (8 - len(a)),
                         error, *["-"] * 6])
    header = [f"# tools/oracle/gen_culvert_inverse.py 1.0; {date}; precision 100 digits",
              (f"# Python {platform.python_version()}; mpmath {mp.__version__}; "
               f"numpy {np.__version__}; scipy {scipy.__version__}"),
              "# O: abs(y-o)<=k eps scale; X: abs(y-x)<=k eps scale+abs(x-o); scale=abs(o).",
              "# C8: k is a power of two >=4*max mirror error/(eps scale), floor 16.",
              "# Zero-flow headwaters use an exact fall split; other heads round upward."]
    path.write_text("\n".join(["; ".join(header), "\t".join(COLUMNS),
                               *("\t".join(row) for row in rows)]) + "\n", encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    folder = HERE.parents[1] / "tests" / "data"
    folder.mkdir(parents=True, exist_ok=True)
    with mp.workdps(100):
        for dt, suffix in ((np.float64, ""), (np.float32, "_f32")):
            generate(dt, date, folder / f"culvert_inverse{suffix}.tsv")
