"""Generate README and doc example programs from the function pages."""

import importlib.util
import json
import re
import subprocess
import sys
from pathlib import Path

STAGE = sys.argv[1]  # pass1 or pass2
ROOT = Path.cwd()
spec = importlib.util.spec_from_file_location("cp", ROOT / "tools/check_pages.py")
cp = importlib.util.module_from_spec(spec)
spec.loader.exec_module(cp)
HOME = cp.HOME
G = "9.80665_f64"

# ---------- parse functions.md ----------
ftext = (ROOT / "docs/pages/functions.md").read_text()
funcs = {}
order = []
for m in re.finditer(r"^### (\w+)\n(.*?)(?=^#{2,3} |\Z)", ftext, re.MULTILINE | re.DOTALL):
    name, body = m.group(1), m.group(2)
    f = {}
    for key, label in (
        ("plain", "In plain words"),
        ("inputs", "Inputs"),
        ("result", "Result"),
        ("fails", "It fails when"),
        ("method", "Method"),
    ):
        mm = re.search(r"\*\*" + label + r":\*\*[ \t]*(.*)", body)
        f[key] = mm.group(1).strip() if mm else ""
    funcs[name] = f
    order.append(name)


def parse_inputs(text: str) -> list[tuple[str, str]]:
    """Return the (name, description) pairs of an Inputs line."""
    out = []
    pos = 0
    for m in re.finditer(r"`(\w+)` \(", text):
        if m.start() < pos:
            continue
        i = m.end()
        depth = 1
        while depth:
            c = text[i]
            depth += (c == "(") - (c == ")")
            i += 1
        out.append((m.group(1), text[m.end() : i - 1]))
        pos = i
    return out


# ---------- signatures ----------
sigs = {}
for fpath in Path("src").glob("*.rs"):
    t = fpath.read_text()
    for m in re.finditer(
        r"^( *)pub (?:const )?fn (\w+)(<[^>]*>)?\((.*?)\)\s*(->\s*[^{;]*)?[{;]",
        t,
        re.MULTILINE | re.DOTALL,
    ):
        if m.group(1) == "":
            sigs[m.group(2)] = (
                m.group(3) or "",
                " ".join(m.group(4).split()).rstrip(","),
                " ".join((m.group(5) or "").split()),
            )
ft = Path("src/float.rs").read_text()
for m in re.finditer(r"^    fn (\w+)\((.*?)\)( -> \w+)?;", ft, re.MULTILINE):
    sigs[m.group(1)] = ("", " ".join(m.group(2).split()), (m.group(3) or "").strip())


def split_params(p: str) -> list[str]:
    """Split a parameter list at the commas outside brackets."""
    out, d, cur = [], 0, ""
    for c in p:
        if c in "<[(":
            d += 1
        if c in ">])":
            d -= 1
        if c == "," and d == 0:
            out.append(cur.strip())
            cur = ""
        else:
            cur += c
    if cur.strip():
        out.append(cur.strip())
    return out


def call_block(name: str) -> str:
    """Return the signature block of a function."""
    gen, p, ret = sigs[name]
    is_float = name in FLOAT
    prefix = "" if is_float else "pub fn "
    one = f"{prefix}{name}{gen}({p}) {ret}".strip() if not is_float else f"fn {name}({p}) {ret}"
    if len(one) <= 95:
        return one
    ps = split_params(p)
    return f"{prefix}{name}{gen}(\n" + "".join(f"    {x},\n" for x in ps) + f") {ret}"


FLOAT = [
    "from_f64",
    "to_f64",
    "abs",
    "min",
    "max",
    "sqrt",
    "cbrt",
    "powf",
    "asin",
    "tan",
    "hypot",
    "is_nan",
    "is_finite",
]

UNIT = {
    "section": "see `Section`",
    "depth": "length (m)",
    "discharge": "volume per time (m³/s)",
    "n": "s/m^(1/3) in SI",
    "slope": "none",
    "k": "none",
    "g": "length per time squared (m/s²)",
    "c": "m^(1/2)/s in SI",
    "density": "mass per volume (kg/m³)",
    "energy": "length (m)",
    "loss": "length (m)",
    "headwater": "length (m)",
    "outlet_depth": "length (m)",
    "width": "length (m)",
    "head": "length (m)",
    "angle": "radians",
    "side_slope": "none",
    "cd": "none",
    "steps": "count",
    "depths": "length (m)",
    "dx": "length (m)",
    "stations": "length (m)",
    "reach": "see `Reach`",
    "culvert": "see `Culvert`",
    "v": "same as the `f64` you give",
    "self": "same as the value",
    "other": "same as the value",
    "p": "none",
}
MEAN = {
    "section": "The channel shape.",
    "depth": "The depth of the water.",
    "discharge": "The discharge.",
    "n": "The Manning roughness.",
    "slope": "The bed slope.",
    "k": "The Manning unit factor.",
    "g": "The acceleration of gravity.",
    "c": "The Chezy coefficient.",
    "density": "The density of the water.",
    "energy": "The specific energy.",
    "loss": "The total head loss.",
    "headwater": "The headwater height.",
    "outlet_depth": "The water depth at the outlet.",
    "width": "The width.",
    "head": "The head over the crest.",
    "angle": "The full angle of the notch.",
    "side_slope": "The side slope.",
    "cd": "The weir coefficient.",
    "steps": "The number of equal depth steps.",
    "depths": "See the limits.",
    "dx": "The distance to the next place.",
    "stations": "The places along the channel.",
    "reach": "The constants of the reach.",
    "culvert": "The culvert.",
}


