"""The oracle of ricemath-fluid-channel: routes O, S and X of every function.

Route O: the closed form of each relation in mpmath at 100 digits: the geometry of the section
in its usual form (the circular segment from its half angle `acos(1 - 2 y / D)`), and for an
inverse problem the root of the defining equation by `mpmath.findroot` (anderson) in a bracket
that this module finds.
Route S: an independent calculation in mpmath: the geometry of a straight-sided section from the
polygon (shoelace) sums of its wetted outline, the circular segment from the antiderivative of
the strip width `2 sqrt(eta (D - eta))` (asin and atan2 forms); the derived quantities in a
rearranged form from that geometry; for an inverse problem `mpmath.findroot` (secant) of the
defining equation with that geometry, so the root of route O must solve it; the weir forms in
exp/log form at 120 digits.
Route X: numpy or scipy float64 of the textbook form (scipy brentq for an inverse problem): a
coarse check. No other open-channel package is installed; nothing was downloaded.

The decision points of a branch use the constants rounded to the type of the fixture file
(`CFG["round"]`), as the crate compares with `T::from_f64(constant)`.
"""

import itertools
from collections.abc import Callable

import mpmath as mp
import numpy as np
from scipy import optimize

mp.mp.dps = 100
CFG: dict[str, Callable[[float], float]] = {"round": float}
Geo = tuple[mp.mpf, mp.mpf, mp.mpf, mp.mpf]
Sec = tuple[str, list[mp.mpf]]
NEAR = mp.mpf("1e-4")


class NoValueError(Exception):
    """The inputs are valid, but no value exists."""


class NearBoundaryError(Exception):
    """A derived quantity is within 1e-4 of a branch boundary: the row is not written."""


class InvalidInputError(Exception):
    """An input is outside its domain."""

    def __init__(self, name: str) -> None:
        """Keep the argument name."""
        super().__init__(name)
        self.name = name


class OutOfRangeError(Exception):
    """A valid input is outside the range of the method."""

    def __init__(self, name: str) -> None:
        """Keep the argument name."""
        super().__init__(name)
        self.name = name


def near(v: mp.mpf, boundary: mp.mpf) -> None:
    """Raise NearBoundaryError when v is within 1e-4 relative of the boundary."""
    if abs(v - boundary) <= NEAR * abs(boundary):
        raise NearBoundaryError


def rnd(v: float) -> mp.mpf:
    """Return v rounded to the type of the fixture file, as mpf."""
    return mp.mpf(CFG["round"](v))


# ---- sections ---------------------------------------------------------------------------------

DIMS = {
    "rect": ["width"],
    "trap": ["bottom_width", "side_slope"],
    "tri": ["side_slope"],
    "circ": ["diameter"],
    "box": ["span", "rise"],
}
DIM_RULE = {
    "width": "gt0",
    "bottom_width": "gt0",
    "side_slope_trap": "ge0",
    "side_slope_tri": "gt0",
    "diameter": "gt0",
    "span": "gt0",
    "rise": "gt0",
}


def split(variant: str) -> tuple[str, list[float], int | None]:
    """Return the kind, the dimensions (float64) and the steps (after `@`) of a variant."""
    body, _, steps = variant.partition("@")
    parts = body.split("/")
    return parts[0], [float(p) for p in parts[1:]], int(steps) if steps else None


def section(variant: str) -> Sec:
    """Return the checked section of a variant, its dimensions rounded to the type."""
    kind, dims, _ = split(variant)
    out = []
    for name, v in zip(DIMS[kind], dims, strict=True):
        key = f"{name}_{kind}" if name == "side_slope" else name
        ok = np.isfinite(v) and (v >= 0 if DIM_RULE[key] == "ge0" else v > 0)
        if not ok:
            raise InvalidInputError(name)
        out.append(rnd(v))
    return kind, out


