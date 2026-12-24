#!/usr/bin/env python3
"""Generates the Measured overloads and the Propagate methods of the Java binding.

It reads the binary64 plain methods of java/src/main/java/com/ricemath/fluidchannel/FluidChannel.java
and rewrites the block between the two GENERATED markers of the same file. Run it from the
repository root: python3 tools/gen_java_propagate.py (standard library only).
"""
import re
import sys
from pathlib import Path

PATH = Path("java/src/main/java/com/ricemath/fluidchannel/FluidChannel.java")
BEGIN = "    // BEGIN GENERATED PROPAGATE (tools/gen_java_propagate.py)"
END = "    // END GENERATED PROPAGATE"
# Group 1: the weirs and the section functions that do not run a section-and-reach struct.
GROUP = [
    "rectangularWeirDischarge", "vNotchWeirDischarge", "broadCrestedWeirDischarge", "rectangularWeirHead",
    "trapezoidalWeirDischarge", "trapezoidalWeirHead", "vNotchWeirHead",
    "flowArea", "wettedPerimeter", "topWidth", "hydraulicRadius", "centroidDepth", "froudeNumber",
    "criticalDepth", "specificEnergy", "alternateDepth", "specificForce", "jumpHeadLoss",
    "minimumSpecificEnergy", "energyDischarge", "maxDischargeAtEnergy",
]


def snake(name):
    return re.sub(r"([A-Z])", lambda m: "_" + m.group(1).lower(), name)


def methods(text):
    pat = re.compile(r"    /\*\*\n((?:     \*.*\n)+?)     \*/\n    public static double (\w+)\(([^)]*)\) \{")
    for m in pat.finditer(text):
        yield m.group(2), m.group(1), m.group(3)


def doc_params(doc):
    out = {}
    for line in doc.splitlines():
        m = re.match(r"     \* @param (\w+) (.*)", line)
        if m:
            out[m.group(1)] = m.group(2)
    first = doc.splitlines()[0].replace("     * ", "").strip()
    return first, out


def emit(name, doc, params):
    first, pdoc = doc_params(doc)
    plist = [p.split() for p in params.split(", ")]
    section = [p for p in plist if p[0] == "Section"]
    scalars = [p[1] for p in plist if p[0] == "double"]
    c = snake(name)
    names = ", ".join('"%s"' % snake(s) for s in scalars)
    lines = []
    sec_arg = "section, " if section else ""
    sec_doc = "     * @param section the channel shape\n" if section else ""
    # Measured overload
    mparams = ", ".join(("MeasuredSection section" if p[0] == "Section" else "Measured " + p[1]) for p in plist)
    vals = ", ".join(s + ".value()" for s in scalars)
    sds = ", ".join(s + ".stdDev()" for s in scalars)
    sd_expr = ("section.stdDevs(%s)" % sds) if section else "new double[] {%s}" % sds
    lines.append("    /**\n     * %s Measured form: the result carries the propagated standard deviation.\n     *\n" % first)
    if section:
        lines.append("     * @param section the channel shape with measured dimensions\n")
    for s in scalars:
        lines.append("     * @param %s %s as a measured number\n" % (s, pdoc[s].rstrip(".")))
    lines.append("     * @return the value, standard deviation, gradient and warnings\n")
    lines.append("     * @throws FluidChannelException when the library rejects an input or the output is unavailable\n     */\n")
    lines.append("    public static UncertainResult %s(%s) {\n" % (name, mparams))
    lines.append("        return %sPropagate(%snew double[] {%s}, %s, null);\n    }\n\n" % (
        name, "section.section(), " if section else "", vals, sd_expr))
    # Propagate
    lines.append("    /**\n     * %s Array form of the propagation.\n     *\n" % first)
    if section:
        lines.append("     * @param section the channel shape\n")
    lines.append("     * @param values the scalar inputs in plain-call order\n")
    lines.append("     * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs\n")
    lines.append("     * @param corr the correlation matrix, or null for independent inputs\n")
    lines.append("     * @return the value, standard deviation, gradient and warnings\n")
    lines.append("     * @throws FluidChannelException when the library rejects an input or the output is unavailable\n     */\n")
    lines.append("    public static UncertainResult %sPropagate(%sdouble[] values, double[] stdDev, double[][] corr) {\n" % (
        name, "Section section, " if section else ""))
    lines.append('        return Native.propagate("%s", %s, values, new String[] {%s}, stdDev, corr);\n    }\n\n' % (
        c, "section" if section else "null", names))
    return "".join(lines)


def main():
    text = PATH.read_text()
    found = {n: (d, p) for n, d, p in methods(text)}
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
    print("wrote %d methods" % len(GROUP))


if __name__ == "__main__":
    sys.exit(main())