def param_types(p: str) -> dict[str, str]:
    """Map each parameter name to its Rust type."""
    types = {}
    for x in split_params(p):
        if ":" in x:
            a, b = x.split(":", 1)
            types[a.strip()] = b.strip()
        else:
            types[x.strip()] = "Self"
    return types


def unit_of(nm: str, name: str) -> str:
    """Return the unit text of an input."""
    unit = UNIT.get(nm, "—")
    if name == "from_f64":
        unit = "as given"
    if name == "to_f64":
        unit = "same as the value"
    if nm == "depths" and name == "standard_step_profile":
        unit = "length (m), output"
    if nm == "depths" and name == "direct_step_length":
        unit = "length (m)"
    return unit


def meaning_limits(nm: str, name: str, txt: str) -> tuple[str, str]:
    """Return the meaning and the limits of an input."""
    if nm in MEAN and nm != "depths":
        return MEAN[nm], txt
    if nm == "depths" and name == "direct_step_length":
        return "The start depth and the end depth.", txt
    if nm == "depths" and name == "standard_step_profile":
        return "The output list of depths.", txt
    parts = re.split(r"[;,] ", txt, maxsplit=1)
    return (
        parts[0][0].upper() + parts[0][1:] + ".",
        (parts[1] if len(parts) > 1 else "—"),
    )


def table(name: str) -> str:
    """Return the input table of a function."""
    ent = parse_inputs(funcs[name]["inputs"])
    _gen, p, _ret = sigs[name]
    types = param_types(p)
    rows = ["| Name | Type | Unit | Meaning | Limits |", "|---|---|---|---|---|"]
    fa = dict(parse_inputs(funcs["flow_area"]["inputs"]))
    for nm, raw in ent:
        txt = raw
        ty = types.get(nm) or types.get("&" + nm) or "?"
        if nm == "section" and txt.startswith("as for"):
            txt = fa["section"]
        meaning, limits = meaning_limits(nm, name, txt)
        ty = ty.replace("|", "\\|")
        rows.append(
            f"| `{nm}` | `{ty}` | {unit_of(nm, name)} | {meaning} | {limits.replace('|', '/')} |"
        )
    if len(ent) == 0:
        rows.append("| — | — | — | — | — |")
    return "\n".join(rows)


def errors(name: str) -> str:
    """Return the Errors text of a function."""
    f = funcs[name]
    t = f["fails"]
    if name in FLOAT:
        return "- None. This function returns no `Error`." + (
            " " + t.split(". ", 1)[1] if ". " in t and name == "from_f64" else ""
        )
    lines = [f"- **When:** {t}"]
    lines.append(
        "- `Error::InvalidInput { name, reason }`: an input is not finite or is outside its limit. "
        "Correct the input that the error names."
    )
    if "wrong sign" in t:
        lines.append(
            "- `Error::OutOfRange { name, reason }`: the inputs are valid, but the step has the "
            "wrong direction. "
            "Change the sign of `dx` or of the stations."
        )
    if re.search(
        r"too large|no depth|no head|no alternate|no sequent|equals|cannot|no value|not exist", t
    ):
        lines.append(
            "- `Error::NoValue { reason }`: the result is not a finite number, or no answer "
            "exists. "
            "Change the inputs, or use `f64`."
        )
    if re.search(r"step limit|search reach", t) or name in ("normal_depth", "chezy_normal_depth"):
        lines.append(
            "- `Error::NoConvergence { reason }`: the search did not finish in its step limit. "
            "Change the inputs."
        )
    return "\n".join(lines)


# ---------- examples ----------
S = "let section = Section::Rectangular { width: 3.0_f64 };"
GRAV = "let g = 9.80665_f64;"
TRAP = "let section = Section::Trapezoidal { bottom_width: 2.0_f64, side_slope: 1.5 };"
CULV = (
    "let culvert = Culvert {\n    barrel: Barrel::Circular { diameter: 1.2_f64 },\n"
    "    length: 30.0,\n    n: 0.013,\n    entrance_loss: 0.5,\n};"
)
ANG = "let angle = core::f64::consts::FRAC_PI_2;"


def pr(v: str, fmt: str = "{%s}") -> str:
    """Return a println line."""
    return f'println!("{fmt % v}");'


EX = {}


def ex(name: str, imports: list[str], lines: list[str]) -> None:
    """Store the example of a function."""
    EX[name] = (imports, lines)