def check_depth(sec: Sec, y: mp.mpf) -> None:
    """Raise InvalidInputError('depth') above the diameter of a circular section."""
    if sec[0] == "circ" and y > sec[1][0]:
        name = "depth"
        raise InvalidInputError(name)


def geo_o(sec: Sec, y: mp.mpf) -> Geo:
    """Route O: area, wetted perimeter, top width and first moment about the surface."""
    kind, d = sec
    check_depth(sec, y)
    if kind == "rect":
        b = d[0]
        return b * y, b + 2 * y, b, b * y * y / 2
    if kind == "trap":
        b, z = d
        return (
            (b + z * y) * y,
            b + 2 * y * mp.sqrt(1 + z * z),
            b + 2 * z * y,
            y * y * (3 * b + 2 * z * y) / 6,
        )
    if kind == "tri":
        z = d[0]
        return z * y * y, 2 * y * mp.sqrt(1 + z * z), 2 * z * y, z * y**3 / 3
    dd = d[0]
    r = dd / 2
    c = 1 - 2 * y / dd
    phi = mp.acos(c)
    s = mp.sqrt((1 - c) * (1 + c))
    g = phi - s * c
    return r * r * g, dd * phi, dd * s, r**3 * (mp.mpf(2) / 3 * s**3 - c * g)


def polygon(pts: list[tuple[mp.mpf, mp.mpf]], y: mp.mpf) -> Geo:
    """Route S of a straight-sided section: shoelace sums over the wetted outline.

    `pts` runs along the wetted boundary from the left water edge to the right water edge;
    the free surface closes the polygon.
    """
    ring = [*pts, pts[0]]
    area = mp.mpf(0)
    mom = mp.mpf(0)
    for (x0, e0), (x1, e1) in itertools.pairwise(ring):
        cross = x0 * e1 - x1 * e0
        area += cross / 2
        mom += cross * (e0 + e1) / 6
    perim = sum(
        (mp.hypot(x1 - x0, e1 - e0) for (x0, e0), (x1, e1) in itertools.pairwise(pts)), mp.mpf(0)
    )
    top = abs(pts[-1][0] - pts[0][0])
    area, mom = abs(area), abs(mom)
    return area, perim, top, y * area - mom


def geo_s(sec: Sec, y: mp.mpf) -> Geo:
    """Route S: the geometry from the polygon sums or the strip antiderivative."""
    kind, d = sec
    check_depth(sec, y)
    if kind == "rect":
        b = d[0]
        return polygon([(mp.mpf(0), y), (mp.mpf(0), mp.mpf(0)), (b, mp.mpf(0)), (b, y)], y)
    if kind == "trap":
        b, z = d
        return polygon([(-z * y, y), (mp.mpf(0), mp.mpf(0)), (b, mp.mpf(0)), (b + z * y, y)], y)
    if kind == "tri":
        z = d[0]
        return polygon([(-z * y, y), (mp.mpf(0), mp.mpf(0)), (z * y, y)], y)
    dd = d[0]
    w = y * (dd - y)
    top = 2 * mp.sqrt(w)
    area = (2 * y - dd) / 2 * mp.sqrt(w) + dd * dd / 4 * (mp.asin((2 * y - dd) / dd) + mp.pi / 2)
    mom = area * (y - dd / 2) + mp.mpf(2) / 3 * w * mp.sqrt(w)
    return area, dd * mp.atan2(top, dd - 2 * y), top, mom


def barrel(sec: Sec, route: str) -> tuple[mp.mpf, mp.mpf]:
    """Return the area and the wetted perimeter of a full culvert barrel."""
    kind, d = sec
    if kind == "box":
        if route == "o":
            return d[0] * d[1], 2 * (d[0] + d[1])
        return polygon(
            [(mp.mpf(0), d[1]), (mp.mpf(0), mp.mpf(0)), (d[0], mp.mpf(0)), (d[0], d[1])], d[1]
        )[0], 2 * d[0] + 2 * d[1]
    geo = geo_o if route == "o" else geo_s
    a, p, _, _ = geo(sec, d[0])
    return a, p


