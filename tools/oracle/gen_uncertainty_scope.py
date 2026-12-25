"""Generate the scope inventory and 50-digit seam calculations from repository sources."""

import importlib
import re
from collections.abc import Callable
from pathlib import Path

mp = importlib.import_module("mpmath")
ROOT = Path(__file__).resolve().parents[2]


def public_functions() -> dict[str, str]:
    """Read actual public modules, excluding rustdoc signature examples."""
    result = {}
    lib = (ROOT / "src/lib.rs").read_text()
    for module in re.findall(r"^pub mod (\w+);", lib, re.MULTILINE):
        source = (ROOT / f"src/{module}.rs").read_text()
        for match in re.finditer(
            r"^pub fn (\w+).*?\{", source, re.MULTILINE | re.DOTALL
        ):
            result[f"{module}/{match[1]}"] = match[0]
    source = (ROOT / "src/float.rs").read_text().split("impl Float")[0]
    for name in re.findall(r"^    fn (\w+)\(", source, re.MULTILINE):
        result[f"Float/{name}"] = "helper"
    return result


def limits(name: str, signature: str) -> str:
    """State argument limits from the input checks and relational checks in src/."""
    module, function = name.split("/")
    common = "Finite inputs; "
    if "section: Section" in signature:
        common += "S; "
    if module == "shapes":
        if function.startswith("compound"):
            return (
                common
                + "C; y "
                + (
                    "> 0"
                    if "radius" in function or "conveyance" in function
                    else ">= 0"
                )
                + ("; n_main, n_plain, k > 0" if "conveyance" in function else "")
            )
        return common + "c > 0; y " + ("> 0" if "radius" in function else ">= 0")
    module_rules = {
        "sediment": "rho_s > rho > 0; d, g > 0; tau, theta_c >= 0"
        + ("; viscosity > 0" if function == "bedload_eb" else "")
        + "; only named arguments apply",
        "culvert": (
            "B; k, g > 0; Q or loss >= 0; outlet_depth >= 0; headwater and slope "
            "finite; discharge inverse requires headwater - outlet_depth + L slope >="
            " 0"
        ),
        "weir": (
            "width, cd, g > 0; 0 < angle < pi; side_slope >= 0; head or Q >= 0; only "
            "named arguments apply"
        ),
        "section": "0 < y <= D for circle; y > 0 otherwise",
    }
    if module in module_rules:
        return common + module_rules[module]
    rules = {
        "critical_depth": "Q, g > 0",
        "normal_depth": "Q, n, slope, k > 0; circular Q <= Qmax",
        "chezy_normal_depth": "Q, c, slope > 0; circular Q <= Qmax",
        "minimum_specific_energy": "Q, g > 0",
        "max_discharge_at_energy": "E, g > 0",
        "critical_slope": "Q, n, k, g > 0",
    }
    if function in rules:
        return common + rules[function]
    common += "0 < y <= D for circle; y > 0 otherwise; "
    rules = {
        "froude_number": "Q >= 0; g > 0",
        "manning_discharge": "n, k > 0; slope >= 0",
        "chezy_discharge": "c > 0; slope >= 0",
        "manning_roughness": "Q, slope, k > 0",
        "chezy_coefficient": "Q, slope > 0",
        "mean_boundary_shear_stress": "slope >= 0; density, g > 0",
        "specific_energy": "Q >= 0; g > 0",
        "alternate_depth": "Q, g > 0; equal-energy root must fit the circle",
        "energy_discharge": "E >= y; g > 0",
        "specific_force": "Q >= 0; g > 0",
        "sequent_depth": "Q, g > 0; equal-force root must fit the circle",
        "jump_head_loss": "Q, g > 0; sequent root must exist",
        "friction_slope": "Q >= 0; n, k > 0",
        "gvf_slope": "Q >= 0; n, k, g > 0; slope finite; Fr != 1",
        "standard_step_depth": (
            "Q, n, k, g > 0; slope finite; dx > 0 if y > yc, dx < 0 otherwise; a root"
            " must exist on the selected branch"
        ),
    }
    return common + rules.get(function, "see source input checks")