for nm, last in (
    ("flow_area", "area"),
    ("wetted_perimeter", "perimeter"),
    ("top_width", "width"),
    ("hydraulic_radius", "radius"),
    ("centroid_depth", "centroid"),
):
    ex(
        nm,
        ["Section", nm],
        [TRAP, f"let {last} = {nm}(section, 1.2)?;", f'println!("{{{last}}}");'],
    )
ex(
    "froude_number",
    ["Section", "froude_number"],
    [S, GRAV, "let froude = froude_number(section, 1.0, 3.0, g)?;", 'println!("{froude}");'],
)
ex(
    "critical_depth",
    ["Section", "critical_depth"],
    [S, GRAV, "let depth = critical_depth(section, 3.0, g)?;", 'println!("{depth}");'],
)
ex(
    "manning_discharge",
    ["Section", "manning_discharge"],
    [
        S,
        "let discharge = manning_discharge(section, 1.0, 0.03, 0.001, 1.0)?;",
        'println!("{discharge}");',
    ],
)
ex(
    "chezy_discharge",
    ["Section", "chezy_discharge"],
    [S, "let discharge = chezy_discharge(section, 1.0, 40.0, 0.001)?;", 'println!("{discharge}");'],
)
ex(
    "critical_slope",
    ["Section", "critical_slope"],
    [S, GRAV, "let slope = critical_slope(section, 3.0, 0.03, 1.0, g)?;", 'println!("{slope}");'],
)
ex(
    "manning_roughness",
    ["Section", "manning_roughness"],
    [S, "let n = manning_roughness(section, 1.0, 2.25, 0.001, 1.0)?;", 'println!("{n}");'],
)
ex(
    "chezy_coefficient",
    ["Section", "chezy_coefficient"],
    [S, "let c = chezy_coefficient(section, 1.0, 3.0, 0.001)?;", 'println!("{c}");'],
)
ex(
    "mean_boundary_shear_stress",
    ["Section", "mean_boundary_shear_stress"],
    [
        S,
        GRAV,
        "let stress = mean_boundary_shear_stress(section, 1.0, 0.001, 1000.0, g)?;",
        'println!("{stress}");',
    ],
)
ex(
    "normal_depth",
    ["Section", "normal_depth"],
    [S, "let depth = normal_depth(section, 3.0, 0.03, 0.001, 1.0)?;", 'println!("{depth}");'],
)
ex(
    "chezy_normal_depth",
    ["Section", "chezy_normal_depth"],
    [S, "let depth = chezy_normal_depth(section, 3.0, 40.0, 0.001)?;", 'println!("{depth}");'],
)
ex(
    "specific_energy",
    ["Section", "specific_energy"],
    [S, GRAV, "let energy = specific_energy(section, 1.0, 3.0, g)?;", 'println!("{energy}");'],
)
ex(
    "alternate_depth",
    ["Section", "alternate_depth"],
    [S, GRAV, "let depth = alternate_depth(section, 0.5, 3.0, g)?;", 'println!("{depth}");'],
)
ex(
    "minimum_specific_energy",
    ["Section", "minimum_specific_energy"],
    [S, GRAV, "let energy = minimum_specific_energy(section, 3.0, g)?;", 'println!("{energy}");'],
)
ex(
    "energy_discharge",
    ["Section", "energy_discharge"],
    [
        S,
        GRAV,
        "let discharge = energy_discharge(section, 1.0, 1.5, g)?;",
        'println!("{discharge}");',
    ],
)
ex(
    "max_discharge_at_energy",
    ["Section", "max_discharge_at_energy"],
    [
        S,
        GRAV,
        "let discharge = max_discharge_at_energy(section, 1.5, g)?;",
        'println!("{discharge}");',
    ],
)
ex(
    "specific_force",
    ["Section", "specific_force"],
    [S, GRAV, "let force = specific_force(section, 0.3, 3.0, g)?;", 'println!("{force}");'],
)
ex(
    "sequent_depth",
    ["Section", "sequent_depth"],
    [S, GRAV, "let depth = sequent_depth(section, 0.3, 3.0, g)?;", 'println!("{depth}");'],
)
ex(
    "jump_head_loss",
    ["Section", "jump_head_loss"],
    [S, GRAV, "let loss = jump_head_loss(section, 0.3, 3.0, g)?;", 'println!("{loss}");'],
)
ex(
    "friction_slope",
    ["Section", "friction_slope"],
    [S, "let slope = friction_slope(section, 1.0, 3.0, 0.03, 1.0)?;", 'println!("{slope}");'],
)
ex(
    "gvf_slope",
    ["Section", "gvf_slope"],
    [
        S,
        GRAV,
        "let gradient = gvf_slope(section, 1.0, 3.0, 0.03, 0.001, 1.0, g)?;",
        'println!("{gradient}");',
    ],
)
ex(
    "profile_class",
    ["Section", "profile_class"],
    [
        S,
        GRAV,
        "let class = profile_class(section, 1.0, 3.0, 0.03, 0.001, 1.0, g)?;",
        'println!("{class:?}");',
    ],
)
ex(
    "direct_step_length",
    ["Section", "direct_step_length"],
    [
        S,
        GRAV,
        "let length = direct_step_length(section, 3.0, 0.03, 0.001, 1.0, g, [1.5, 1.4], 5)?;",
        'println!("{length}");',
    ],
)
ex(
    "standard_step_depth",
    ["Section", "standard_step_depth"],
    [
        S,
        GRAV,
        "let depth = standard_step_depth(section, 3.0, 0.03, 0.001, 1.0, g, 1.0, 50.0)?;",
        'println!("{depth}");',
    ],
)
ex(
    "standard_step_profile",
    ["step::Reach", "Section", "standard_step_profile"],
    [
        S,
        ("let reach = Reach {\n    discharge: 3.0,\n    n: 0.03,\n    slope: 0.001,\n    k: 1.0,\n "
        "   g: 9.80665,\n};"),
        "let stations = [50.0, 100.0, 150.0];",
        "let mut depths = [0.0; 3];",
        "standard_step_profile(section, reach, 1.0, &stations, &mut depths)?;",
        'println!("{depths:?}");',
    ],
)
ex(
    "rectangular_weir_discharge",
    ["rectangular_weir_discharge"],
    [
        GRAV,
        "let discharge = rectangular_weir_discharge(2.0_f64, 0.3, 0.62, g)?;",
        'println!("{discharge}");',
    ],
)
ex(
    "v_notch_weir_discharge",
    ["v_notch_weir_discharge"],
    [
        ANG,
        GRAV,
        "let discharge = v_notch_weir_discharge(angle, 0.25, 0.58, g)?;",
        'println!("{discharge}");',
    ],
)
ex(
    "broad_crested_weir_discharge",
    ["broad_crested_weir_discharge"],
    [
        GRAV,
        "let discharge = broad_crested_weir_discharge(2.0_f64, 0.4, 0.85, g)?;",
        'println!("{discharge}");',
    ],
)
ex(
    "trapezoidal_weir_discharge",
    ["trapezoidal_weir_discharge"],
    [
        GRAV,
        "let discharge = trapezoidal_weir_discharge(2.0_f64, 0.25, 0.3, 0.62, g)?;",
        'println!("{discharge}");',
    ],
)
ex(
    "rectangular_weir_head",
    ["rectangular_weir_head"],
    [GRAV, "let head = rectangular_weir_head(2.0_f64, 0.3, 0.62, g)?;", 'println!("{head}");'],
)
ex(
    "v_notch_weir_head",
    ["v_notch_weir_head"],
    [ANG, GRAV, "let head = v_notch_weir_head(angle, 0.05, 0.58, g)?;", 'println!("{head}");'],
)
ex(
    "trapezoidal_weir_head",
    ["trapezoidal_weir_head"],
    [
        GRAV,
        "let head = trapezoidal_weir_head(2.0_f64, 0.25, 0.3, 0.62, g)?;",
        'println!("{head}");',
    ],
)
CI = ["Barrel", "Culvert"]
ex(
    "culvert_full_flow_loss",
    [*CI, "culvert_full_flow_loss"],
    [
        CULV,
        GRAV,
        "let loss = culvert_full_flow_loss(culvert, 1.5, 1.0, g)?;",
        'println!("{loss}");',
    ],
)
ex(
    "culvert_outlet_control_headwater",
    [*CI, "culvert_outlet_control_headwater"],
    [
        CULV,
        GRAV,
        "let headwater = culvert_outlet_control_headwater(culvert, 1.5, 1.0, g, 0.6, 0.01)?;",
        'println!("{headwater}");',
    ],
)
ex(
    "culvert_full_flow_discharge",
    [*CI, "culvert_full_flow_discharge"],
    [
        CULV,
        GRAV,
        "let discharge = culvert_full_flow_discharge(culvert, 0.5, 1.0, g)?;",
        'println!("{discharge}");',
    ],
)
ex(
    "culvert_outlet_control_discharge",
    [*CI, "culvert_outlet_control_discharge"],
    [
        CULV,
        GRAV,
        "let discharge = culvert_outlet_control_discharge(culvert, 2.0, 1.0, g, 0.6, 0.01)?;",
        'println!("{discharge}");',
    ],
)
FL = ["Float"]
ex("from_f64", FL, ["let x: f32 = Float::from_f64(0.1);", 'println!("{x}");'])
ex("to_f64", FL, ["let x = Float::to_f64(0.5_f32);", 'println!("{x}");'])
ex("abs", FL, ["let x = Float::abs(-2.5_f64);", 'println!("{x}");'])
ex("min", FL, ["let x = Float::min(2.0_f64, 3.0);", 'println!("{x}");'])
ex("max", FL, ["let x = Float::max(2.0_f64, 3.0);", 'println!("{x}");'])
ex("sqrt", FL, ["let x = Float::sqrt(2.0_f64);", 'println!("{x}");'])
ex("cbrt", FL, ["let x = Float::cbrt(27.0_f64);", 'println!("{x}");'])
ex("powf", FL, ["let x = Float::powf(2.0_f64, 0.5);", 'println!("{x}");'])
ex("asin", FL, ["let x = Float::asin(0.5_f64);", 'println!("{x}");'])
ex("tan", FL, ["let x = Float::tan(0.5_f64);", 'println!("{x}");'])
ex("hypot", FL, ["let x = Float::hypot(3.0_f64, 4.0);", 'println!("{x}");'])
ex("is_nan", FL, ["let x = Float::is_nan(f64::NAN);", 'println!("{x}");'])
ex("is_finite", FL, ["let x = Float::is_finite(f64::INFINITY);", 'println!("{x}");'])