# ---- derived quantities, generic in the geometry route ----------------------------------------

GeoFn = Callable[[Sec, mp.mpf], Geo]


def fr2(geo: GeoFn, sec: Sec, y: mp.mpf, q: mp.mpf, g: mp.mpf) -> mp.mpf:
    """Return the square of the Froude number, Q^2 T / (g A^3)."""
    a, _, t, _ = geo(sec, y)
    return q * q * t / (g * a**3)


def energy(geo: GeoFn, sec: Sec, y: mp.mpf, q: mp.mpf, g: mp.mpf) -> mp.mpf:
    """Return the specific energy y + Q^2 / (2 g A^2)."""
    a = geo(sec, y)[0]
    return y + q * q / (2 * g * a * a)


def force(geo: GeoFn, sec: Sec, y: mp.mpf, q: mp.mpf, g: mp.mpf) -> mp.mpf:
    """Return the specific force Q^2 / (g A) + A ybar."""
    a, _, _, m1 = geo(sec, y)
    return q * q / (g * a) + m1


def conveyance(geo: GeoFn, sec: Sec, y: mp.mpf, law: str) -> mp.mpf:
    """Return A R^(2/3) (Manning) or A R^(1/2) (Chezy)."""
    a, p, _, _ = geo(sec, y)
    return a * (a / p) ** (mp.mpf(2) / 3 if law == "manning" else mp.mpf(1) / 2)


def sf(geo: GeoFn, sec: Sec, y: mp.mpf, *a: mp.mpf) -> mp.mpf:
    """Return the Manning friction slope (n Q / (k A R^(2/3)))^2; a = (Q, n, k)."""
    q, n, k = a
    return (n * q / (k * conveyance(geo, sec, y, "manning"))) ** 2


# ---- roots ------------------------------------------------------------------------------------


def root(f: Callable[[mp.mpf], mp.mpf], lo: mp.mpf, hi: mp.mpf) -> mp.mpf:
    """Return the root of f in [lo, hi] (a sign change) by bisection and findroot."""
    flo, fhi = f(lo), f(hi)
    if flo == 0:
        return lo
    if fhi == 0:
        return hi
    if (flo > 0) == (fhi > 0):
        msg = f"no sign change in [{lo}, {hi}]"
        raise SystemExit(msg)
    for _ in range(60):
        mid = (lo + hi) / 2
        fm = f(mid)
        if (fm > 0) == (flo > 0):
            lo, flo = mid, fm
        else:
            hi = mid
    return mp.findroot(f, (lo, hi), solver="anderson")


def polish(f: Callable[[mp.mpf], mp.mpf], x: mp.mpf) -> mp.mpf:
    """Route S of a root: the secant method on f from the root of route O."""
    return mp.findroot(f, (x, x * (1 + mp.mpf(10) ** -40)), solver="secant")


def bracket_down(f: Callable[[mp.mpf], mp.mpf], hi: mp.mpf) -> mp.mpf:
    """Return lo < hi with f(lo) of the other sign than f(hi) (halving)."""
    lo = hi / 2
    while (f(lo) > 0) == (f(hi) > 0):
        lo /= 2
    return lo


def bracket_up(f: Callable[[mp.mpf], mp.mpf], lo: mp.mpf) -> mp.mpf:
    """Return hi > lo with f(hi) of the other sign than f(lo) (doubling)."""
    hi = lo * 2
    while (f(hi) > 0) == (f(lo) > 0):
        hi *= 2
    return hi