def seam_ids(name: str) -> str:
    """Link each scalar function to applicable shared mathematical and representation seams."""
    module, function = name.split("/")
    if module == "shapes":
        return (
            "B1"
            if function.startswith("compound")
            else "E0 (dry endpoint); no interior seam"
        )
    if module == "sediment":
        return "T1" if function.startswith("bedload") else "No interior seam"
    if module == "weir":
        return "E0; zero-flow branch for trapezoidal_weir_head; no interior seam"
    if module == "culvert":
        return "E0 (loss = 0 for inverses); no interior seam"
    result = "C1, C2 (circle only); E0"
    if function in {"normal_depth", "chezy_normal_depth"}:
        result += "; R1 (circle peak), R2 (bracket)"
    elif function in {
        "alternate_depth",
        "sequent_depth",
        "jump_head_loss",
        "standard_step_depth",
    }:
        result += "; R3 (critical branch); R4 (circle root feasibility)"
    elif function in {"critical_depth", "max_discharge_at_energy"}:
        result += "; R2 (half-depth/bracket switch)"
    elif function == "gvf_slope":
        result += "; R5 (critical-flow pole)"
    elif function in {"critical_slope", "minimum_specific_energy"}:
        result += "; R2 inherited through critical depth"
    return result


def circle(depth: object, *, series: bool) -> tuple:
    """D=2 circle; source polynomial coefficients interpreted as exact binary64 constants."""
    y = mp.mpf(depth)
    phi = 2 * mp.asin(mp.sqrt(y / 2))
    top = 2 * mp.sqrt(y * (2 - y))
    if series:
        source = (ROOT / "src/section.rs").read_text()
        polynomials = []
        for label in ("G_SERIES", "F_SERIES"):
            body = source.split(f"pub const {label}")[1].split("= [")[1].split("];")[0]
            coefficients = [
                mp.mpf(float(x.strip().replace("_", "")))
                for x in body.split(",")
                if x.strip()
            ]
            polynomials.append(
                sum(c * phi ** (2 * i) for i, c in enumerate(coefficients))
            )
        area = phi**3 * polynomials[0]
        moment = phi**5 * polynomials[1]
    else:
        area = phi - top / 2 * (1 - y)
        moment = mp.mpf(2) / 3 * (top / 2) ** 3 - (1 - y) * area
    return area, 2 * phi, top, moment


def derived(depth: object, *, series: bool) -> dict:
    """Propagate the circle representation seam to the direct scalar relations."""
    area, perimeter, top, moment = circle(depth, series=series)
    y = mp.mpf(depth)
    g, n, slope = mp.mpf("9.81"), mp.mpf("0.03"), mp.mpf("0.001")
    radius = area / perimeter
    fr = mp.sqrt(top / (g * area)) / area
    sf = (n / (area * radius ** (mp.mpf(2) / 3))) ** 2
    return {
        "flow_area": area,
        "wetted_perimeter": perimeter,
        "top_width": top,
        "hydraulic_radius": radius,
        "centroid_depth": moment / area,
        "manning_discharge": area / n * radius ** (mp.mpf(2) / 3) * mp.sqrt(slope),
        "chezy_discharge": 40 * area * mp.sqrt(radius * slope),
        "manning_roughness": area * radius ** (mp.mpf(2) / 3) * mp.sqrt(slope),
        "chezy_coefficient": 1 / (area * mp.sqrt(radius * slope)),
        "mean_boundary_shear_stress": 1000 * g * radius * slope,
        "froude_number": fr,
        "specific_energy": y + 1 / (2 * g * area**2),
        "specific_force": 1 / (g * area) + moment,
        "friction_slope": sf,
        "gvf_slope": (slope - sf) / (1 - fr**2),
        "energy_discharge": area * mp.sqrt(2 * g * (3 - y)),
    }


def compound(depth: object, *, over: bool) -> dict:
    """One-sided continuations at bank height 1, b=3,z=1,left=4,right=2."""
    y = mp.mpf(depth)
    low = mp.mpf(1) if over else y
    excess = y - 1 if over else mp.mpf(0)
    am = (3 + low) * low + 5 * excess
    pm = 3 + 2 * mp.sqrt(2) * low
    ap, pp = (6 * excess, 6 + 2 * excess) if over else (mp.mpf(0), mp.mpf(0))
    area, perimeter = am + ap, pm + pp
    n1, n2 = mp.mpf("0.03"), mp.mpf("0.06")
    dcm = am / n1 * (am / pm) ** (mp.mpf(2) / 3)
    if over:
        dcm += ap / n2 * (ap / pp) ** (mp.mpf(2) / 3)
    scm = area ** (mp.mpf(5) / 3) / (
        pm * n1 ** mp.mpf("1.5") + pp * n2 ** mp.mpf("1.5")
    ) ** (mp.mpf(2) / 3)
    return {
        "compound_flow_area": area,
        "compound_wetted_perimeter": perimeter,
        "compound_top_width": 11 if over else 3 + 2 * y,
        "compound_hydraulic_radius": area / perimeter,
        "compound_conveyance_dcm": dcm,
        "compound_conveyance_scm": scm,
    }


