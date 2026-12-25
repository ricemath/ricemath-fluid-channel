"""A float64 and float32 mirror (numpy) of the methods of the crate and of the stub docs.

It sets the tolerance factor `k` of each fixture row: `k` is the smallest power of two at
least 4 times the largest error of the mirror of a function and variant, at least 16. It is
not code under test. It follows the method of each module doc step by step, in the same type,
with each constant rounded to the type (as `T::from_f64` does in the crate). A function that
the crate computes with the bracketing solver has no mirror (None): its rows get k = 64.
"""

from collections.abc import Callable

import numpy as np

Num = np.floating
Geo = tuple[Num, Num, Num, Num]

# Series of g(phi) = phi - sin(phi) cos(phi) = phi^3 * sum G[j] phi^(2 j) and of
# f(phi) = (2/3) sin(phi)^3 - cos(phi) g(phi) = phi^5 * sum F[j] phi^(2 j), used for phi < 1.
G = [
    6.666_666_666_666_666e-1,
    -1.333_333_333_333_333_3e-1,
    1.269_841_269_841_269_8e-2,
    -7.054_673_721_340_388e-4,
    2.565_335_898_669_232e-5,
    -6.577_784_355_562_133e-7,
    1.252_911_305_821_358_7e-8,
    -1.842_516_626_207_880_4e-10,
    2.154_990_206_091_088_2e-12,
    -2.052_371_624_848_655_7e-14,
    1.622_428_161_935_696e-16,
    -1.081_618_774_623_797_4e-18,
]
F = [
    1.333_333_333_333_333_3e-1,
    -3.492_063_492_063_492e-2,
    4.497_354_497_354_497e-3,
    -3.695_687_029_020_362_4e-4,
    2.133_411_855_634_078e-5,
    -9.143_927_794_721_446e-7,
    3.025_595_832_162_903_4e-8,
    -7.962_104_817_578_651e-10,
    1.706_165_599_902_919_4e-11,
    -3.034_681_958_951_251_4e-13,
    4.552_022_949_773_51e-15,
    -5.835_926_860_447_255e-17,
    6.468_391_840_632_451e-19,
]


def series(dt: type, coef: list[float], x2: Num) -> Num:
    """Return sum coef[j] x2^j by Horner's rule, from the last coefficient."""
    acc = dt(0)
    for cf in reversed(coef):
        acc = acc * x2 + dt(cf)
    return acc


def geo(dt: type, kind: str, dims: list[Num], y: Num) -> Geo:
    """Mirror of section::geometry: area, wetted perimeter, top width, first moment."""
    one, two = dt(1), dt(2)
    if kind == "rect":
        b = dims[0]
        a = b * y
        return a, b + (y + y), b, a * (y * dt(0.5))
    if kind in ("trap", "tri"):
        b = dims[0] if kind == "trap" else dt(0)
        z = dims[-1]
        t = z * y
        a = (b + t) * y
        h = np.hypot(one, z)
        if kind == "tri":
            return a, (y + y) * h, t + t, a * y / dt(3)
        return a, b + (y + y) * h, b + (t + t), a * y * (b * dt(3) + t * two) / ((b + t) * dt(6))
    d = dims[0]
    if y <= d * dt(0.5):
        phi = two * np.arcsin(np.sqrt(y / d))
    else:
        phi = dt(np.pi) - two * np.arcsin(np.sqrt((d - y) / d))
    top = two * np.sqrt(y * (d - y))
    if phi < one:
        p2 = phi * phi
        g = phi * p2 * series(dt, G, p2)
        f = phi * p2 * p2 * series(dt, F, p2)
    else:
        s = top / d
        c = (d - (y + y)) / d
        g = phi - s * c
        f = dt(2) / dt(3) * (s * s * s) - c * g
    r = d * dt(0.5)
    return (r * r) * g, d * phi, top, (r * r * r) * f


Fn = Callable[..., Num | None]


def field(name: str) -> Fn:
    """Return the mirror of one geometric function."""

    def m(dt: type, kind: str, dims: list[Num], y: Num) -> Num:
        a, p, t, m1 = geo(dt, kind, dims, y)
        return {
            "flow_area": a,
            "wetted_perimeter": p,
            "top_width": t,
            "hydraulic_radius": a / p,
            "centroid_depth": m1 / a,
        }[name]

    return m


def froude(dt: type, kind: str, dims: list[Num], *a: Num) -> Num:
    """Mirror of critical::froude_number; a = (y, Q, g)."""
    y, q, g = a
    ar, _, t, _ = geo(dt, kind, dims, y)
    v = q / ar
    return v * np.sqrt(t / (g * ar))


def critical_depth(dt: type, kind: str, dims: list[Num], *a: Num) -> Num | None:
    """Mirror of the closed forms of critical::critical_depth; a = (Q, g)."""
    q, g = a
    if kind == "rect":
        u = q / dims[0] / np.sqrt(g)
        c = np.cbrt(u)
        return c * c
    if kind == "tri":
        u = q / (dims[0] * np.sqrt(g * dt(0.5)))
        return u ** dt(0.4)
    return None