PROGS = []  # (program_text)


def rustfmt(text: str) -> str:
    """Format Rust text with rustfmt."""
    r = subprocess.run(
        ["/usr/bin/env", "rustfmt", "--edition", "2024", "--emit", "stdout"],
        input=text,
        capture_output=True,
        text=True,
        check=False,
    )
    if r.returncode:
        raise SystemExit(r.stderr + text)
    out = r.stdout
    out = re.sub(r"^.*?stdout:?\n", "", out) if out.startswith("stdin") else out
    return out.strip("\n") + "\n"


def program(imports: list[str], lines: list[str]) -> str:
    """Build and format a full example program."""
    imps = sorted({*imports, "Error"}, key=lambda x: (not x[0].isupper(), x))
    ims = ", ".join(imps)
    body = "\n".join(lines)
    text = (
        f"use ricemath_fluid_channel::{{{ims}}};\n\n"
        f"fn main() -> Result<(), Error> {{\n{body}\nOk(())\n}}\n"
    )
    return rustfmt(text)


def example_blocks(prog: str) -> str:
    """Return the example and its output as Markdown."""
    idx = len(PROGS)
    PROGS.append(prog)
    outp = ""
    if STAGE == "pass2":
        outp = Path(f"target/tmp/readme_out_{idx}.txt").read_text()
    return f"```rust\n{prog}```\n\n```text\n{outp}```\n"


