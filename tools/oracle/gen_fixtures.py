"""Write the fixtures of ricemath-fluid-channel and their MANIFEST.

Run from the repository root with the oracle Python (mpmath, numpy, scipy):

    nice -n 10 <python> -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD

Writes tests/fixtures/values.tsv, tests/fixtures/values_f32.tsv and tests/fixtures/MANIFEST.
Stops (exit 1) when routes O and S differ, when the float mirror of a stated method gives no
finite value where the oracle has a finite value, or when a row cannot be computed.
"""

import argparse
import hashlib
import importlib.util
import itertools
import math
import pathlib
import platform
from collections.abc import Callable
from dataclasses import dataclass, field
from types import ModuleType

import mpmath as mp
import numpy as np
import scipy
from scipy import optimize

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parent.parent
FIX = ROOT / "tests" / "fixtures"
VERSION = "1.0"


def load(name: str) -> ModuleType:
    """Load a sibling module of this script (python -I does not add the script folder)."""
    spec = importlib.util.spec_from_file_location(name, HERE / f"{name}.py")
    if spec is None or spec.loader is None:
        msg = f"cannot load {name}"
        raise SystemExit(msg)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


F = load("formulas")
M = load("mirror")

S_TOL = mp.mpf(10) ** -45
K_FLOOR = 16
K_SOLVER = 64
NARGS = 8
COLUMNS = [
    "function",
    "variant",
    *[f"a{i}" for i in range(1, NARGS + 1)],
    "error",
    "o",
    "o_dec",
    "scale",
    "k",
    "x",
    "mono",
]
NAN, INF = float("nan"), float("inf")
BAD = {
    "finite": [NAN, INF, -INF],
    "ge0": [-1.0, NAN, INF],
    "gt0": [0.0, -1.0, NAN, INF],
    "nz": [0.0, NAN, INF],
    "angle": [0.0, -1.0, math.pi, 4.0, NAN],
}
G0 = 9.80665
SEC_MAIN = ["rect/3", "trap/2/1.5", "tri/0.75", "circ/1.2"]
SEC_GEO = [*SEC_MAIN, "trap/4/1e-6", "circ/0.05"]
SEC_BAD = [
    "rect/0",
    "rect/-1",
    "rect/nan",
    "rect/inf",
    "trap/0/1",
    "trap/2/-1",
    "trap/2/nan",
    "tri/0",
    "tri/-2",
    "circ/0",
    "circ/nan",
]
BARRELS = ["circ/1.2", "box/2/1.5"]
DEPTH_OPEN = [1e-9, 1e-4, 0.01, 0.3, 1.0, 2.5, 10.0, 1e3]
CIRC_FRAC = [
    1e-12,
    1e-8,
    1e-4,
    0.01,
    0.1,
    0.2298,
    0.23,
    0.3,
    0.5,
    0.7,
    0.9,
    0.938,
    0.99,
    0.999999,
    1.0,
]
Q_GRID = [1e-6, 1e-3, 0.1, 1.0, 10.0, 100.0, 1e4]
MULT = [0.2, 0.5, 0.9, 1.1, 2.0, 5.0]

Num = np.floating
Val = mp.mpf | None


@dataclass
class Fn:
    """The definition of one public function of the plan."""

    args: list[str]
    rules: list[str]
    o: Callable[..., mp.mpf]
    s: Callable[..., Val] | None
    x: Callable[..., float | None] | None
    m: Callable[..., Num | None]
    scale: Callable[..., mp.mpf] | None = None
    sectioned: bool = True


def dims_of(dt: type, variant: str) -> tuple[str, list[Num], int | None]:
    """Return the kind, the dimensions in the type and the steps of a variant."""
    kind, dims, steps = F.split(variant)
    return kind, [dt(v) for v in dims], steps


def sec_m(fn: Callable[..., Num | None]) -> Callable[..., Num | None]:
    """Wrap a mirror of a sectioned function: (dt, variant, *args)."""

    def m(dt: type, variant: str, *a: Num) -> Num | None:
        kind, dims, _ = dims_of(dt, variant)
        return fn(dt, kind, dims, *a)

    return m


def geo_fn(name: str) -> Fn:
    """Return the definition of a geometric function."""
    return Fn(
        ["depth"],
        ["gt0"],
        lambda v, y: F.geometry_field(name, "o", v, y),
        lambda v, y: F.geometry_field(name, "s", v, y),
        lambda v, y: F.geometry_x(name, v, y),
        sec_m(M.field(name)),
    )


def x_q(v: str, *a: float) -> float | None:
    """Route X of the Manning discharge: numpy float64 of the textbook form."""
    y, n, s, k = a
    ar, p = F.geometry_x("flow_area", v, y), F.geometry_x("wetted_perimeter", v, y)
    return k / n * ar * (ar / p) ** (2 / 3) * math.sqrt(s)


