"""Generate weir extension data; run with oracle Python -I and --date YYYY-MM-DD."""

import argparse
import importlib
import math
import pathlib
import platform
from numbers import Real

import numpy as np

# Scientific packages are required only in the dedicated oracle environment.
mp = importlib.import_module("mpmath")
scipy = importlib.import_module("scipy")
quad = importlib.import_module("scipy.integrate").quad
brentq = importlib.import_module("scipy.optimize").brentq

NAMES = ["trapezoidal_weir_discharge", "trapezoidal_weir_head", "v_notch_weir_head"]
COLUMNS = [
    "function",
    "variant",
    *[f"a{i}" for i in range(1, 9)],
    "error",
    "o",
    "o_dec",
    "scale",
    "k",
    "x",
    "mono",
]


def flow(b: Real, z: Real, h: Real, cd: Real, g: Real) -> Real:
    """Evaluate the strip integral in closed form at 100 digits."""
    bottom, slope, head, coefficient, gravity = map(mp.mpf, (b, z, h, cd, g))
    return (
        coefficient
        * mp.sqrt(2 * gravity)
        * head ** mp.mpf("1.5")
        * (2 * bottom / 3 + 8 * slope * head / 15)
    )


def reference(kind: int, a: list[float]) -> tuple[Real, Real, float]:
    """Return O, its conditioned scale, and independent quadrature/brentq X."""
    m = [mp.mpf(v) for v in a]
    if kind == 2:
        angle, q, cd, g = m
        b, z = mp.mpf(0), mp.tan(angle / 2)
    else:
        b, z, q, cd, g = m

    def integral(h: float) -> float:
        return (
            float(cd)
            * quad(
                lambda t: (float(b) + 2 * float(z) * t) * math.sqrt(2 * float(g) * (h - t)),
                0,
                h,
                epsabs=1e-24,
                epsrel=1e-12,
            )[0]
        )

    if kind == 0:
        o = flow(b, z, q, cd, g)
        return o, mp.fabs(o), integral(float(q))
    upper = (
        (3 * q / (2 * cd * b * mp.sqrt(2 * g))) ** (mp.mpf(2) / 3)
        if b
        else (15 * q / (8 * cd * z * mp.sqrt(2 * g))) ** mp.mpf("0.4")
    )
    o = (
        mp.findroot(lambda h: flow(b, z, h, cd, g) - q, (upper / 4, upper), solver="anderson")
        if q
        else mp.mpf(0)
    )
    derivative = cd * mp.sqrt(2 * g) * mp.sqrt(o) * (b + 4 * z * o / 3)
    scale = abs(o) + abs(q) / derivative if q else mp.mpf(0)
    x = (
        brentq(lambda h: integral(h) - float(q), 0, float(upper) * 2, xtol=1e-100, rtol=1e-14)
        if q
        else 0.0
    )
    return o, scale, x


def mirror(kind: int, dt: type, a: list[float]) -> float:
    """Mirror each closed form in the target type for C8; solver uses fixed k=64."""
    if kind == 0:
        b, z, h, cd, g = map(dt, a)
        return float(
            cd * np.sqrt(g + g) * (h * np.sqrt(h)) * (dt(2) / dt(3) * b + dt(8) / dt(15) * z * h)
        )
    angle, q, cd, g = map(dt, a)
    u = dt(15) * q / (dt(8) * cd * np.tan(angle * dt(0.5)) * np.sqrt(g + g))
    return float(u ** dt(0.4))


def generate(dt: type, date: str, path: pathlib.Path) -> None:
    """Write eight values and three error rows per function, using rounded inputs."""
    rows = []
    for kind, name in enumerate(NAMES):
        values = []
        for i, h in enumerate([0.0, 0.001, 0.01, 0.1, 0.3, 0.7, 1.0, 3.0]):
            z = [0.0, 0.25, 1.0][i % 3]
            angle = [math.pi / 3, math.pi / 2][i % 2]
            b, slope = (0.0, float(mp.tan(angle / 2))) if kind == 2 else (2.0, z)
            q = float(flow(*map(mp.mpf, [b, slope, h, 0.62, 9.80665])))
            a = (
                [angle, q, 0.62, 9.80665]
                if kind == 2
                else [b, z, h if kind == 0 else q, 0.62, 9.80665]
            )
            a = [float(dt(v)) for v in a]
            o, scale, x = reference(kind, a)
            values.append((a, o, scale, x))
        worst = (
            max(
                (
                    float(abs(mp.mpf(mirror(kind, dt, a)) - o) / scale) / np.finfo(dt).eps
                    for a, o, scale, _ in values
                    if scale
                ),
                default=0,
            )
            if kind != 1
            else 0
        )
        k = 64 if kind == 1 else max(16, 2 ** math.ceil(math.log2(max(1, 4 * worst))))
        for a, o, scale, x in values:
            assert abs(mp.mpf(x) - o) <= mp.mpf("1e-6") * scale
            rows.append(
                [
                    name,
                    "-",
                    *map(repr, a),
                    *["-"] * (8 - len(a)),
                    "-",
                    repr(float(o)),
                    mp.nstr(o, 100),
                    repr(float(scale)),
                    str(k),
                    repr(x),
                    "-",
                ]
            )
        for index, bad in ((0, 0.0), (1, -1.0), (-1, float("nan"))):
            a = [math.pi / 2, 1.0, 0.62, 9.80665] if kind == 2 else [2.0, 1.0, 1.0, 0.62, 9.80665]
            a[index] = bad
            arg = (
                ["angle", "discharge", "cd", "g"]
                if kind == 2
                else ["width", "side_slope", "head" if kind == 0 else "discharge", "cd", "g"]
            )[index]
            rows.append(
                [name, "-", *map(repr, a), *["-"] * (8 - len(a)), f"InvalidInput:{arg}", *["-"] * 6]
            )
    header = [
        f"# gen_weir_heads.py v1.0; {date}; 100 digits",
        (
            f"# Python {platform.python_version()}; mpmath {mp.__version__}; "
            f"numpy {np.__version__}; scipy {scipy.__version__}"
        ),
        (
            "# O: abs(y-o)<=k eps scale; X: abs(y-x)<=k eps scale+abs(x-o). "
            "Root scale=abs(H)+abs(Q)/abs(dQ/dH), otherwise abs(O). "
            "C8: k power of two >=4*max mirror error/(eps scale), floor 16; solver 64."
        ),
    ]
    path.write_text(
        "\n".join([*header, "\t".join(COLUMNS), *("\t".join(row) for row in rows)]) + "\n",
        encoding="utf-8",
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    folder = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data"
    folder.mkdir(parents=True, exist_ok=True)
    with mp.workdps(100):
        for dt, suffix in ((np.float64, ""), (np.float32, "_f32")):
            generate(dt, date, folder / f"weir_heads{suffix}.tsv")
