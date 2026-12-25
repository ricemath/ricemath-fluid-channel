"""Generate exact profile classes from independent high precision and float64 roots."""

import argparse
import importlib.util
import pathlib
import platform
from collections.abc import Callable
from importlib.metadata import version
from itertools import pairwise

import numpy as np

# Isolated Python excludes the script directory; load only the permitted local formulas.
ROOT = pathlib.Path(__file__).resolve().parents[2]
SPEC = importlib.util.spec_from_file_location("formulas", ROOT / "tools/oracle/formulas.py")
if SPEC is None or SPEC.loader is None:
    message = "cannot load oracle formulas"
    raise SystemExit(message)
F = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(F)
# The shared oracle initializes mpmath at 100 digits and imports SciPy for route X.
mp = F.mp
brentq = F.optimize.brentq


def roots(v: str, a: list[mp.mpf], *, oracle: bool) -> tuple[mp.mpf, mp.mpf | None]:
    """Return critical and (for a positive bed slope) normal depths by O or X."""
    _, q, n, s, k, g = a
    if oracle:
        return (
            F.critical_depth("o", v, q, g),
            F.normal("o", "manning", v, q, n, s, k) if s > 0 else None,
        )
    top = float(F.section(v)[1][0]) if v.startswith("circ") else 100.0
    yc = brentq(lambda y: np.log(F.x_textbook_fr2(v, y, q, g)), 1e-8, top * (1 - 1e-12), xtol=1e-14)
    if s <= 0:
        return yc, None
    target = q * n / (k * np.sqrt(s))

    def conveyance(y: float) -> float:
        ar = F.geometry_x("flow_area", v, y)
        return ar * (ar / F.geometry_x("wetted_perimeter", v, y)) ** (2 / 3)

    hi = 100.0
    if v.startswith("circ"):
        theta = brentq(lambda t: 5 * t * (1 - np.cos(t)) - 2 * (t - np.sin(t)), 4, 6)
        hi = float(F.section(v)[1][0]) * (1 - np.cos(theta / 2)) / 2
        if target > conveyance(hi):
            raise F.NoValueError
    return yc, brentq(lambda y: conveyance(y) - target, 1e-8, hi, xtol=1e-14)


def classify(a: list[mp.mpf], yc: mp.mpf, yn: mp.mpf | None) -> int:
    """Return the specified one-based class index, excluding zone boundaries."""
    y, _, _, s, _, _ = a
    if y in (yc, yn):
        raise F.NoValueError
    if s <= 0:
        return (9 if s == 0 else 11) + int(y < yc)
    if yn > yc:
        return 1 if y > yn else 2 if y > yc else 3
    if yn < yc:
        return 4 if y > yc else 5 if y > yn else 6
    return 7 if y > yc else 8


def check_inputs(v: str, a: list[mp.mpf]) -> None:
    """Validate input domains independently of the Rust checks."""
    for name, val in zip(("depth", "discharge", "n", "slope", "k", "g"), a, strict=True):
        if not mp.isfinite(val) or (name != "slope" and val <= 0):
            raise F.InvalidInputError(name)
    F.check_depth(F.section(v), a[0])


def row(v: str, a: list[mp.mpf]) -> str | None:
    """Evaluate a row, validate independent agreement and format the shared table schema."""
    error, value = "-", "-"
    try:
        check_inputs(v, a)
        yc, yn = roots(v, a, oracle=True)
        for boundary in (yc, yn):
            if boundary is not None and abs(a[0] - boundary) <= mp.mpf("1e-6") * abs(boundary):
                return None
        if yn is not None and abs(yn - yc) <= mp.mpf("1e-6") * abs(yc):
            return None
        result = classify(a, yc, yn)
        xa = list(map(float, a))
        assert result == classify(xa, *roots(v, xa, oracle=False))
        value = str(result)
    except F.InvalidInputError as exc:
        error = f"InvalidInput:{exc.name}"
    except F.NoValueError:
        error = "NoValue"
        try:
            roots(v, list(map(float, a)), oracle=False)
        except F.NoValueError:
            pass
        else:
            message = "X must also reject maximum discharge"
            raise AssertionError(message) from None
    tail = [error, value, value, "0", "0", value, "-"]
    return "\t".join(["profile_class", v, *[repr(float(x)) for x in a], "-", "-", *tail])


def generate(date: str, dtype: Callable[[float], float]) -> None:
    """Write type-rounded rows with two depths in every available zone and six errors."""
    F.CFG["round"] = dtype
    rows = []
    for v in ("rect/3", "trap/2/1.5", "tri/0.75", "circ/3"):
        for s in (1e-4, 0.05, 0, -1e-3):
            a = list(map(F.rnd, [1, 1, 0.013, s, 1, 9.81]))
            yc, yn = roots(v, a, oracle=True)
            boundaries = sorted([yc] if yn is None else [yc, yn])
            edges = [mp.mpf(0), *boundaries, boundaries[-1] * 2]
            for lo, hi in pairwise(edges):
                rows.extend(
                    row(v, list(map(F.rnd, [lo + fraction * (hi - lo), *a[1:]])))
                    for fraction in (0.33, 0.67)
                )
    for pos, val in ((0, np.nan), (1, 0), (2, 0), (4, 0), (5, 0), (1, 100)):
        a = [1, 1, 0.013, 1e-4, 1, 9.81]
        a[pos] = val
        rows.append(row("circ/3", list(map(F.rnd, a))))
    kind = "f32" if dtype is not float else "f64"
    suffix = "_f32" if kind == "f32" else ""
    header = (
        f"# generator: tools/oracle/gen_profile_class.py 1.0; date {date}; type {kind}\n"
        f"# python {platform.python_version()}, mpmath {mp.__version__}, "
        f"numpy {np.__version__}, "
        f"scipy {version('scipy')}; precision 100 digits\n"
        "# O: mpmath roots; X: scipy brentq; exact indices, scale = k = 0.\n"
        "# Only separated depth/root comparisons (>1e-6 relative) with O/X agreement.\n"
    )
    columns = "function variant a1 a2 a3 a4 a5 a6 a7 a8 error o o_dec scale k x mono"
    path = ROOT / f"tests/data/profile_class{suffix}.tsv"
    path.parent.mkdir(exist_ok=True)
    path.write_text(
        header
        + columns.replace(" ", "\t")
        + "\n"
        + "\n".join(r for r in rows if r is not None)
        + "\n",
        encoding="utf-8",
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    for precision in (float, lambda x: np.float32(x).item()):
        generate(args.date, precision)