def critical(geo: GeoFn, sec: Sec, q: mp.mpf, g: mp.mpf) -> mp.mpf:
    """Return the critical depth: Q^2 T = g A^3 (log form, falling in y)."""

    def f(y: mp.mpf) -> mp.mpf:
        return mp.log(fr2(geo, sec, y, q, g))

    if sec[0] == "circ":
        hi = sec[1][0]
        return root(
            lambda y: f(y) if y < hi else mp.mpf(-1),
            bracket_down(lambda y: f(y) if y < hi else mp.mpf(-1), hi),
            hi,
        )
    if sec[0] == "rect":
        return (q * q / (g * sec[1][0] ** 2)) ** (mp.mpf(1) / 3)
    if sec[0] == "tri":
        return (2 * q * q / (g * sec[1][0] ** 2)) ** (mp.mpf(1) / 5)
    y0 = mp.mpf(1)
    if f(y0) > 0:
        return root(f, y0, bracket_up(f, y0))
    return root(f, bracket_down(f, y0), y0)


def critical_s(sec: Sec, q: mp.mpf, g: mp.mpf, yc: mp.mpf) -> mp.mpf:
    """Route S of the critical depth: secant on Q^2 T / (g A^3) - 1 with the S geometry."""
    if sec[0] == "circ" and yc >= sec[1][0] * (1 - mp.mpf(10) ** -30):
        return yc
    return polish(lambda y: fr2(geo_s, sec, y, q, g) - 1, yc)


def dscale(f: Callable[[mp.mpf], mp.mpf], y: mp.mpf, size: mp.mpf) -> mp.mpf:
    """Return |y| + size / |f'(y)|: the scale of a root of f(y) = target (size ~ |target|)."""
    slope = abs(mp.diff(f, y))
    return abs(y) + (size / slope if slope > 0 else mp.inf)


# ---- seed functions ---------------------------------------------------------------------------


def geometry_field(field: str, route: str, variant: str, y: mp.mpf) -> mp.mpf:
    """Return one geometric quantity of route O or S."""
    sec = section(variant)
    a, p, t, m1 = (geo_o if route == "o" else geo_s)(sec, y)
    return {
        "flow_area": a,
        "wetted_perimeter": p,
        "top_width": t,
        "hydraulic_radius": a / p,
        "centroid_depth": m1 / a,
    }[field]


def geometry_x(field: str, variant: str, y: float) -> float | None:
    """Route X: numpy float64 of the textbook geometry."""
    kind, d, _ = split(variant)
    if kind == "circ":
        dd = d[0]
        th = 2 * np.arccos(1 - 2 * y / dd)
        a = dd * dd / 8 * (th - np.sin(th))
        p, t = dd * th / 2, dd * np.sin(th / 2)
        m1 = a * (y - dd / 2) + t**3 / 12
    else:
        b = d[0] if kind != "tri" else 0.0
        z = 0.0 if kind == "rect" else d[-1]
        a = (b + z * y) * y
        p, t = b + 2 * y * np.sqrt(1 + z * z), b + 2 * z * y
        m1 = y * y * (3 * b + 2 * z * y) / 6
    return float(
        {
            "flow_area": a,
            "wetted_perimeter": p,
            "top_width": t,
            "hydraulic_radius": a / p,
            "centroid_depth": m1 / a,
        }[field]
    )


def froude(route: str, variant: str, *a: mp.mpf) -> mp.mpf:
    """Return the Froude number; a = (depth, discharge, g)."""
    y, q, g = a
    sec = section(variant)
    if route == "o":
        ar, _, t, _ = geo_o(sec, y)
        return q / ar / mp.sqrt(g * ar / t) if t > 0 else mp.mpf(0)
    return mp.sqrt(fr2(geo_s, sec, y, q, g))


def critical_depth(route: str, variant: str, *a: mp.mpf) -> mp.mpf:
    """Return the critical depth; a = (discharge, g)."""
    q, g = a
    sec = section(variant)
    yc = critical(geo_o, sec, q, g)
    return yc if route == "o" else critical_s(sec, q, g, yc)


def critical_scale(variant: str, *a: mp.mpf) -> mp.mpf:
    """Return the scale of the critical depth (its condition)."""
    q, g = a
    sec = section(variant)
    yc = critical(geo_o, sec, q, g)
    return dscale(lambda y: fr2(geo_o, sec, y, q, g), yc, mp.mpf(1))


