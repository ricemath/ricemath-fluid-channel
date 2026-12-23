"""One-time edit: list the part 3 `_u` names in go/weir_test.go and docs/pages/functions.md."""

from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
NAMES = [
    "compound_conveyance_dcm",
    "compound_conveyance_scm",
    "manning_discharge",
    "chezy_discharge",
    "critical_slope",
    "manning_roughness",
    "chezy_coefficient",
    "mean_boundary_shear_stress",
]
OTHERS = [
    "standard_step_depth",
    "rectangular_weir_discharge",
    "v_notch_weir_discharge",
    "broad_crested_weir_discharge",
    "rectangular_weir_head",
    "trapezoidal_weir_discharge",
    "trapezoidal_weir_head",
    "v_notch_weir_head",
]


def main() -> None:
    """Apply both edits."""
    p = ROOT / "go/weir_test.go"
    s = p.read_text()
    add = "".join(f'\t"{n}_u",\n\t"{n}_propagate",\n' for n in NAMES)
    head = "var pendingGo = []string{\n"
    p.write_text(s.replace(head, head + add, 1))
    p = ROOT / "docs/pages/functions.md"
    lines = p.read_text().split("\n")
    names = ", ".join(f"`{n}_u`" for n in NAMES + OTHERS)
    txt = (
        "Functions of the modules `shapes`, `step`, `uniform` and `weir` with this form: "
        + names
        + ". Each also has a `_propagate` form with the full gradient. The warning "
        "`near_limit` names an input that is within 2 standard deviations of its range "
        "limit. A result whose slope for an input with a standard deviation above 0 is "
        "infinite (a head or slope of 0 under a square root) is unavailable, with the "
        "name of the input."
    )
    lines[709:709] = ["", txt]
    p.write_text("\n".join(lines))


if __name__ == "__main__":
    main()
