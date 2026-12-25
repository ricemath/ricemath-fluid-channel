"""Generate parabola and compound section references; run with oracle Python -I."""

import importlib
import pathlib
from typing import Any

mp = importlib.import_module("mpmath")
Num = Any


def parabola(c: float, y: float) -> tuple:
    """Area and perimeter by quadrature (no closed form); top width and radius."""
    c, y = mp.mpf(c), mp.mpf(y)
    area = mp.quad(lambda t: 2 * c * mp.sqrt(t), [0, y])
    top = 2 * c * mp.sqrt(y)
    edge = c * mp.sqrt(y)
    perim = 2 * mp.quad(lambda x: mp.sqrt(1 + (2 * x / c**2) ** 2), [0, edge])
    return area, perim, top, area / perim


def part(k: Num, n: Num, a: Num, p: Num) -> Num:
    """Manning conveyance of one part."""
    return k / n * a * (a / p) ** (mp.mpf(2) / 3) if a > 0 else mp.mpf(0)


def compound(args: tuple, n1: str, n2: str, k: str) -> tuple:
    """Strip integration of the section, then the two conveyance definitions."""
    b, z, h, wl, wr, y = map(mp.mpf, args)
    n1, n2, k = map(mp.mpf, (n1, n2, k))
    low, over = min(y, h), max(y - h, 0)
    wide = b + 2 * z * h
    area_main = mp.quad(lambda t: b + 2 * z * t, [0, low]) + wide * over
    pm = b + 2 * mp.hypot(1, z) * low
    area_fp = (wl + wr) * over
    pf = sum((w + over for w in (wl, wr) if w > 0), mp.mpf(0)) if over > 0 else mp.mpf(0)
    top = wide + wl + wr if over > 0 else b + 2 * z * low
    area, perim = area_main + area_fp, pm + pf
    dcm = part(k, n1, area_main, pm) + part(k, n2, area_fp, pf)
    ne = ((pm * n1 ** mp.mpf("1.5") + pf * n2 ** mp.mpf("1.5")) / perim) ** (mp.mpf(2) / 3)
    return area, perim, top, area / perim, dcm, part(k, ne, area, perim)


def main() -> None:
    """Write tests/data/shapes.tsv: function, a1..a9, expected value."""
    rows = []
    with mp.workdps(100):
        names = [
            "parabola_area",
            "parabola_wetted_perimeter",
            "parabola_top_width",
            "parabola_hydraulic_radius",
        ]
        for c, y in ((1.5, 4.0), (0.7, 0.3), (2.0, 9.0), (0.25, 0.01)):
            for name, v in zip(names, parabola(c, y), strict=True):
                rows.append([name, repr(c), repr(y), *["-"] * 7, mp.nstr(v, 60)])
        names = [
            "compound_flow_area",
            "compound_wetted_perimeter",
            "compound_top_width",
            "compound_hydraulic_radius",
            "compound_conveyance_dcm",
            "compound_conveyance_scm",
        ]
        for args in (
            (4.0, 0.0, 1.0, 10.0, 6.0, 1.5),
            (3.0, 1.5, 1.2, 25.0, 40.0, 2.0),
            (5.0, 2.0, 1.0, 0.0, 30.0, 1.1),
            (4.0, 1.0, 1.0, 8.0, 8.0, 0.6),
        ):
            for name, v in zip(names, compound(args, "0.03", "0.06", "1.0"), strict=True):
                rows.append([name, *map(repr, args), "0.03", "0.06", "1.0", mp.nstr(v, 60)])
    folder = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data"
    folder.mkdir(parents=True, exist_ok=True)
    head = ["function", *[f"a{i}" for i in range(1, 10)], "o"]
    text = ["# gen_shapes.py v1.0; mpmath at 100 digits, 60 digits written", "\t".join(head)]
    text += ["\t".join(r) for r in rows]
    (folder / "shapes.tsv").write_text("\n".join(text) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