def x_textbook_fr2(variant: str, y: float, q: float, g: float) -> float:
    """Return Q^2 T / (g A^3) of the textbook geometry (float64)."""
    a = geometry_x("flow_area", variant, y)
    t = geometry_x("top_width", variant, y)
    if a is None or t is None:
        return float("nan")
    return q * q * t / (g * a**3)


def critical_x(variant: str, q: float, g: float) -> float | None:
    """Route X of the critical depth: scipy brentq on the textbook form."""
    kind, d, _ = split(variant)
    hi = d[0] * (1 - 1e-15) if kind == "circ" else 1e6

    def f(y: float) -> float:
        return float(np.log(x_textbook_fr2(variant, y, q, g)))

    try:
        return float(
            optimize.brentq(
                f,
                1e-300 if kind != "circ" else d[0] * 1e-14,
                hi,
                xtol=1e-300,
                rtol=4e-16,
                maxiter=500,
            )
        )
    except ValueError:
        return None


# ---- row functions: uniform and normal flow ---------------------------------------------------

RATIO: dict[str, mp.mpf] = {}


def max_ratio(law: str) -> mp.mpf:
    """Return the depth ratio y / D of the largest discharge of a circular section."""
    if law not in RATIO:
        a, b = (5, 2) if law == "manning" else (3, 1)
        th = mp.findroot(lambda t: a * t * (1 - mp.cos(t)) - b * (t - mp.sin(t)), mp.mpf("5.3"))
        RATIO[law] = (1 - mp.cos(th / 2)) / 2
    return RATIO[law]


def uniform_q(route: str, law: str, variant: str, *a: mp.mpf) -> mp.mpf:
    """Return the Manning or Chezy discharge; a = (depth, n, slope, k) or (depth, c, slope)."""
    sec = section(variant)
    geo = geo_o if route == "o" else geo_s
    if law == "manning":
        y, n, s, k = a
        return k / n * conveyance(geo, sec, y, law) * mp.sqrt(s)
    y, c, s = a
    ar, p, _, _ = geo(sec, y)
    return c * ar * mp.sqrt(ar / p * s)


def normal(route: str, law: str, variant: str, *a: mp.mpf) -> mp.mpf:
    """Return the normal depth; a = (Q, n, slope, k) (Manning) or (Q, c, slope) (Chezy)."""
    sec = section(variant)
    if law == "manning":
        q, n, s, k = a
        target = q * n / (k * mp.sqrt(s))
    else:
        q, c, s = a
        target = q / (c * mp.sqrt(s))

    def f(y: mp.mpf) -> mp.mpf:
        return mp.log(conveyance(geo_o, sec, y, law) / target)

    if sec[0] == "circ":
        ym = max_ratio(law) * sec[1][0]
        kmax = conveyance(geo_o, sec, ym, law)
        near(target, kmax)
        if target > kmax:
            raise NoValueError
        yn = root(f, bracket_down(f, ym), ym)
    else:
        y0 = mp.mpf(1)
        yn = root(f, y0, bracket_up(f, y0)) if f(y0) < 0 else root(f, bracket_down(f, y0), y0)
    if route == "o":
        return yn
    return polish(lambda y: conveyance(geo_s, sec, y, law) / target - 1, yn)


def normal_scale(law: str, variant: str, *a: mp.mpf) -> mp.mpf:
    """Return the scale of the normal depth (its condition)."""
    sec = section(variant)
    yn = normal("o", law, variant, *a)
    return dscale(lambda y: mp.log(conveyance(geo_o, sec, y, law)), yn, mp.mpf(1))


def critical_slope(route: str, variant: str, *a: mp.mpf) -> mp.mpf:
    """Return the critical slope; a = (Q, n, k, g)."""
    q, n, k, g = a
    sec = section(variant)
    yc = critical_depth(route, variant, q, g)
    return sf(geo_o if route == "o" else geo_s, sec, yc, q, n, k)