def seam_rows(
    label: str,
    x: object,
    left: Callable[[object], dict],
    right: Callable[[object], dict],
) -> list[str]:
    """Differentiate one-sided analytic continuations, report steps and classify by output sigma."""
    rows = []
    for name in left(x):
        lo, hi = left(x)[name], right(x)[name]
        dl = mp.diff(lambda t, n=name: left(t)[n], x)
        # The floodplain term is x^(5/3); its right derivative is exactly zero at zero.
        if label == "B1" and name == "compound_conveyance_dcm":
            dl_right = mp.diff(
                lambda t: (
                    (4 + 5 * (t - 1)) ** (mp.mpf(5) / 3)
                    / (mp.mpf("0.03") * (3 + 2 * mp.sqrt(2)) ** (mp.mpf(2) / 3))
                ),
                x,
            )
        else:
            dl_right = mp.diff(lambda t, n=name: right(t)[n], x)
        step = hi - lo
        sigma = max(abs(lo), abs(hi), mp.mpf("1e-10")) / 100
        kind = "corner" if abs(step) <= sigma / 100 else "jump"
        cells = [
            label,
            name,
            *(mp.nstr(v, 12) for v in (x, step, dl, dl_right, sigma)),
            kind,
        ]
        rows.append("| " + " | ".join(cells) + " |")
    return rows


