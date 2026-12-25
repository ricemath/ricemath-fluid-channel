"""Generates the Measured overloads and the Propagate methods of the Java binding.

It reads the binary64 plain methods of the FluidChannel.java binding file and rewrites the block
between the two GENERATED markers of the same file. Run it from the repository root:
python3 tools/gen_java_propagate.py (standard library only).
"""

import re
import sys
from collections.abc import Iterator
from pathlib import Path

PATH = Path("java/src/main/java/com/ricemath/fluidchannel/FluidChannel.java")
BEGIN = "    // BEGIN GENERATED PROPAGATE (tools/gen_java_propagate.py)"
END = "    // END GENERATED PROPAGATE"
# Group 1: the weirs and the section functions that do not run a section-and-reach struct.
GROUP = [
    "rectangularWeirDischarge",
    "vNotchWeirDischarge",
    "broadCrestedWeirDischarge",
    "rectangularWeirHead",
    "trapezoidalWeirDischarge",
    "trapezoidalWeirHead",
    "vNotchWeirHead",
    "flowArea",
    "wettedPerimeter",
    "topWidth",
    "hydraulicRadius",
    "centroidDepth",
    "froudeNumber",
    "criticalDepth",
    "specificEnergy",
    "alternateDepth",
    "specificForce",
    "jumpHeadLoss",
    "minimumSpecificEnergy",
    "energyDischarge",
    "maxDischargeAtEnergy",
    # Group 2 (the first 15 of the 30 missing functions, in the order of docs/uncertainty-scope.md;
    # sequent_depth has no _propagate entry point in the C header, so it is not in this part).
    "culvertFullFlowDischarge",
    "culvertFullFlowLoss",
    "culvertOutletControlDischarge",
    "culvertOutletControlHeadwater",
    "frictionSlope",
    "gvfSlope",
    "chezyNormalDepth",
    "normalDepth",
    "bedloadEb",
    "bedloadMpm",
    "criticalShearStress",
    "shieldsParameter",
    "compoundConveyanceDcm",
    "compoundConveyanceScm",
    # Group 3 (the 15 that remain; sequent_depth has no _propagate entry point in the C header).
    "compoundFlowArea",
    "compoundWettedPerimeter",
    "compoundTopWidth",
    "compoundHydraulicRadius",
    "parabolaArea",
    "parabolaWettedPerimeter",
    "parabolaTopWidth",
    "parabolaHydraulicRadius",
    "standardStepDepth",
    "chezyCoefficient",
    "chezyDischarge",
    "criticalSlope",
    "manningDischarge",
    "manningRoughness",
    "meanBoundaryShearStress",
]
# Functions with no plain Java method: name -> (first doc line, [(parameter, doc)]).
SEDIMENT = [
    ("sedimentDensity", "sediment grain density, in mass per volume"),
    ("waterDensity", "water density, in mass per volume"),
    ("grainDiameter", "grain diameter, in length units"),
    ("g", "gravity, in length per time squared"),
]
COMPOUND = [
    ("bottomWidth", "bottom width of the main channel, in length units"),
    ("sideSlope", "side slope of the main channel, no unit"),
    ("bankHeight", "bank height, in length units"),
    ("leftWidth", "width of the left plain, in length units"),
    ("rightWidth", "width of the right plain, in length units"),
    ("depth", "water depth, in length units"),
    ("nMain", "Manning roughness of the main channel, above 0"),
    ("nPlain", "Manning roughness of the plains, above 0"),
    ("k", "unit factor of the Manning equation (1 for SI)"),
]
PARABOLA = [
    ("c", "shape coefficient of the parabola, above 0"),
    ("depth", "water depth, in length units"),
]
COMPOUND6 = COMPOUND[:6]
TAU = ("shearStress", "bed shear stress, in force per area")
THETA = ("criticalShields", "critical Shields parameter, no unit")
VISC = ("viscosity", "kinematic viscosity, in length squared per time")
RATE = "bed-load rate, in volume per unit of time and width."
EXTRA = {
    "shieldsParameter": ("Shields parameter, no unit.", [TAU, *SEDIMENT]),
    "criticalShearStress": ("Critical bed shear stress in force per area.", [THETA, *SEDIMENT]),
    "bedloadMpm": ("Meyer-Peter and Mueller " + RATE, [TAU, THETA, *SEDIMENT]),
    "bedloadEb": ("Engelund and Hansen " + RATE, [TAU, THETA, *SEDIMENT, VISC]),
    "compoundConveyanceDcm": ("Divided-channel conveyance of a compound section.", COMPOUND),
    "compoundConveyanceScm": ("Single-channel conveyance of a compound section.", COMPOUND),
    "compoundFlowArea": ("Flow area of a compound section.", COMPOUND6),
    "compoundWettedPerimeter": ("Wetted perimeter of a compound section.", COMPOUND6),
    "compoundTopWidth": ("Top width of a compound section.", COMPOUND6),
    "compoundHydraulicRadius": ("Hydraulic radius of a compound section.", COMPOUND6),
    "parabolaArea": ("Flow area of a parabolic section.", PARABOLA),
    "parabolaWettedPerimeter": ("Wetted perimeter of a parabolic section.", PARABOLA),
    "parabolaTopWidth": ("Top width of a parabolic section.", PARABOLA),
    "parabolaHydraulicRadius": ("Hydraulic radius of a parabolic section.", PARABOLA),
}
METHOD = re.compile(
    r"    /\*\*\n((?:     \*.*\n)+?)     \*/\n"
    r"    public static double (\w+)\(([^)]*)\) \{",
)
THROWS = (
    "     * @throws FluidChannelException when the library rejects an input"
    " or the output is unavailable\n     */\n"
)
RESULT = "     * @return the value, standard deviation, gradient and warnings\n"