def x_root(f: Callable[[float], float], lo: float, hi: float) -> float | None:
    """Route X of a root: scipy brentq, or None without a sign change."""
    try:
        return float(optimize.brentq(f, lo, hi, xtol=1e-300, rtol=4e-16, maxiter=500))
    except (ValueError, ZeroDivisionError, OverflowError):
        return None


def x_energy(v: str, y: float, q: float, g: float) -> float:
    """Return the textbook specific energy in float64."""
    a = F.geometry_x("flow_area", v, y)
    return y + q * q / (2 * g * a * a)


def x_force(v: str, y: float, q: float, g: float) -> float:
    """Return the textbook specific force in float64."""
    a = F.geometry_x("flow_area", v, y)
    return q * q / (g * a) + a * F.geometry_x("centroid_depth", v, y)


def x_other(kind: str, v: str, *a: float) -> float | None:
    """Route X of the alternate or sequent depth: brentq on the far side of yc."""
    y1, q, g = a
    fn = x_energy if kind == "energy" else x_force
    yc = F.critical_x(v, q, g)
    if yc is None:
        return None
    h1 = fn(v, y1, q, g)
    top = F.split(v)[1][0] * (1 - 1e-15) if v.startswith("circ") else 1e6
    lo, hi = (1e-300, yc) if y1 > yc else (yc, top)
    return x_root(lambda y: fn(v, y, q, g) - h1, lo, hi)


def x_sf(v: str, y: float, q: float, n: float, k: float) -> float:
    """Return the textbook Manning friction slope in float64."""
    ar, p = F.geometry_x("flow_area", v, y), F.geometry_x("wetted_perimeter", v, y)
    return (n * q / (k * ar * (ar / p) ** (2 / 3))) ** 2


def x_gvf(v: str, *a: float) -> float:
    """Route X of dy/dx in float64."""
    y, q, n, s0, k, g = a
    return (s0 - x_sf(v, y, q, n, k)) / (1 - F.x_textbook_fr2(v, y, q, g))


def x_direct(v: str, *a: float) -> float:
    """Route X of the direct step length in float64 (textbook geometry)."""
    q, n, s0, k, g, ys, ye = a
    steps = F.split(v)[2] or 1
    tot = 0.0
    for i in range(steps):
        y0, y1 = ys + (ye - ys) * i / steps, ys + (ye - ys) * (i + 1) / steps
        de = x_energy(v, y1, q, g) - x_energy(v, y0, q, g)
        tot += de / (s0 - (x_sf(v, y0, q, n, k) + x_sf(v, y1, q, n, k)) / 2)
    return tot


def x_normal(law: str, v: str, *a: float) -> float | None:
    """Route X of the normal depth: brentq below the depth of the largest discharge."""
    if law == "manning":
        q, n, s, k = a
        target = q * n / (k * math.sqrt(s))
        expo = 2 / 3
    else:
        q, c, s = a
        target = q / (c * math.sqrt(s))
        expo = 0.5

    def f(y: float) -> float:
        ar, p = F.geometry_x("flow_area", v, y), F.geometry_x("wetted_perimeter", v, y)
        return ar * (ar / p) ** expo - target

    hi = float(F.max_ratio(law)) * F.split(v)[1][0] if v.startswith("circ") else 1e6
    return x_root(f, 1e-300, hi)


def x_weir(kind: str, *a: float) -> float:
    """Route X of a weir discharge in float64."""
    w, h, cd, g = a
    if kind == "rect":
        return cd * 2 / 3 * math.sqrt(2 * g) * w * h**1.5
    if kind == "vnotch":
        return cd * 8 / 15 * math.sqrt(2 * g) * math.tan(w / 2) * h**2.5
    return cd * w * math.sqrt(g) * (2 * h / 3) ** 1.5


def x_culvert(v: str, *a: float) -> float:
    """Route X of the culvert functions in float64."""
    q, length, n, ke, k, g = a[:6]
    kind, d, _ = F.split(v)
    ar, p = (
        (d[0] * d[1], 2 * (d[0] + d[1]))
        if kind == "box"
        else (math.pi * d[0] ** 2 / 4, math.pi * d[0])
    )
    vel = q / ar
    loss = (1 + ke + 2 * g * n * n * length / (k * k * (ar / p) ** (4 / 3))) * vel**2 / (2 * g)
    return loss if len(a) == 6 else a[6] + loss - length * a[7]


def mp_fn(fn: Callable[..., mp.mpf], *pre: object) -> tuple[Callable[..., mp.mpf], ...]:
    """Return (o, s) of a routed oracle function fn(route, *pre, variant, *args)."""
    return (lambda v, *a: fn("o", *pre, v, *a), lambda v, *a: fn("s", *pre, v, *a))