# ---------- README ----------
R = []
w = R.append
w("# ricemath-fluid-channel\n")
w(cp.LANGUAGES_LINE + "\n")
intro = re.search(r"## In plain words\n\n(.*?)\n\n## ", ftext, re.DOTALL).group(1)
w(intro + "\n")
w("""- `no_std`: the crate works without the standard library.
- No allocation: the crate allocates no memory.
- No unsafe code.
- Every function works with `f32` and `f64`.
- Same bits on every platform: all transcendental math goes through `libm`.
- One dependency: `libm`.
- It contains pure mechanics only. You supply the roughness and weir coefficients. It has no \
design-code factors and no coefficient tables.
""")
w(
    """## Install

Run this command in your project:

```sh
cargo add ricemath-fluid-channel
```

Or add this line under `[dependencies]` in your Cargo.toml:

```toml
ricemath-fluid-channel = "0.1"
```

- Versions: 0.1.0 and 0.1.1 are on crates.io (both released on 2026-12-08). The crate uses Rust \
edition 2024.
- Platforms: the crate has no platform code. It gives the same results on every platform that \
Rust supports.
- For `no_std`, set `default-features = false` on the dependency. This disables the `std` feature.

Import what you need from the crate root:

```rust
use ricemath_fluid_channel::{Error, Section, manning_discharge};
```

### The same library in other languages

- Python: package `pyrmathfluidchannel` on PyPI (0.1.1, released 2026-12-11).
- JavaScript and TypeScript: package `@ricemath/fluid-channel` on npm (0.1.1, released \
2026-12-10). Use Node 22 or later. Run `npm install @ricemath/fluid-channel`.
- Go: not released yet. `go get` does not work yet. Build from a checkout, as \
[docs/go.md](%sdocs/go.md) shows.
- C, Perl, MATLAB and Octave, and Excel: these are in the repository. They are in no package \
registry. Build them from a checkout. See [C](%sdocs/c-api.md), [Perl](%sdocs/perl.md), [MATLAB \
and Octave](%sdocs/matlab.md) and [Excel](%sdocs/excel-xll.md).
"""
    % ((HOME,) * 5)
)
w("## Quick start\n")
w(
    "This program calculates the uniform discharge with Manning's equation. Then it recovers the "
    "normal depth from that discharge. Depth and width are in metres. The slope is the rise over "
    "the run. The unit factor `k` is 1 for SI units.\n"
)
w(
    example_blocks(
        program(
            ["Section", "manning_discharge", "normal_depth"],
            [
                "let section = Section::Rectangular { width: 3.0_f64 };",
                "let depth = 1.0;",
                "let discharge = manning_discharge(section, depth, 0.03, 0.001, 1.0)?;",
                "let recovered = normal_depth(section, discharge, 0.03, 0.001, 1.0)?;",
                'println!("discharge = {discharge} m^3/s");',
                'println!("normal depth = {recovered} m");',
            ],
        )
    )
)
w(
    "This program gives an error. The slope is 0, so the water does not flow and there is no "
    "normal depth. The error names the input that is wrong.\n"
)
w(
    example_blocks(
        program(
            ["Section", "normal_depth"],
            [
                "let section = Section::Rectangular { width: 3.0_f64 };",
                "match normal_depth(section, 3.0, 0.03, 0.0, 1.0) {",
                'Ok(depth) => println!("normal depth = {depth} m"),',
                'Err(error) => println!("error: {error}"),',
                "}",
            ],
        )
    )
)
w(
    "A copy of each example in this page runs as a test in "
    f"[tests/doc_examples.rs]({HOME}tests/doc_examples.rs).\n"
)