def main() -> None:
    """Write the inventory and seam report; never call the Rust library."""
    lines = [
        "# Scope of uncertain numbers",
        "",
        "Generated by `python3 -I tools/oracle/gen_uncertainty_scope.py` from `src/`.",
        (
            f"Calculations use mpmath {mp.__version__}, 50 decimal digits; "
            "displayed numbers have 12 significant digits."
        ),
        (
            "This is a proposal for future number types. Existing plain calls keep "
            "their signatures and bits."
        ),
        "",
        "## Limits and table key",
        "",
        (
            "Every limit includes finite inputs and a finite representable result. A "
            "domain boundary gives an error beyond the valid side; it has no "
            "two-sided value step."
        ),
        (
            "S: rectangle width > 0; trapezoid bottom_width > 0, side_slope >= 0; "
            "triangle side_slope > 0; circle diameter D > 0."
        ),
        (
            "C: compound bottom_width and bank_height > 0; side_slope and both "
            "floodplain widths >= 0."
        ),
        "B: barrel diameter, or span and rise, > 0; length and entrance_loss >= 0; n > 0.",
        (
            "Q is discharge, y depth, E energy, d grain diameter, rho_s sediment "
            "density, rho water density; n, c, k are the named roughness, Chezy and "
            "unit inputs."
        ),
        (
            "A scalar return alone does not make an array-input function eligible. "
            "Small records of numbers would be eligible; the current public API has "
            "none."
        ),
        "",
        "| Function | Decision | Input limits | Seams |",
        "|---|---|---|---|",
    ]
    for name, signature in sorted(public_functions().items()):
        function = name.split("/")[1]
        reason = None
        if name.startswith("Float/"):
            reason = "helper: sealed floating-point operations"
        elif function == "batch_kernel":
            reason = "helper: returns a kernel name"
        elif "batch" in function:
            reason = "batch: takes slices; SIMD dispatch shares these entry points"
        elif function in {"standard_step_profile", "direct_step_length"}:
            reason = (
                "arrays: caller profile buffers"
                if function == "standard_step_profile"
                else "arrays: fixed depth pair and integer step count"
            )
        elif function == "profile_class":
            reason = "exact: returns a discrete Profile enum"
        if reason:
            lines.append(f"| `{name}` | out: {reason} | See source | Not applicable |")
        else:
            lines.append(
                f"| `{name}` | in scope | {limits(name, signature)} | {seam_ids(name)} |"
            )
    lines += [
        "",
        "## Shared seams",
        "",
        (
            "The table refers to these shared seams, including seams inherited "
            "through called functions. Section and barrel variants are discrete "
            "caller choices, not real input seams. There are no coefficient tables or"
            " callbacks in the scalar API."
        ),
        "",
        (
            "C1: circle half-angle phi = 1, y = D(1-cos(1))/2: the area and moment "
            "change from source Taylor polynomials to closed forms. The rows below "
            "use the actual binary64 source coefficients. The perimeter and width are"
            " unchanged; derived calls inherit the area/moment step. The rule also "
            "applies when a root solver evaluates that geometry."
        ),
        (
            "C2: circle y = D/2: half-angle computation changes between complementary"
            " asin forms. Both equal pi/2, with derivative 2/D. Value step 0, equal "
            "physical slopes; corner by the stated rule (smooth special case). This "
            "switch does not introduce a physical jump."
        ),
        (
            "B1: compound y = bank_height. The exact bank uses the lower branch. "
            "Floodplain widths enter the perimeter and top width only above the bank."
            " Area and DCM are continuous, while radius and SCM inherit a perimeter "
            "jump. With zero floodplain widths these jumps vanish; with only one "
            "positive width the outer-wall slope is 1 instead of 2. A width crossing "
            "zero at positive overbank depth also adds one outer wall of height y-h: "
            "perimeter step y-h, area/top-width step 0, perimeter width-slopes 0/1. "
            "Radius and conveyance follow the same formulas. Width zero is a domain "
            "endpoint, so its negative side is inadmissible."
        ),
        (
            "T1: sediment theta = theta_c. MPM uses zero below and "
            "8(theta-theta_c)^(3/2) above: value step 0, slopes 0/0. EB uses zero "
            "below but 40 fall theta^3 above: nonzero step when theta_c > 0. Source: "
            "src/sediment.rs moving, bedload_mpm, bedload_eb."
        ),
        (
            "R1: circular normal-depth inverse returns the rising root only, up to "
            "source ratios 0.9381812161606071 (Manning) and 0.9497138452372379 "
            "(Chezy). At the physical Q maximum the inverse slope diverges; above the"
            " implemented peak it returns an error. There is no other valid branch to"
            " classify as a finite jump."
        ),
        (
            "R2: solver bracket switches (unit-depth target for normal depth; half "
            "diameter for circular critical depth and maximum discharge; trapezoid "
            "initial estimate). They solve the same equation on both sides: exact "
            "value step 0 and identical implicit slopes 1/f'(root), scaled by the "
            "target derivative. The shared Illinois/bisection solver also switches "
            "arithmetic at brackets, endpoint equality, safeguarding and stopping "
            "tolerances. These are finite precision convergence decisions, not "
            "hydraulic regimes; exact roots have zero step. Result-bit pins cover the"
            " implemented paths at the listed sample points."
        ),
        (
            "R3: alternate and nonrectangular sequent depths switch the other-root "
            "bracket at y=yc. The two roots merge: value step 0, both derivatives -1 "
            "with respect to starting depth at fixed Q and section. Jump loss swaps "
            "low/high and applies an absolute value: value step 0, slopes 0/0 at yc "
            "(corner, smooth first derivative). Standard step restricts the sign of "
            "dx to its branch, so crossing yc at fixed nonzero dx is a domain "
            "boundary, not a finite two-sided step."
        ),
        (
            "R4: a circular alternate, sequent or standard-step root reaching D loses"
            " feasibility outside its bracket. Value tends to D on the valid side, "
            "then error; no two-sided finite step or slope. Standard-step branch "
            "feasibility also ends where its residual at yc exceeds its target."
        ),
        (
            "R5: gvf_slope = (S-Sf)/(1-Fr^2). At Fr=1 the code gives NoValue. "
            "Generally both sides diverge with opposite signs: pole, not a finite "
            "corner/jump. A simultaneous zero numerator requires a separate limiting "
            "path and still gives an error at the exact point."
        ),
        (
            "E0: domain endpoints and square-root/power endpoints. Weir forward calls"
            " at head=0 have value 0 and right slope 0; inverse weir heads at Q=0 "
            "have value 0 and infinite right slope. Culvert loss at Q=0 has slope 0; "
            "inverse discharge at loss=0 has infinite right slope. Energy-discharge "
            "at E=y has value 0 and infinite right E slope. Parabolic area at y=0 has"
            " right slope 0; width and perimeter have infinite right slope. Hydraulic"
            " radius requires positive depth. Slope=0 is allowed for forward uniform "
            "flow; discharge has an infinite right slope while shear is linear. "
            "Circle y=D has width 0 and unbounded width/perimeter slopes. Invalid or "
            "overflowing arithmetic returns errors; no negative-side extrapolation is"
            " treated as a finite seam."
        ),
        "",
        "## Calculated one-sided values",
        "",
        (
            "Step means right limit minus left limit. Slopes are with respect to the "
            "varied input; all other inputs stay fixed. A corner means abs(step) <= "
            "0.01 sigma, including smooth joins. A jump means a larger step. Sigma is"
            " an explicit illustrative output standard deviation, not a promise about"
            " callers: 1% of the larger limiting magnitude (floor 1e-12). A caller "
            "with a smaller sigma must reclassify. These numbers describe formula "
            "limits, not a bound on every rounding error in f32/f64."
        ),
        (
            "Circle: D=2, Q=1, g=9.81, n=0.03, k=1, S=0.001, Chezy c=40, "
            "density=1000, fixed E=3. Compound: "
            "b=3,z=1,h=1,left=4,right=2,n_main=0.03,n_plain=0.06,k=1. All use "
            "consistent SI units."
        ),
        "",
        (
            "| Seam | Function | Input | Step | Left slope | Right slope | Typical "
            "sigma | Result |"
        ),
        "|---|---|---|---|---|---|---|---|",
    ]
    boundary = 1 - mp.cos(1)
    lines += seam_rows(
        "C1",
        boundary,
        lambda y: derived(y, series=True),
        lambda y: derived(y, series=False),
    )
    lines += seam_rows(
        "C2",
        mp.mpf(1),
        lambda y: derived(y, series=False),
        lambda y: derived(y, series=False),
    )
    lines += seam_rows(
        "B1",
        mp.mpf(1),
        lambda y: compound(y, over=False),
        lambda y: compound(y, over=True),
    )
    rho_s, rho, diameter, gravity, theta_c, viscosity = map(
        mp.mpf, ("2650", "1000", "0.001", "9.81", "0.047", "0.000001")
    )
    tau = theta_c * (rho_s - rho) * gravity * diameter
    a = 36 * (viscosity / diameter) ** 2 / (gravity * diameter * ((rho_s - rho) / rho))
    two_thirds = mp.mpf(2) / 3
    fall = two_thirds / (mp.sqrt(two_thirds + a) + mp.sqrt(a))
    scale = diameter * mp.sqrt((rho_s - rho) / rho * gravity * diameter)
    lines += seam_rows(
        "T1",
        tau,
        lambda _: {"bedload_eb": mp.mpf(0)},
        lambda t: {
            "bedload_eb": 40
            * fall
            * (t / ((rho_s - rho) * gravity * diameter)) ** 3
            * scale
        },
    )
    lines += [
        "| T1 | bedload_mpm | " + mp.nstr(tau, 12) + " | 0 | 0 | 0 | 1e-6 | corner |",
        "",
        (
            "The root-branch identities above hold for every smooth section: "
            "differentiating F(y_other)=F(y) and taking the merging-root limit gives "
            "-1. At C1 a root-based function can inherit the small representation "
            "step; its size is conditioned by 1/F'(root) and can be amplified without"
            " bound near a double root. It is therefore not assigned a universal "
            "corner classification. Normal-depth peak, critical-root feasibility and "
            "GVF poles need a caller-specific uncertainty analysis rather than a "
            "fixed two-sided sigma."
        ),
        "",
        "## Plain calls and C entry points",
        "",
        (
            "The C wrappers expose the same formulas in f64 and f32; their numeric "
            "inputs inherit the matching Rust limits and seams. Output pointers, "
            "status/error helpers, version helpers and array/batch entry points are "
            "outside this proposal. Both C headers and Rust declarations are pinned "
            "by tests/plain_api_unchanged.rs; its header gives the explicit "
            "regeneration command. The scope coverage test checks every public Rust "
            "function and Float method against the table above."
        ),
        "",
        (
            "No library source, coefficient choice, design-code factor or caller "
            "uncertainty distribution changes here."
        ),
    ]
    (ROOT / "docs/uncertainty-scope.md").write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    with mp.workdps(50):
        main()