def build() -> dict[str, Fn]:
    """Return the definitions of all functions of the plan."""
    yqg = (["depth", "discharge", "g"], ["gt0", "ge0", "gt0"])
    yqg_inv = (["depth", "discharge", "g"], ["gt0", "gt0", "gt0"])
    funcs = {
        name: geo_fn(name)
        for name in [
            "flow_area",
            "wetted_perimeter",
            "top_width",
            "hydraulic_radius",
            "centroid_depth",
        ]
    }
    funcs["froude_number"] = Fn(*yqg, *mp_fn(F.froude), None, sec_m(M.froude))
    funcs["critical_depth"] = Fn(
        ["discharge", "g"],
        ["gt0", "gt0"],
        *mp_fn(F.critical_depth),
        F.critical_x,
        sec_m(M.critical_depth),
        scale=F.critical_scale,
    )
    funcs["manning_discharge"] = Fn(
        ["depth", "n", "slope", "k"],
        ["gt0", "gt0", "ge0", "gt0"],
        *mp_fn(F.uniform_q, "manning"),
        x_q,
        sec_m(M.manning),
    )
    funcs["chezy_discharge"] = Fn(
        ["depth", "c", "slope"],
        ["gt0", "gt0", "ge0"],
        *mp_fn(F.uniform_q, "chezy"),
        None,
        sec_m(M.chezy),
    )
    funcs["critical_slope"] = Fn(
        ["discharge", "n", "k", "g"],
        ["gt0"] * 4,
        *mp_fn(F.critical_slope),
        None,
        lambda *_: None,
        scale=F.critical_slope_scale,
    )
    funcs["normal_depth"] = Fn(
        ["discharge", "n", "slope", "k"],
        ["gt0"] * 4,
        *mp_fn(F.normal, "manning"),
        lambda v, *a: x_normal("manning", v, *a),
        lambda *_: None,
        scale=lambda v, *a: F.normal_scale("manning", v, *a),
    )
    funcs["chezy_normal_depth"] = Fn(
        ["discharge", "c", "slope"],
        ["gt0"] * 3,
        *mp_fn(F.normal, "chezy"),
        lambda v, *a: x_normal("chezy", v, *a),
        lambda *_: None,
        scale=lambda v, *a: F.normal_scale("chezy", v, *a),
    )
    funcs["specific_energy"] = Fn(
        *yqg,
        *mp_fn(lambda r, v, *a: F.energy(F.geo_o if r == "o" else F.geo_s, F.section(v), *a)),
        x_energy,
        sec_m(M.energy),
    )
    funcs["alternate_depth"] = Fn(
        *yqg_inv,
        *mp_fn(F.other_depth, "energy"),
        lambda v, *a: x_other("energy", v, *a),
        lambda *_: None,
        scale=lambda v, *a: F.other_scale("energy", v, *a),
    )
    funcs["specific_force"] = Fn(
        *yqg,
        *mp_fn(lambda r, v, *a: F.force(F.geo_o if r == "o" else F.geo_s, F.section(v), *a)),
        x_force,
        sec_m(M.force),
    )
    funcs["sequent_depth"] = Fn(
        *yqg_inv,
        *mp_fn(F.other_depth, "force"),
        lambda v, *a: x_other("force", v, *a),
        lambda *_: None,
        scale=lambda v, *a: F.other_scale("force", v, *a),
    )
    funcs["jump_head_loss"] = Fn(
        *yqg_inv, *mp_fn(F.head_loss), None, lambda *_: None, scale=F.head_loss_scale
    )
    funcs["friction_slope"] = Fn(
        ["depth", "discharge", "n", "k"],
        ["gt0", "ge0", "gt0", "gt0"],
        *mp_fn(lambda r, v, y, *a: F.sf(F.geo_o if r == "o" else F.geo_s, F.section(v), y, *a)),
        x_sf,
        sec_m(M.friction),
    )
    funcs["gvf_slope"] = Fn(
        ["depth", "discharge", "n", "slope", "k", "g"],
        ["gt0", "ge0", "gt0", "finite", "gt0", "gt0"],
        *mp_fn(F.gvf_slope),
        x_gvf,
        sec_m(M.gvf),
        scale=F.gvf_scale,
    )
    funcs["direct_step_length"] = Fn(
        ["discharge", "n", "slope", "k", "g", "depth_start", "depth_end"],
        ["gt0", "gt0", "finite", "gt0", "gt0", "gt0", "gt0"],
        *mp_fn(F.direct_step),
        x_direct,
        lambda dt, v, *a: M.direct(dt, *dims_of(dt, v)[:2], dims_of(dt, v)[2], *a),
        scale=F.direct_step_scale,
    )
    funcs["standard_step_depth"] = Fn(
        ["discharge", "n", "slope", "k", "g", "depth", "dx"],
        ["gt0", "gt0", "finite", "gt0", "gt0", "gt0", "nz"],
        *mp_fn(F.standard_step),
        None,
        lambda *_: None,
        scale=F.standard_step_scale,
    )
    weir_args = ["width", "head", "cd", "g"]
    weir_rules = ["gt0", "ge0", "gt0", "gt0"]
    for name, kind, mfn in [
        ("rectangular_weir_discharge", "rect", M.weir_rect),
        ("v_notch_weir_discharge", "vnotch", M.weir_vnotch),
        ("broad_crested_weir_discharge", "broad", M.weir_broad),
    ]:
        args = ["angle", *weir_args[1:]] if kind == "vnotch" else weir_args
        rules = ["angle", *weir_rules[1:]] if kind == "vnotch" else weir_rules
        funcs[name] = Fn(
            args,
            rules,
            lambda _v, *a, kd=kind: F.weir("o", kd, *a),
            lambda _v, *a, kd=kind: F.weir("s", kd, *a),
            lambda _v, *a, kd=kind: x_weir(kd, *a),
            lambda dt, _v, *a, mf=mfn: mf(dt, *a),
            sectioned=False,
        )
    funcs["rectangular_weir_head"] = Fn(
        ["width", "discharge", "cd", "g"],
        weir_rules,
        lambda _v, *a: F.weir_head("o", *a),
        lambda _v, *a: F.weir_head("s", *a),
        lambda _v, b, q, cd, g: (3 * q / (2 * cd * b * math.sqrt(2 * g))) ** (2 / 3),
        lambda dt, _v, *a: M.weir_head(dt, *a),
        sectioned=False,
    )
    cul = ["discharge", "length", "n", "entrance_loss", "k", "g"]
    cul_rules = ["ge0", "ge0", "gt0", "ge0", "gt0", "gt0"]
    funcs["culvert_full_flow_loss"] = Fn(
        cul, cul_rules, *mp_fn(F.culvert), x_culvert, sec_m(M.culvert), scale=F.culvert_scale
    )
    funcs["culvert_outlet_control_headwater"] = Fn(
        [*cul, "outlet_depth", "slope"],
        [*cul_rules, "ge0", "finite"],
        *mp_fn(F.culvert),
        x_culvert,
        sec_m(M.culvert),
        scale=F.culvert_scale,
    )
    return funcs