w("## Functions\n")
w(
    """Every function works with `f32` and `f64`. In each call below, `T` stands for `f32` or \
`f64`. Use the same type for all inputs of one call. A call returns `Result<T, Error>`, unless \
the section says another type.

The units in the tables are SI units. The crate accepts any consistent system of units. A length \
is in metres, a time is in seconds and a mass is in kilograms. Manning calls use the roughness \
`n` and the unit factor `k`: 1 in SI, 1.486 in US customary units. Slopes, `cd` and entrance-loss \
coefficients have no unit. Angles are in radians.

These guides help you choose a calculation:

- [Channel area, wetted perimeter and hydraulic radius](%sdocs/guide/channel-section-geometry.md) \
for rectangles, symmetric trapezoids, triangles and part-full circles.
- [Froude number and critical depth](%sdocs/guide/froude-number-and-critical-depth.md).
- [Manning and Chezy discharge and normal \
depth](%sdocs/guide/manning-chezy-discharge-and-normal-depth.md).
- [Specific energy and alternate depth](%sdocs/guide/specific-energy-and-alternate-depth.md).
- [Hydraulic jump sequent depth and head \
loss](%sdocs/guide/hydraulic-jump-sequent-depth-and-head-loss.md), with the momentum function and \
the rectangular Belanger relation.
- [Gradually varied flow with direct and standard \
steps](%sdocs/guide/gradually-varied-flow-direct-and-standard-step.md).
- [Rectangular, V-notch and broad-crested weir flow](%sdocs/guide/weir-discharge-and-head.md), \
with a discharge coefficient that you supply.
- [Full-barrel culvert outlet-control headwater](%sdocs/guide/culvert-outlet-control-headwater.md).
- The [guide index and function map](%sdocs/guide/index.md).

The index below lists every calculation. Each name links to its section.
"""
    % ((HOME,) * 9)
)
rust_funcs = [n for n in order if n not in FLOAT]
descr = {}
for n in rust_funcs:
    descr[n] = funcs[n]["plain"].split(". ")[0].rstrip(".") + "."
w("| Function | What it does |\n|---|---|")
for n in rust_funcs:
    w(f"| [`{n}`](#{n}) | {descr[n]} |")
w("")
w(
    "The crate root also exports the types `Section`, `Barrel`, `Culvert`, `Reach` (in `step`), "
    "`Profile` (in `gvf`), `Float` and `Error`, the text constant `VERSION`, and the two numbers "
    "`MANNING_MAX_DISCHARGE_DEPTH_RATIO` and `CHEZY_MAX_DISCHARGE_DEPTH_RATIO`. The two ratios "
    "mark the maximum discharge of a circular section. The sections below describe each type "
    "with the first function that uses it.\n"
)

TYPES = {
    "flow_area": """**The `Section` type.** `Section<T>` is the shape of the channel. It is a \
non-exhaustive enum with these variants:

- `Section::Rectangular { width }`: a rectangle. `width` is a length above 0.
- `Section::Trapezoidal { bottom_width, side_slope }`: a symmetric trapezoid. `bottom_width` is a \
length above 0. `side_slope` is horizontal over vertical, 0 or more. A value of 0 gives a \
rectangle.
- `Section::Triangular { side_slope }`: a symmetric V with the point down. `side_slope` is \
horizontal over vertical, above 0.
- `Section::Circular { diameter }`: a pipe that flows part full. `diameter` is a length above 0. \
The depth is at most the diameter.
""",
    "profile_class": """**The `Profile` type.** `gvf::Profile` is a plain enum with 12 values: \
`M1`, `M2`, `M3`, `S1`, `S2`, `S3`, `C1`, `C3`, `H2`, `H3`, `A2` and `A3`. Print it with `{:?}`.
""",
    "standard_step_profile": """**The `Reach` type.** `step::Reach<T>` holds the constants of a \
reach. All fields are public:

- `discharge`: the discharge, volume per time (m³/s).
- `n`: the Manning roughness.
- `slope`: the bed slope, no unit. It can be negative.
- `k`: the Manning unit factor, 1 in SI and 1.486 in US customary units.
- `g`: the acceleration of gravity (m/s²).
""",
    "culvert_full_flow_loss": """**The `Barrel` and `Culvert` types.** `Barrel<T>` is the pipe or \
box of a culvert. It is a non-exhaustive enum:

- `Barrel::Circular { diameter }`: a circular barrel. `diameter` is a length above 0.
- `Barrel::Box { span, rise }`: a rectangular box. `span` is the horizontal width and `rise` is \
the vertical height, both lengths above 0. The crown is wet, so the wetted perimeter is `2 (span \
+ rise)`.

`Culvert<T>` is a barrel with one length and one roughness. All fields are public:

- `barrel`: a `Barrel<T>`.
- `length`: the barrel length, 0 or more.
- `n`: the Manning roughness, above 0.
- `entrance_loss`: the entrance loss coefficient `ke`, 0 or more. The exit coefficient is 1.
""",
}


