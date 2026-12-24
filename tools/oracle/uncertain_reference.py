"""Reference derivatives of the section functions at 50 digits (mpmath).

Writes tests/data/uncertain_reference.tsv. The formulas are the textbook forms of the
cross sections (the area, wetted perimeter, top width and first moment of a rectangle,
trapezoid, triangle and circle segment); the derivatives come from mpmath numerical
differentiation of these formulas. No Rust code is read or called.
"""

import importlib
import sys
from pathlib import Path

mp = importlib.import_module("mpmath")
mp.mp.dps = 50
ROOT = Path(__file__).resolve().parents[2]


def parts(
    kind: str, p1: float, p2: float, y: float
) -> tuple[float, float, float, float]:
    """Return area, perimeter, top width, first moment about the surface."""
    if kind == "rect":
        return p1 * y, p1 + 2 * y, p1, p1 * y * y / 2
    if kind == "trap":
        h = mp.sqrt(1 + p2 * p2)
        area = (p1 + p2 * y) * y
        return (
            area,
            p1 + 2 * y * h,
            p1 + 2 * p2 * y,
            (3 * p1 * y * y + 2 * p2 * y**3) / 6,
        )
    if kind == "tri":
        h = mp.sqrt(1 + p1 * p1)
        return p1 * y * y, 2 * y * h, 2 * p1 * y, p1 * y**3 / 3
    d = p1
    alpha = mp.acos(1 - 2 * y / d)
    s, c = mp.sin(alpha), mp.cos(alpha)
    r = d / 2
    g = alpha - s * c
    return (
        r * r * g,
        d * alpha,
        d * s,
        r**3 * (mp.mpf(2) / 3 * s**3 - c * g),
    )


def output(name: str, kind: str, p1: float, p2: float, y: float) -> float:
    """Return one output of a section function."""
    a, p, t, m = parts(kind, p1, p2, y)
    return {
        "flow_area": a,
        "wetted_perimeter": p,
        "top_width": t,
        "hydraulic_radius": a / p,
        "centroid_depth": m / a,
    }[name]


POINTS = [
    ("rect", "3.0", "0", "0.5"),
    ("rect", "2.5", "0", "1.75"),
    ("trap", "2.0", "1.5", "1.0"),
    ("trap", "4.0", "0.0", "0.3"),
    ("trap", "1.2", "2.5", "2.2"),
    ("tri", "2.0", "0", "0.8"),
    ("circ", "2.0", "0", "0.3"),
    ("circ", "2.0", "0", "1.0"),
    ("circ", "2.0", "0", "1.7"),
    ("circ", "1.5", "0", "0.05"),
]
NAMES = [
    "flow_area",
    "wetted_perimeter",
    "top_width",
    "hydraulic_radius",
    "centroid_depth",
]


JUMP_POINTS = [
    ("2.0", "0.15", "1.5", "9.81"),
    ("3.0", "0.2", "2.0", "9.81"),
    ("2.0", "1.2", "1.5", "9.81"),
    ("1.5", "0.9", "1.0", "9.80665"),
]


def jump_loss(w: float, y1: float, q: float, g: float) -> float:
    """Head loss of a jump in a rectangle: sequent depth from the momentum balance."""
    fr2 = (q / w) ** 2 / (g * y1**3)
    y2 = y1 / 2 * (mp.sqrt(1 + 8 * fr2) - 1)
    lo, hi = min(y1, y2), max(y1, y2)
    return (hi - lo) ** 3 / (4 * lo * hi)


def jump_rows() -> list[str]:
    """Rows of jump_head_loss: name, kind, w, g, depth, q, then the four derivatives, value."""
    rows = []
    for w, y, q, g in JUMP_POINTS:
        x = (mp.mpf(w), mp.mpf(y), mp.mpf(q), mp.mpf(g))
        d = [mp.diff(jump_loss, x, tuple(int(i == k) for i in range(4))) for k in range(4)]
        cols = ["jump_head_loss", "rect", w, g, y, q]
        cols += [mp.nstr(v, 30) for v in (d[0], d[1], d[2], d[3], jump_loss(*x))]
        rows.append("\t".join(cols))
    return rows


def sequent_loss(w: float, y1: float, q: float, g: float) -> float:
    """Conjugate depth of a jump in a rectangle from the momentum balance (the other root)."""
    fr2 = (q / w) ** 2 / (g * y1**3)
    return y1 / 2 * (mp.sqrt(1 + 8 * fr2) - 1)


def sequent_rows() -> list[str]:
    """Rows of sequent_depth: name, kind, w, g, depth, q, then the four derivatives, value."""
    rows = []
    for w, y, q, g in JUMP_POINTS:
        x = (mp.mpf(w), mp.mpf(y), mp.mpf(q), mp.mpf(g))
        d = [mp.diff(sequent_loss, x, tuple(int(i == k) for i in range(4))) for k in range(4)]
        cols = ["sequent_depth", "rect", w, g, y, q]
        cols += [mp.nstr(v, 30) for v in (d[0], d[1], d[2], d[3], sequent_loss(*x))]
        rows.append("\t".join(cols))
    return rows


def main() -> None:
    """Write the table."""
    rows = ["# function\tkind\tp1\tp2\tdepth\td_p1\td_p2\td_depth\tvalue"]
    for name in NAMES:
        for kind, a, b, c in POINTS:
            p1, p2, y = mp.mpf(a), mp.mpf(b), mp.mpf(c)

            def f(
                x1: float, x2: float, x3: float, kind: str = kind, name: str = name
            ) -> float:
                return output(name, kind, x1, x2, x3)

            g1 = mp.diff(f, (p1, p2, y), (1, 0, 0))
            g2 = mp.diff(f, (p1, p2, y), (0, 1, 0)) if kind == "trap" else 0
            g3 = mp.diff(f, (p1, p2, y), (0, 0, 1))
            cols = [name, kind, a, b, c]
            cols += [mp.nstr(v, 30) for v in (g1, g2, g3, f(p1, p2, y))]
            rows.append("\t".join(cols))
    rows += jump_rows()
    rows += sequent_rows()
    out = ROOT / "tests/data/uncertain_reference.tsv"
    out.write_text("\n".join(rows) + "\n")
    sys.stdout.write(str(len(rows) - 1) + " rows\n")


if __name__ == "__main__":
    main()
