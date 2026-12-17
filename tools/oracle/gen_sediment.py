"""Generate sediment-transport references; run with oracle Python -I."""

import importlib
import pathlib
from typing import Any

mp = importlib.import_module("mpmath")
Num = Any

# Columns of a case: shear stress, critical Shields, two densities, diameter, gravity, viscosity (SI).
CASES = (
    ("5.0", "0.047", "2650", "1000", "0.002", "9.81", "1.0e-6"),
    ("25.0", "0.047", "2650", "1000", "0.01", "9.81", "1.0e-6"),
    ("2.0", "0.03", "2650", "1000", "0.0005", "9.81", "1.3e-6"),
    ("150.0", "0.047", "2700", "1025", "0.03", "9.80665", "1.2e-6"),
    ("0.4", "0.047", "2650", "1000", "0.002", "9.81", "1.0e-6"),
    ("0.0", "0.0", "2650", "1000", "0.002", "9.81", "1.0e-6"),
)


def values(case: tuple) -> dict[str, Num]:
    """Evaluate the definitions of the four functions for one case."""
    tau, tc, rs, r, d, g, nu = map(mp.mpf, case)
    theta = tau / ((rs - r) * g * d)
    rel = rs / r - 1
    scale = mp.sqrt(rel * g * d**3)
    a = 36 * nu**2 / (g * d**3 * rel)
    fall = mp.sqrt(mp.mpf(2) / 3 + a) - mp.sqrt(a)
    moving = theta > tc
    return {
        "shields_parameter": theta,
        "critical_shear_stress": tc * (rs - r) * g * d,
        "bedload_mpm": 8 * mp.power(theta - tc, mp.mpf("1.5")) * scale if moving else mp.mpf(0),
        "bedload_eb": 40 * fall * theta**3 * scale if moving else mp.mpf(0),
    }


def main() -> None:
    """Write tests/data/sediment.tsv: function, a1..a7, expected value."""
    rows = []
    with mp.workdps(100):
        for case in CASES:
            rows += [[name, *case, mp.nstr(v, 40)] for name, v in values(case).items()]
    folder = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data"
    head = ["function", *[f"a{i}" for i in range(1, 8)], "o"]
    text = ["# gen_sediment.py v1.0; mpmath at 100 digits, 40 digits written", "\t".join(head)]
    text += ["\t".join(r) for r in rows]
    (folder / "sediment.tsv").write_text("\n".join(text) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