def critical_slope_scale(variant: str, *a: mp.mpf) -> mp.mpf:
    """Return the scale of the critical slope: |Sc| + |dSc/dy| * scale(yc)."""
    q, n, k, g = a
    sec = section(variant)
    yc = critical(geo_o, sec, q, g)
    sc = sf(geo_o, sec, yc, q, n, k)
    d = abs(mp.diff(lambda y: sf(geo_o, sec, y, q, n, k), yc))
    return sc + d * critical_scale(variant, q, g)


# ---- row functions: energy and momentum -------------------------------------------------------


def other_depth(route: str, kind: str, variant: str, *a: mp.mpf) -> mp.mpf:
    """Return the alternate (kind 'energy') or sequent ('force') depth; a = (y, Q, g)."""
    y1, q, g = a
    sec = section(variant)
    fn = energy if kind == "energy" else force
    yc = critical(geo_o, sec, q, g)
    near(y1, yc)
    h1 = fn(geo_o, sec, y1, q, g)

    def f(y: mp.mpf) -> mp.mpf:
        return fn(geo_o, sec, y, q, g) / h1 - 1

    if y1 > yc:
        y2 = root(f, bracket_down(f, yc), yc)
    elif sec[0] == "circ":
        top = fn(geo_o, sec, sec[1][0], q, g)
        near(top, h1)
        if top < h1:
            raise NoValueError
        y2 = root(f, yc, sec[1][0])
    else:
        y2 = root(f, yc, bracket_up(f, yc))
    if route == "o":
        return y2
    return polish(lambda y: fn(geo_s, sec, y, q, g) / fn(geo_s, sec, y1, q, g) - 1, y2)


def other_scale(kind: str, variant: str, *a: mp.mpf) -> mp.mpf:
    """Return the scale of the alternate or sequent depth (its condition)."""
    y1, q, g = a
    sec = section(variant)
    fn = energy if kind == "energy" else force
    y2 = other_depth("o", kind, variant, *a)
    return dscale(lambda y: fn(geo_o, sec, y, q, g), y2, fn(geo_o, sec, y1, q, g))


def head_loss(route: str, variant: str, *a: mp.mpf) -> mp.mpf:
    """Return the energy loss of the jump between y1 and its sequent depth; a = (y, Q, g)."""
    y1, q, g = a
    sec = section(variant)
    geo = geo_o if route == "o" else geo_s
    y2 = other_depth(route, "force", variant, *a)
    if route == "s" and sec[0] == "rect":
        lo, hi = min(y1, y2), max(y1, y2)
        return (hi - lo) ** 3 / (4 * lo * hi)
    return abs(energy(geo, sec, y1, q, g) - energy(geo, sec, y2, q, g))


def head_loss_scale(variant: str, *a: mp.mpf) -> mp.mpf:
    """Return the scale of the jump loss: |o| + E1 + E2 + |E2'| scale(y2)."""
    y1, q, g = a
    sec = section(variant)
    y2 = other_depth("o", "force", variant, *a)
    e1, e2 = energy(geo_o, sec, y1, q, g), energy(geo_o, sec, y2, q, g)
    d = abs(mp.diff(lambda y: energy(geo_o, sec, y, q, g), y2))
    return abs(e1 - e2) + e1 + e2 + d * other_scale("force", variant, *a)


# ---- row functions: gradually varied flow -----------------------------------------------------


def gvf_slope(route: str, variant: str, *a: mp.mpf) -> mp.mpf:
    """Return dy/dx = (S0 - Sf) / (1 - Fr^2); a = (y, Q, n, S0, k, g)."""
    y, q, n, s0, k, g = a
    sec = section(variant)
    geo = geo_o if route == "o" else geo_s
    f2 = fr2(geo, sec, y, q, g)
    near(f2, mp.mpf(1))
    den = 1 - f2
    return (s0 - sf(geo, sec, y, q, n, k)) / den