def fn_section(n: str) -> None:
    """Write the section of one function."""
    f = funcs[n]
    w(f"### `{n}`\n")
    w(f"**In plain words:** {f['plain']}\n")
    w("**Call:**\n\n```rust\n" + call_block(n) + "\n```\n")
    w("**Inputs:**\n\n" + table(n) + "\n")
    ret = sigs[n][2]
    w(f"**Result:** `{ret.replace('-> ', '')}`. {f['result']}\n")
    w("**Errors:**\n\n" + errors(n) + "\n")
    imps, lines = EX[n]
    w("**Example:**\n")
    w(example_blocks(program(imps, lines)))
    w(f"**Method:** {f['method']}\n")
    if n in TYPES:
        w(TYPES[n])


for n in rust_funcs:
    fn_section(n)

w(
    f"""## Errors

All functions that can fail return `Result<_, Error>`. These are the input rules:

- All numeric inputs must be finite.
- Section widths and diameters must be positive.
- Trapezoid side slopes can be zero. Triangle side slopes must be positive.
- Depth must be positive. Depth must not be more than the diameter of a circle.
- Gravity, roughness, Chezy coefficients, Manning unit factors and weir discharge coefficients \
must be positive.
- Weir head and culvert discharge can be zero.
- V-notch angles must be between zero and π.
- Uniform discharge calls accept a zero bed slope. Normal-depth calls need a positive slope and a \
positive discharge.
- Energy, momentum, Froude, friction-slope and GVF-slope calls accept a zero discharge.
- Critical, alternate, sequent, jump-loss and step calculations need a positive discharge.
- GVF bed slopes and culvert bed slopes can be negative.
- Direct steps need at least one step.

The [specs]({HOME}spec/) and the rustdoc of each function give the argument order and \
the full domains.

The `Error` type is non-exhaustive. It implements `Display` and `core::error::Error`. It has \
these variants:

- `InvalidInput {{ name, reason }}`: a value is not finite, or an argument is outside its physical \
domain. The checks run before the calculation, in the documented order. The error names the first \
argument that fails.
- `OutOfRange {{ name, reason }}`: the inputs are valid, but they are outside the range of the \
method. An example is a standard step in the wrong direction for its critical-flow branch.
- `NoValue {{ reason }}`: there is no finite result. Examples are overflow, a circular discharge \
that cannot occur, no alternate, sequent or standard-step root, and a zero GVF or direct-step \
denominator.
- `NoConvergence {{ reason }}`: an inverse solver gets to its iteration limit.

## Number types

The functions are generic over the sealed `Float` trait. `Float` is implemented for `f32` and \
`f64`. Select the type with a suffix, for example `3.0_f32`. Use the same type for all inputs of \
a call. The crate allocates no memory. All transcendental math goes through `libm`.

The public `Float` trait also gives the methods below, for `f32` and `f64`. These methods accept \
special number values and return values directly, without an `Error`.
"""
)
for n in order:
    if n in FLOAT:
        fn_section(n)

rep = json.loads(Path("docs/validation-report.json").read_text())


def tot(t: str, k: str) -> int:
    """Sum a key over the report rows of one type."""
    return sum(x[k] for x in rep if x["type"] == t)