def manning(dt: type, kind: str, dims: list[Num], *a: Num) -> Num:
    """Mirror of uniform::manning_discharge; a = (y, n, S, k)."""
    y, n, s, k = a
    ar, p, _, _ = geo(dt, kind, dims, y)
    c = np.cbrt(ar / p)
    return k / n * ar * (c * c) * np.sqrt(s)


def chezy(dt: type, kind: str, dims: list[Num], *a: Num) -> Num:
    """Mirror of uniform::chezy_discharge; a = (y, C, S)."""
    y, cc, s = a
    ar, p, _, _ = geo(dt, kind, dims, y)
    return cc * ar * np.sqrt(ar / p * s)


def energy(dt: type, kind: str, dims: list[Num], *a: Num) -> Num:
    """Mirror of energy::specific_energy; a = (y, Q, g)."""
    y, q, g = a
    v = q / geo(dt, kind, dims, y)[0]
    return y + v * v / (g + g)


def force(dt: type, kind: str, dims: list[Num], *a: Num) -> Num:
    """Mirror of jump::specific_force; a = (y, Q, g)."""
    y, q, g = a
    ar, _, _, m1 = geo(dt, kind, dims, y)
    return q / ar * q / g + m1


def friction(dt: type, kind: str, dims: list[Num], *a: Num) -> Num:
    """Mirror of gvf::friction_slope; a = (y, Q, n, k)."""
    y, q, n, k = a
    ar, p, _, _ = geo(dt, kind, dims, y)
    c = np.cbrt(ar / p)
    u = n * q / (k * ar * (c * c))
    return u * u


def gvf(dt: type, kind: str, dims: list[Num], *a: Num) -> Num:
    """Mirror of gvf::gvf_slope; a = (y, Q, n, S0, k, g)."""
    y, q, n, s0, k, g = a
    fr = froude(dt, kind, dims, y, q, g)
    return (s0 - friction(dt, kind, dims, y, q, n, k)) / (dt(1) - fr * fr)


def direct(dt: type, kind: str, dims: list[Num], steps: int, *a: Num) -> Num:
    """Mirror of gvf::direct_step_length; a = (Q, n, S0, k, g, y_start, y_end)."""
    q, n, s0, k, g, ys, ye = a
    nn = dt(steps)
    total = dt(0)
    y0 = ys
    e0 = energy(dt, kind, dims, y0, q, g)
    f0 = friction(dt, kind, dims, y0, q, n, k)
    for i in range(1, steps + 1):
        y1 = ye if i == steps else ys + (ye - ys) * (dt(i) / nn)
        e1 = energy(dt, kind, dims, y1, q, g)
        f1 = friction(dt, kind, dims, y1, q, n, k)
        total = total + (e1 - e0) / (s0 - (f0 + f1) * dt(0.5))
        e0, f0 = e1, f1
    return total


def weir_rect(dt: type, *a: Num) -> Num:
    """Mirror of weir::rectangular_weir_discharge; a = (b, H, cd, g)."""
    b, h, cd, g = a
    return dt(2) / dt(3) * cd * b * np.sqrt(g + g) * (h * np.sqrt(h))


def weir_vnotch(dt: type, *a: Num) -> Num:
    """Mirror of weir::v_notch_weir_discharge; a = (angle, H, cd, g)."""
    th, h, cd, g = a
    return dt(8) / dt(15) * cd * np.tan(th * dt(0.5)) * np.sqrt(g + g) * (h * h * np.sqrt(h))


def weir_broad(dt: type, *a: Num) -> Num:
    """Mirror of weir::broad_crested_weir_discharge; a = (b, H, cd, g)."""
    b, h, cd, g = a
    w = h * dt(2) / dt(3)
    return cd * b * np.sqrt(g) * (w * np.sqrt(w))


def weir_head(dt: type, *a: Num) -> Num:
    """Mirror of weir::rectangular_weir_head; a = (b, Q, cd, g)."""
    b, q, cd, g = a
    u = q * dt(3) / (cd * dt(2) * b * np.sqrt(g + g))
    c = np.cbrt(u)
    return c * c


def barrel(dt: type, kind: str, dims: list[Num]) -> tuple[Num, Num]:
    """Mirror of the full barrel of culvert: area and wetted perimeter."""
    if kind == "box":
        return dims[0] * dims[1], (dims[0] + dims[1]) * dt(2)
    d = dims[0]
    return dt(np.pi) * dt(0.25) * (d * d), dt(np.pi) * d


def culvert(dt: type, kind: str, dims: list[Num], *a: Num) -> Num:
    """Mirror of culvert::culvert_full_flow_loss (6 args) or the headwater (8 args)."""
    q, length, n, ke, k, g = a[:6]
    ar, p = barrel(dt, kind, dims)
    c = np.cbrt(ar / p)
    v = q / ar
    fric = (g + g) * (n * n) * length / (k * k * (c * c * c * c))
    loss = (dt(1) + ke + fric) * (v * v) / (g + g)
    if len(a) == 6:
        return loss
    return a[6] + loss - length * a[7]