def gvf_scale(variant: str, *a: mp.mpf) -> mp.mpf:
    """Return the scale of dy/dx: (|S0| + Sf) / |1 - Fr^2| + |o| (Fr^2 / |1 - Fr^2|)."""
    y, q, n, s0, k, g = a
    sec = section(variant)
    f2 = fr2(geo_o, sec, y, q, g)
    den = abs(1 - f2)
    o = abs(gvf_slope("o", variant, *a))
    return (abs(s0) + sf(geo_o, sec, y, q, n, k)) / den + o * (1 + f2 / den)


def direct_terms(geo: GeoFn, variant: str, *a: mp.mpf) -> list[tuple[mp.mpf, mp.mpf]]:
    """Return (dE, S0 - Sf_avg) of each step of the direct step method."""
    q, n, s0, k, g, ys, ye = a
    sec = section(variant)
    steps = split(variant)[2]
    if not steps:
        name = "steps"
        raise InvalidInputError(name)
    out = []
    for i in range(steps):
        y0 = ys + (ye - ys) * (mp.mpf(i) / steps)
        y1 = ys + (ye - ys) * (mp.mpf(i + 1) / steps)
        de = energy(geo, sec, y1, q, g) - energy(geo, sec, y0, q, g)
        den = s0 - (sf(geo, sec, y0, q, n, k) + sf(geo, sec, y1, q, n, k)) / 2
        if den == 0:
            raise NoValueError
        out.append((de, den))
    return out


def direct_step(route: str, variant: str, *a: mp.mpf) -> mp.mpf:
    """Return the length of the direct step profile; a = (Q, n, S0, k, g, y_start, y_end)."""
    return sum(
        (de / den for de, den in direct_terms(geo_o if route == "o" else geo_s, variant, *a)),
        mp.mpf(0),
    )


def direct_step_scale(variant: str, *a: mp.mpf) -> mp.mpf:
    """Return the scale of the direct step length: the sum of (E_i + E_i+1) / |den_i|."""
    q, _, _, _, g, ys, ye = a
    sec = section(variant)
    e_big = energy(geo_o, sec, ys, q, g) + energy(geo_o, sec, ye, q, g)
    return sum((e_big / abs(den) for _, den in direct_terms(geo_o, variant, *a)), mp.mpf(0))


def step_parts(variant: str, *a: mp.mpf) -> tuple[Callable[[mp.mpf], mp.mpf], mp.mpf, mp.mpf, bool]:
    """Return F(y) = E(y) - dx Sf(y) / 2, the right side, yc and the subcritical flag."""
    q, n, s0, k, g, y1, dx = a
    sec = section(variant)
    yc = critical(geo_o, sec, q, g)
    near(y1, yc)
    sub = y1 > yc
    if sub != (dx > 0):
        name = "dx"
        raise OutOfRangeError(name)
    rhs = energy(geo_o, sec, y1, q, g) + dx * sf(geo_o, sec, y1, q, n, k) / 2 - s0 * dx

    def f(y: mp.mpf) -> mp.mpf:
        return energy(geo_o, sec, y, q, g) - dx * sf(geo_o, sec, y, q, n, k) / 2

    return f, rhs, yc, sub


def standard_step(route: str, variant: str, *a: mp.mpf) -> mp.mpf:
    """Return the depth of the standard step; a = (Q, n, S0, k, g, y, dx)."""
    sec = section(variant)
    f, rhs, yc, sub = step_parts(variant, *a)
    fc = f(yc)
    near(fc, rhs)
    if fc > rhs:
        raise NoValueError

    def h(y: mp.mpf) -> mp.mpf:
        return f(y) / rhs - 1

    if not sub:
        y2 = root(h, bracket_down(h, yc), yc)
    elif sec[0] == "circ":
        top = f(sec[1][0])
        near(top, rhs)
        if top < rhs:
            raise NoValueError
        y2 = root(h, yc, sec[1][0])
    else:
        y2 = root(h, yc, bracket_up(h, yc))
    if route == "o":
        return y2
    q, n, s0, k, g, y1, dx = a
    rs = energy(geo_s, sec, y1, q, g) + dx * sf(geo_s, sec, y1, q, n, k) / 2 - s0 * dx
    return polish(
        lambda y: (energy(geo_s, sec, y, q, g) - dx * sf(geo_s, sec, y, q, n, k) / 2) / rs - 1, y2
    )