worst = max(x["worst"] for x in rep)
w(
    f"""## Accuracy

We compared the results of the crate with results from a slow, exact calculation. That \
calculation uses 100 digits. A second, independent calculation checked the first one.

- [The validation report]({HOME}docs/validation-report.json) lists \
{len({x["name"] for x in rep})} functions with {tot("f64", "rows"):,} test rows for each number \
type. Of these rows, {tot("f64", "error_rows")} are rows that must give an error for `f64`, and \
{tot("f32", "error_rows")} for `f32`.
- We also compared {tot("f64", "x_rows")} `f64` rows and {tot("f32", "x_rows")} `f32` rows with \
the textbook forms in the numpy and scipy packages. Some functions have no such rows.
- Other tests check properties: scaling, steady growth, balances and inverse round trips. See \
[tests/]({HOME}tests/).
- The error is measured in units of machine epsilon times a scale of the row. It is not a \
percentage and not a count of last-place units.
- The largest error in the report is {worst} of these units.
- These checks show agreement on the test rows only. They do not show accuracy for all inputs. \
They do not show agreement with measured data or with another hydraulics package.

## Sources

The formulas are the standard forms of open-channel hydraulics: the geometry of the section, the \
Froude number, the Manning and Chezy equations, specific energy and specific force, the Belanger \
relation, the gradually varied flow equation with the direct step and standard step methods, the \
weir equations and the energy balance of a full culvert barrel. The code was written new from \
these relations. No code of another library was ported.

The crate has no design-code factor and no coefficient table. The inlet-control equations for \
culverts are not in this release. The text of V. T. Chow, *Open-Channel Hydraulics* (McGraw-Hill, \
1959), and of the FHWA culvert manual HDS-5 was not read. Both are named as the sources of the \
relations only.

[PROVENANCE.md]({HOME}PROVENANCE.md) gives the sources, their licences and the citation table, \
with the column that says whether each source was read.

## Release notes

The newest release is first. [CHANGELOG.md]({HOME}CHANGELOG.md) has the full list.

### 0.1.1 (2026-12-08)

- The Rust crate has the same functions as 0.1.0.
- The version number is now the same in the Rust, Python and JavaScript packages.

### 0.1.0 (2026-12-08)

The first release of the crate.

- Sections: rectangle, symmetric trapezoid, triangle and part-full circle, with `flow_area`, \
`wetted_perimeter`, `top_width`, `hydraulic_radius` and `centroid_depth`.
- Critical flow: `froude_number` and `critical_depth`.
- Uniform flow: `manning_discharge`, `chezy_discharge`, `critical_slope`, `normal_depth`, \
`chezy_normal_depth`, `manning_roughness`, `chezy_coefficient` and `mean_boundary_shear_stress`.
- Energy and hydraulic jump: `specific_energy`, `alternate_depth`, `minimum_specific_energy`, \
`energy_discharge`, `max_discharge_at_energy`, `specific_force`, `sequent_depth` and \
`jump_head_loss`.
- Gradually varied flow: `friction_slope`, `gvf_slope`, `direct_step_length`, `profile_class`, \
`standard_step_depth` and `standard_step_profile`.
- Weirs: rectangular, V-notch, broad-crested and trapezoidal discharge, and the head of each. You \
give the weir coefficient.
- Culverts under outlet control with a full barrel: `culvert_full_flow_loss`, \
`culvert_outlet_control_headwater`, `culvert_full_flow_discharge` and \
`culvert_outlet_control_discharge`. There are no inlet-control equations and no coefficient tables.
- The functions work in `f32` and `f64`. The crate runs without the standard library (`no_std`), \
allocates no memory, uses no `unsafe` code and has `libm` as its only dependency.

## Help

Ask a question or report a fault on the [issues \
page](https://github.com/ricemath/ricemath-fluid-channel/issues).

"""
    + cp.FOOTER
    + "\n"
)

Path("README.md").write_text("\n".join(R))
Path(".scratch/progs.json").write_text(json.dumps(PROGS))

# ---------- tests ----------
dt = Path("tests/doc_examples.rs").read_text()
marker = "// BEGIN GENERATED README PROGRAMS"
if marker in dt:
    dt = dt.split(marker)[0].rstrip("\n") + "\n"
gen = [
    marker,
    """
/// The README programs run here. `println!` writes to a buffer, so a test can compare it.
mod readme_programs {
    use std::cell::RefCell;

    thread_local! {
        pub(crate) static OUT: RefCell<String> = const { RefCell::new(String::new()) };
    }

    macro_rules! println {
        ($($arg:tt)*) => {
            crate::readme_programs::OUT.with(|out| {
                let mut out = out.borrow_mut();
                out.push_str(&format!($($arg)*));
                out.push('\\n');
            })
        };
    }

    pub(crate) fn take() -> String {
        OUT.with(|out| std::mem::take(&mut *out.borrow_mut()))
    }

    /// The printed result that follows the `index`-th Rust block of the README.
    pub(crate) fn expected(index: usize) -> String {
        let readme = include_str!("../README.md");
        let mut programs = readme.split("```rust\\n").skip(1).filter(|b| b.contains("fn main()"));
        let block = programs.nth(index).expect("README block");
        let after = block.split_once("```text\\n").expect("output block").1;
        after.split("```").next().unwrap_or_default().to_string()
    }
""",
]
for i, p in enumerate(PROGS):
    ind = "".join(
        ("    " + ln if ln else ln) + "\n"
        for ln in p.replace("fn main()", "pub(crate) fn main()").rstrip("\n").split("\n")
    )
    gen.append(
        f"    pub(crate) mod p{i} {{\n"
        + "".join(("    " + ln if ln else ln) + "\n" for ln in ind.rstrip("\n").split("\n"))
        + "    }\n"
    )
gen.append("}\n")
for i in range(len(PROGS)):
    dump = ""
    if STAGE == "pass1":
        dump = (
            '    let tmp = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));\n'
            f'    std::fs::write(tmp.join("readme_out_{i}.txt"), &printed).expect("write");\n'
        )
    gen.append(f"""#[test]
fn readme_example_{i}_runs_and_prints_its_result() -> Result<(), ricemath_fluid_channel::Error> {{
    // Given README example {i}, when it runs, then it prints the block that follows it.
    readme_programs::p{i}::main()?;
    let printed = readme_programs::take();
{dump}    assert_eq!(printed, readme_programs::expected({i}));
    Ok(())
}}
""")
Path("tests/doc_examples.rs").write_text(dt + "\n" + "\n".join(gen))
print(len(PROGS), "programs")