FUNCS = build()
DEFAULTS = {
    "depth": 0.5,
    "discharge": 1.0,
    "g": G0,
    "n": 0.013,
    "slope": 1e-3,
    "k": 1.0,
    "c": 50.0,
    "depth_start": 0.5,
    "depth_end": 0.6,
    "dx": 10.0,
    "width": 2.0,
    "head": 0.3,
    "cd": 0.62,
    "angle": math.pi / 2,
    "length": 30.0,
    "entrance_loss": 0.5,
    "outlet_depth": 1.0,
}
DEFAULT_VARIANT = {
    "direct_step_length": "rect/3@8",
    "culvert_full_flow_loss": "box/2/1.5",
    "culvert_outlet_control_headwater": "box/2/1.5",
}


class Typ:
    """The float type of one fixture file."""

    def __init__(self, dt: type) -> None:
        """Keep the numpy type and its limits."""
        self.dt = dt
        info = np.finfo(dt)
        self.eps = float(info.eps)
        self.max = float(info.max)
        self.tiny = float(info.tiny)
        self.name = "f32" if dt is np.float32 else "f64"

    def r(self, v: float) -> float:
        """Return v rounded to the type, as an exact float64."""
        return float(self.dt(v))


def kind_of(variant: str) -> str:
    """Return the section kind of a variant (`-` for none)."""
    return variant.partition("@")[0].partition("/")[0]


def rule_ok(typ: Typ, rule: str, v: float) -> bool:
    """Return True when v passes the input rule."""
    if not np.isfinite(v):
        return False
    checks = {
        "finite": True,
        "ge0": v >= 0,
        "gt0": v > 0,
        "nz": v != 0,
        "angle": 0 < v < typ.r(math.pi),
    }
    return bool(checks[rule])


def text(v: float | None) -> str:
    """Return the shortest round-trip text of a float64, or `-`."""
    return "-" if v is None else repr(float(v))