def standard_step_scale(variant: str, *a: mp.mpf) -> mp.mpf:
    """Return the scale of the standard step depth (its condition)."""
    q, n, s0, k, g, y1, dx = a
    sec = section(variant)
    f, _, _, _ = step_parts(variant, *a)
    y2 = standard_step("o", variant, *a)
    size = (
        energy(geo_o, sec, y1, q, g)
        + abs(dx) * sf(geo_o, sec, y1, q, n, k)
        + abs(s0 * dx)
        + abs(f(y2))
    )
    return dscale(f, y2, size)


# ---- row functions: weirs and culverts --------------------------------------------------------

TWO_THIRDS = mp.mpf(2) / 3


def weir(route: str, kind: str, *a: mp.mpf) -> mp.mpf:
    """Return a weir discharge; a = (width or angle, head, cd, g)."""
    w, h, cd, g = a
    if h == 0:
        return mp.mpf(0)
    if route == "s":
        with mp.workdps(120):
            lg = mp.log
            if kind == "rect":
                v = lg(cd) + lg(TWO_THIRDS) + lg(2 * g) / 2 + lg(w) + lg(h) * 3 / 2
            elif kind == "vnotch":
                v = lg(cd) + lg(mp.mpf(8) / 15) + lg(2 * g) / 2 + lg(mp.tan(w / 2)) + lg(h) * 5 / 2
            else:
                v = lg(cd) + lg(w) + lg(g) / 2 + lg(TWO_THIRDS * h) * 3 / 2
            return +mp.exp(v)
    if kind == "rect":
        return cd * TWO_THIRDS * mp.sqrt(2 * g) * w * h**1.5
    if kind == "vnotch":
        return cd * mp.mpf(8) / 15 * mp.sqrt(2 * g) * mp.tan(w / 2) * h**2.5
    return cd * w * mp.sqrt(g) * (TWO_THIRDS * h) ** 1.5


def weir_head(route: str, *a: mp.mpf) -> mp.mpf:
    """Return the head of a sharp-crested rectangular weir; a = (width, Q, cd, g)."""
    b, q, cd, g = a
    h = (3 * q / (2 * cd * b * mp.sqrt(2 * g))) ** TWO_THIRDS
    if route == "o" or q == 0:
        return h
    return polish(lambda x: weir("s", "rect", b, x, cd, g) / q - 1, h)


def culvert(route: str, variant: str, *a: mp.mpf) -> mp.mpf:
    """Return the full-flow loss (6 args) or the outlet-control headwater (8 args)."""
    sec = section(variant)
    q, length, n, ke, k, g = a[:6]
    ar, p = barrel(sec, route)
    r = ar / p
    v = q / ar
    if route == "o":
        loss = (1 + ke + 2 * g * n * n * length / (k * k * r ** (mp.mpf(4) / 3))) * v * v / (2 * g)
    else:
        hf = length * (n * q / (k * ar * r**TWO_THIRDS)) ** 2
        loss = (1 + ke) * v * v / (2 * g) + hf
    if len(a) == 6:
        return loss
    ho, s = a[6:]
    return ho + loss - length * s


def culvert_scale(variant: str, *a: mp.mpf) -> mp.mpf:
    """Return the scale of the headwater: |ho| + loss + |L S| (+ |o|)."""
    o = culvert("o", variant, *a)
    if len(a) == 6:
        return abs(o)
    loss = culvert("o", variant, *a[:6])
    return abs(o) + abs(a[6]) + loss + abs(a[1] * a[7])