def snake(name: str) -> str:
    """Return the C name of a Java method name."""
    return re.sub(r"([A-Z])", lambda m: "_" + m.group(1).lower(), name)


def methods(text: str) -> Iterator[tuple[str, str, str]]:
    """Yield the name, doc comment and parameters of each plain double method."""
    for m in METHOD.finditer(text):
        yield m.group(2), m.group(1), m.group(3)


def doc_params(doc: str) -> tuple[str, dict[str, str]]:
    """Return the first doc line and the parameter docs."""
    out = {}
    for line in doc.splitlines():
        m = re.match(r"     \* @param (\w+) (.*)", line)
        if m:
            out[m.group(1)] = m.group(2)
    first = doc.splitlines()[0].replace("     * ", "").strip()
    return first, out


def emit(name: str, doc: str, params: str) -> str:
    """Return the Java text of the Measured overload and the Propagate method."""
    first, pdoc = doc_params(doc)
    plist = [p.split() for p in params.split(", ")]
    section = [p for p in plist if p[0] in ("Section", "Culvert")]
    sv = section[0][1] if section else "section"
    st = section[0][0] if section else "Section"
    sdoc = "the channel shape" if st == "Section" else "the culvert"
    reach = any(p[0] == "Reach" for p in plist)
    scalars = [p[1] for p in plist if p[0] == "double"]
    c = snake(name)
    names = ", ".join(f'"{snake(s)}"' for s in scalars)
    lines = []
    # Measured overload
    mparams = ", ".join(
        f"Measured{p[0]} {p[1]}" if p[0] in ("Section", "Culvert", "Reach") else "Measured " + p[1]
        for p in plist
    )
    sec_call = f"{sv}.{sv}(), " if section else ""
    if reach:
        sec_call += "reach.reach(), "
    vals = ", ".join(s + ".value()" for s in scalars)
    sds = ", ".join(s + ".stdDev()" for s in scalars)
    sd_expr = f"{sv}.stdDevs({sds})" if section else f"new double[] {{{sds}}}"
    if reach:
        sd_expr = f"reach.stdDevs({sv}.stdDevs(), {sds})"
    lines.append(
        f"    /**\n     * {first} Measured form: the result carries the propagated"
        " standard deviation.\n     *\n",
    )
    if section:
        lines.append(f"     * @param {sv} {sdoc} with measured dimensions\n")
    if reach:
        lines.append("     * @param reach the reach data with measured fields\n")
    lines.extend(f"     * @param {s} {pdoc[s].rstrip('.')} as a measured number\n" for s in scalars)
    lines.extend(
        (
            RESULT,
            THROWS,
            f"    public static UncertainResult {name}({mparams}) {{\n",
            (
                f"        return {name}Propagate({sec_call}new double[] {{{vals}}}, {sd_expr}, null);\n"
                "    }\n\n"
            ),
        )
    )
    # Propagate
    sec_decl = f"{st} {sv}, " if section else ""
    sec_name = sv if section else "null"
    if reach:
        sec_decl += "Reach reach, "
        sec_name += ", reach"
    lines.append(f"    /**\n     * {first} Array form of the propagation.\n     *\n")
    if section:
        lines.append(f"     * @param {sv} {sdoc}\n")
    lines.extend(
        (
            *(["     * @param reach the reach data\n"] if reach else []),
            "     * @param values the scalar inputs in plain-call order\n",
            (
                "     * @param stdDev the standard deviations: the section dimensions first,"
                " then the scalar inputs\n"
            ),
            "     * @param corr the correlation matrix, or null for independent inputs\n",
            RESULT,
            THROWS,
            (
                f"    public static UncertainResult {name}Propagate({sec_decl}double[] values,"
                " double[] stdDev, double[][] corr) {\n"
            ),
            (
                f'        return Native.propagate("{c}", {sec_name}, values, new String[] {{{names}}},'
                " stdDev, corr);\n    }\n\n"
            ),
        )
    )
    return "".join(lines)


def main() -> None:
    """Rewrite the generated block of the binding file."""
    text = PATH.read_text()
    found = {n: (d, p) for n, d, p in methods(text)}
    for n, (first, plist) in EXTRA.items():
        doc = f"     * {first}\n" + "".join(f"     * @param {p} {d}\n" for p, d in plist)
        found[n] = (doc, ", ".join(f"double {p}" for p, _ in plist))
    body = "".join(emit(n, *found[n]) for n in GROUP)
    block = BEGIN + "\n\n" + body.rstrip("\n") + "\n\n" + END + "\n"
    if BEGIN in text:
        head, rest = text.split(BEGIN, 1)
        _, tail = rest.split(END + "\n", 1)
        text = head + block + tail
    else:
        i = text.rindex("}")
        text = text[:i] + "\n" + block + "}\n"
    PATH.write_text(text)
    print(f"wrote {len(GROUP)} methods")


if __name__ == "__main__":
    sys.exit(main())