@dataclass
class Gen:
    """The rows of one fixture file."""

    typ: Typ
    rows: list[dict[str, object]] = field(default_factory=list)
    s_diff: mp.mpf = field(default_factory=lambda: mp.mpf(0))
    counts: dict[str, int] = field(default_factory=dict)
    mirror_err: dict[tuple[str, str], float] = field(default_factory=dict)

    def bump(self, key: str) -> None:
        """Count an event for the header."""
        self.counts[key] = self.counts.get(key, 0) + 1

    def add(self, fname: str, variant: str, args: list[float], **kw: object) -> None:
        """Add one row."""
        a = [*args, *[None] * (NARGS - len(args))]
        self.rows.append(
            {
                "function": fname,
                "variant": variant,
                "a": a,
                "error": kw.get("error", "-"),
                "o": kw.get("o"),
                "scale": kw.get("scale"),
                "k": kw.get("k"),
                "x": kw.get("x"),
                "mono": "-",
            }
        )

    def defaults(self, fname: str) -> list[float]:
        """Return the default arguments of a function, rounded to the type."""
        return [self.typ.r(DEFAULTS[a]) for a in FUNCS[fname].args]

    def bad_rows(self, fname: str) -> None:
        """Add the InvalidInput rows: each argument in order, then each bad section."""
        fn = FUNCS[fname]
        variant = DEFAULT_VARIANT.get(fname, "rect/3") if fn.sectioned else "-"
        base = self.defaults(fname)
        for i, rule in enumerate(fn.rules):
            for bv in BAD[rule]:
                a = list(base)
                a[i] = bv
                self.row(fname, variant, a, raw=True)
        if fn.sectioned:
            for bad in (
                SEC_BAD if not fname.startswith("culvert") else ["box/0/1", "box/2/nan", "circ/-1"]
            ):
                self.row(fname, bad + ("@8" if "@" in variant else ""), base, raw=True)

    def outcome(self, fname: str, variant: str, ar: list[float]) -> str | mp.mpf | None:
        """Return the error text, the oracle value, or None (no row) at rounded inputs."""
        fn = FUNCS[fname]
        try:
            if fn.sectioned:
                F.section(variant)
            bad = [
                an
                for an, rule, v in zip(fn.args, fn.rules, ar, strict=True)
                if not rule_ok(self.typ, rule, v)
            ]
            if bad:
                return f"InvalidInput:{bad[0]}"
            o = fn.o(variant, *[mp.mpf(v) for v in ar])
        except F.InvalidInputError as e:
            return f"InvalidInput:{e.name}"
        except F.NoValueError:
            return "NoValue"
        except F.OutOfRangeError as e:
            return f"OutOfRange:{e.name}"
        except F.NearBoundaryError:
            self.bump("near a branch boundary (not written)")
            return None
        return self.typed(o)

    def typed(self, o: mp.mpf) -> str | mp.mpf | None:
        """Return NoValue above the range of the type, None below its smallest normal."""
        if abs(o) > self.typ.max:
            return "NoValue"
        if o != 0 and abs(o) < self.typ.tiny:
            self.bump("below the smallest normal value (not written)")
            return None
        return o

    def check_s(self, fname: str, variant: str, am: list[mp.mpf], o: mp.mpf, sc: mp.mpf) -> None:
        """Stop when route S differs from route O."""
        fn = FUNCS[fname]
        if fn.s is None:
            return
        s = fn.s(variant, *am)
        if s is None:
            return
        d = abs(o - s) / max(abs(o), abs(sc), mp.mpf(10) ** -300)
        if d > S_TOL:
            msg = f"{fname} {variant} {am}: routes O and S differ: {o} {s}"
            raise SystemExit(msg)
        self.s_diff = max(self.s_diff, d)
        self.bump("route S rows")

    def mirror(self, fname: str, variant: str, ar: list[float], o: mp.mpf, sc: mp.mpf) -> None:
        """Record the error of the float mirror (none for a solver function)."""
        dt = self.typ.dt
        with np.errstate(all="ignore"):
            mv = FUNCS[fname].m(dt, variant, *[dt(v) for v in ar])
        key = (fname, kind_of(variant))
        if mv is None:
            self.mirror_err.setdefault(key, -1.0)
            return
        if not np.isfinite(mv):
            msg = f"{fname} {variant} {ar}: the mirror gives {mv}, the oracle {o}"
            raise SystemExit(msg)
        unit = self.typ.eps * float(sc)
        e = abs(float(mp.mpf(float(mv)) - o)) / unit if unit > 0 else float(mv != 0) * 1e300
        self.mirror_err[key] = max(self.mirror_err.get(key, 0.0), e)

    def route_x(
        self, fname: str, variant: str, ar: list[float], o: mp.mpf, sc: mp.mpf
    ) -> float | None:
        """Return the route X value when it is within 1e-6 scale of the oracle."""
        fn = FUNCS[fname]
        if fn.x is None:
            return None
        with np.errstate(all="ignore"):
            try:
                xv = fn.x(variant, *ar)
            except (OverflowError, ValueError, ZeroDivisionError, TypeError):
                xv = None
        if xv is not None and np.isfinite(xv) and abs(xv - float(o)) <= 1e-6 * float(sc):
            self.bump("route X rows")
            return float(xv)
        self.bump("route X values dropped (farther than 1e-6 scale or none)")
        return None

    def row(self, fname: str, variant: str, args: list[float], *, raw: bool = False) -> None:
        """Add one value or error row at the inputs rounded to the type."""
        ar = [self.typ.r(v) for v in args]
        o = self.outcome(fname, variant, ar)
        if o is None:
            return
        if isinstance(o, str):
            self.add(fname, variant, ar, error=o)
            return
        if raw:
            msg = f"{fname} {variant} {ar}: a bad-input row gives a value"
            raise SystemExit(msg)
        fn = FUNCS[fname]
        am = [mp.mpf(v) for v in ar]
        sc = abs(o) if fn.scale is None else fn.scale(variant, *am)
        sc = max(sc, abs(o))
        self.check_s(fname, variant, am, o, sc)
        self.mirror(fname, variant, ar, o, sc)
        x = self.route_x(fname, variant, ar, o, sc)
        self.add(fname, variant, ar, o=o, scale=sc, x=x)

    def depths(self, variant: str) -> list[float]:
        """Return the depth grid of a section."""
        kind, d, _ = F.split(variant)
        if kind == "circ":
            return [self.typ.r(f * self.typ.r(d[0])) for f in CIRC_FRAC]
        return DEPTH_OPEN

    def yc(self, variant: str, q: float, g: float = G0) -> float:
        """Return the critical depth (float64) at the rounded inputs."""
        r = self.typ.r
        return float(F.critical(F.geo_o, F.section(variant), mp.mpf(r(q)), mp.mpf(r(g))))

    def seed_rows(self) -> None:
        """Rows of the geometry and of the critical flow functions."""
        for name in [
            "flow_area",
            "wetted_perimeter",
            "top_width",
            "hydraulic_radius",
            "centroid_depth",
        ]:
            for v in SEC_GEO:
                for y in self.depths(v):
                    self.row(name, v, [y])
            self.row(name, "circ/1.2", [1.2 * 1.5])
            self.row(name, "circ/1.2", [float(np.nextafter(self.typ.dt(1.2), self.typ.dt(2)))])
            self.bad_rows(name)
        for v in SEC_MAIN:
            for q in [0.0, 0.01, 1.0, 100.0]:
                for y in self.depths(v)[2:]:
                    self.row("froude_number", v, [y, q, G0])
            for g in [G0, 32.174]:
                for q in Q_GRID:
                    self.row("critical_depth", v, [q, g])
        self.bad_rows("froude_number")
        self.bad_rows("critical_depth")

    def uniform_rows(self) -> None:
        """Rows of the uniform flow and normal depth functions."""
        for v in SEC_MAIN:
            for k, s in [(1.0, 1e-3), (1.486, 0.0), (1.0, 0.05)]:
                for y in self.depths(v)[1:]:
                    self.row("manning_discharge", v, [y, 0.013, s, k])
                    self.row("chezy_discharge", v, [y, 50.0, s])
            for q in Q_GRID:
                self.row("critical_slope", v, [q, 0.013, 1.0, G0])
            for s in [1e-4, 1e-2]:
                for q in [*Q_GRID[1:6], 1.25, 1.3]:
                    self.row("normal_depth", v, [q, 0.013, s, 1.0])
                    self.row("chezy_normal_depth", v, [q, 50.0, s])
        for name in [
            "manning_discharge",
            "chezy_discharge",
            "critical_slope",
            "normal_depth",
            "chezy_normal_depth",
        ]:
            self.bad_rows(name)

    def energy_rows(self) -> None:
        """Rows of the energy and momentum functions."""
        for v in SEC_MAIN:
            for q in [0.0, 0.1, 10.0]:
                for y in self.depths(v)[1:]:
                    self.row("specific_energy", v, [y, q, G0])
                    self.row("specific_force", v, [y, q, G0])
            for q in [0.1, 1.0, 10.0]:
                yc = self.yc(v, q)
                for mlt in MULT:
                    y = yc * mlt
                    if v.startswith("circ") and y >= 1.2:
                        continue
                    for name in ["alternate_depth", "sequent_depth", "jump_head_loss"]:
                        self.row(name, v, [y, q, G0])
        self.row("specific_energy", "rect/3", [1.0, 5e19, G0])
        self.row("specific_energy", "rect/3", [1e-4, 5e19, G0])
        self.row("sequent_depth", "rect/3", [2.0, 1e-3, G0])
        self.row("jump_head_loss", "rect/3", [2.0, 1e-3, G0])
        for name in [
            "specific_energy",
            "specific_force",
            "alternate_depth",
            "sequent_depth",
            "jump_head_loss",
        ]:
            self.bad_rows(name)

    def gvf_rows(self) -> None:
        """Rows of the gradually varied flow functions."""
        n, k = 0.013, 1.0
        for v in SEC_MAIN:
            for y in self.depths(v)[2:]:
                for q in [0.0, 1.0]:
                    self.row("friction_slope", v, [y, q, n, k])
                for s0 in [1e-3, 0.0, -1e-3, 0.05]:
                    self.row("gvf_slope", v, [y, 1.0, n, s0, k, G0])
            for s0 in [1e-4, 0.05]:
                self.profile_rows(v, s0)
        for name in ["friction_slope", "gvf_slope", "direct_step_length", "standard_step_depth"]:
            self.bad_rows(name)
        self.row("direct_step_length", "rect/3@0", self.defaults("direct_step_length"))

    def profile_rows(self, v: str, s0: float) -> None:
        """Rows of the direct step and standard step for one section and bed slope."""
        q, n, k = 1.0, 0.013, 1.0
        sec = F.section(v)
        rn = self.typ.r
        yc = self.yc(v, q)
        try:
            yn = float(F.normal("o", "manning", v, *[mp.mpf(rn(z)) for z in (q, n, s0, k)]))
        except F.NoValueError:
            return
        lo, hi = sorted([yc, yn])
        top = float(sec[1][0]) if sec[0] == "circ" else 50 * hi
        spans = [(lo + 0.9 * (hi - lo), lo + 0.1 * (hi - lo)), (1.05 * hi, min(3 * hi, top))]
        for ys, ye in spans:
            for steps in [1, 8, 64]:
                for a, b in [(ys, ye), (ye, ys)]:
                    self.row("direct_step_length", f"{v}@{steps}", [q, n, s0, k, G0, a, b])
        self.step_rows(v, s0, (yc, yn, top))

    def step_rows(self, v: str, s0: float, depths: tuple[float, float, float]) -> None:
        """Rows of the standard step: both branches and the wrong direction of dx."""
        q, n, k = 1.0, 0.013, 1.0
        yc, yn, top = depths
        if yn > yc:
            starts = [y for y in [1.2 * yn, 2 * yn, 0.5 * (yc + yn)] if y < top]
            dxs = [10.0, 100.0, 1000.0, -10.0]
        else:
            starts = [0.5 * yc, 0.5 * (yc + yn), 0.8 * yn]
            dxs = [-1.0, -10.0, -100.0, 10.0]
        for y1 in starts:
            for dx in dxs:
                self.row("standard_step_depth", v, [q, n, s0, k, G0, y1, dx])

    def weir_rows(self) -> None:
        """Rows of the weir and culvert functions."""
        for b in [0.5, 3.0]:
            for h in [0.0, 1e-3, 0.1, 1.0, 5.0]:
                self.row("rectangular_weir_discharge", "-", [b, h, 0.62, G0])
                self.row("broad_crested_weir_discharge", "-", [b, h, 0.95, G0])
            for q in [0.0, 1e-3, 1.0, 100.0]:
                self.row("rectangular_weir_head", "-", [b, q, 0.62, G0])
        for th in [0.5, math.pi / 3, math.pi / 2, 2.5]:
            for h in [0.0, 1e-3, 0.1, 1.0]:
                self.row("v_notch_weir_discharge", "-", [th, h, 0.58, G0])
        for name in [
            "rectangular_weir_discharge",
            "broad_crested_weir_discharge",
            "rectangular_weir_head",
            "v_notch_weir_discharge",
        ]:
            self.bad_rows(name)
        self.culvert_rows()

    def culvert_rows(self) -> None:
        """Rows of the culvert functions."""
        for v in BARRELS:
            for length in [0.0, 30.0, 100.0]:
                for q in [0.0, 1.0, 5.0, 20.0]:
                    a = [q, length, 0.013, 0.5, 1.0, G0]
                    self.row("culvert_full_flow_loss", v, a)
                    for ho, s in [(0.0, 0.0), (1.0, 0.01)]:
                        self.row("culvert_outlet_control_headwater", v, [*a, ho, s])
        self.bad_rows("culvert_full_flow_loss")
        self.bad_rows("culvert_outlet_control_headwater")

    def run(self) -> None:
        """Make every row, then the tolerance factors and the monotone groups."""
        self.seed_rows()
        self.uniform_rows()
        self.energy_rows()
        self.gvf_rows()
        self.weir_rows()
        self.set_k()
        self.set_mono()

    def set_k(self) -> None:
        """Set k of each value row from the mirror errors (64 for a solver function)."""
        for row in self.rows:
            if row["o"] is not None:
                key = (str(row["function"]), kind_of(str(row["variant"])))
                e = self.mirror_err[key]
                k = K_SOLVER if e < 0 else K_FLOOR
                while k < 4 * e:
                    k *= 2
                row["k"] = k

    def set_mono(self) -> None:
        """Mark the monotone groups (route P)."""
        groups: dict[tuple[object, ...], list[dict[str, object]]] = {}
        for row in self.rows:
            if row["o"] is not None:
                a = row["a"]
                key = (row["function"], row["variant"], *[text(z) for z in a[1:]])
                groups.setdefault(key, []).append(row)
        for rs in groups.values():
            vals = [r["o"] for r in rs]
            if len(vals) < 3 or vals[-1] == vals[0]:
                continue
            if not all(b > a for a, b in itertools.pairwise([r["a"][0] for r in rs])):
                continue
            if all(b >= a for a, b in itertools.pairwise(vals)):
                tag = "up"
            elif all(b <= a for a, b in itertools.pairwise(vals)):
                tag = "down"
            else:
                continue
            for r in rs:
                r["mono"] = tag
                self.bump(f"mono {tag} rows")


def versions() -> str:
    """Return the versions of the tools of the oracle."""
    return (
        f"python {platform.python_version()}, mpmath {mp.__version__}, numpy {np.__version__}, "
        f"scipy {scipy.__version__}"
    )


def write(gen: Gen, path: pathlib.Path, date: str) -> int:
    """Write one fixture file; return its number of data rows."""
    worst: dict[str, float] = {}
    for (name, kind), e in gen.mirror_err.items():
        if e >= 0:
            worst[f"{name}/{kind}"] = e
    lines = [
        f"# generator: tools/oracle/gen_fixtures.py {VERSION}; {versions()}; date {date}",
        f"# type: {gen.typ.name}; eps = {gen.typ.eps!r}; mpmath at {mp.mp.dps} digits",
        (
            "# Route O: |y - o| <= k * eps * scale (o: the oracle at the inputs of the row, which"
            " are values of the type; a row with scale 0 must give exactly o)."
        ),
        "# Route X: |y - x| <= k * eps * scale + |x - o| where x is given (numpy or scipy).",
        (
            "# Route P: column mono: up or down over the rows of one function, variant and a2..a8"
            " in file order; a step against it may be at most 2 * k * eps * scale (the larger"
            " bound)."
        ),
        (
            "# Column error: InvalidInput:<argument>, OutOfRange:<argument> or NoValue; o, scale"
            " and k are - there."
        ),
        (
            "# Column variant: the section (rect/<width>, trap/<bottom width>/<side slope>,"
            " tri/<side slope>, circ/<diameter>, box/<span>/<rise>), then @<steps>; - for none."
        ),
        f"# Routes O and S agree to {mp.nstr(gen.s_diff, 3)} relative (limit {mp.nstr(S_TOL, 3)}).",
        (
            "# k = the smallest power of two at least 4 times the largest mirror error of the"
            f" function and section kind, at least {K_FLOOR}; {K_SOLVER} for a solver result."
        ),
        "# Counts: " + "; ".join(f"{k} {v}" for k, v in sorted(gen.counts.items())),
        (
            "# Largest mirror error in units of eps * scale: "
            + ", ".join(f"{k} {v:.3g}" for k, v in sorted(worst.items()))
        ),
        "\t".join(COLUMNS),
    ]
    for row in gen.rows:
        o = row["o"]
        fields = [
            row["function"],
            row["variant"],
            *[text(z) for z in row["a"]],
            row["error"],
            "-" if o is None else text(float(o)),
            "-" if o is None else mp.nstr(o, 40, strip_zeros=False),
            "-" if o is None else text(float(row["scale"])),
            "-" if row["k"] is None else str(row["k"]),
            text(row["x"]),
            row["mono"],
        ]
        lines.append("\t".join(str(f) for f in fields))
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")
    return len(gen.rows)


def main() -> None:
    """Write both fixture files and the MANIFEST."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    FIX.mkdir(parents=True, exist_ok=True)
    counts = {}
    for dt, name in [(np.float64, "values.tsv"), (np.float32, "values_f32.tsv")]:
        typ = Typ(dt)
        F.CFG["round"] = typ.r
        gen = Gen(typ)
        gen.run()
        counts[name] = write(gen, FIX / name, args.date)
        print(f"{name}: {counts[name]} rows; S diff {mp.nstr(gen.s_diff, 3)}; {gen.counts}")
    manifest = ["# sha256  rows  path (tools/check_fixtures.py checks this file)"]
    for rel in [
        "tests/fixtures/values.tsv",
        "tests/fixtures/values_f32.tsv",
        "tools/oracle/formulas.py",
        "tools/oracle/mirror.py",
        "tools/oracle/gen_fixtures.py",
    ]:
        data = (ROOT / rel).read_bytes()
        rows = counts.get(rel.rsplit("/", 1)[-1], 0)
        manifest.append(f"{hashlib.sha256(data).hexdigest()} {rows} {rel}")
    (FIX / "MANIFEST").write_text("\n".join(manifest) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
