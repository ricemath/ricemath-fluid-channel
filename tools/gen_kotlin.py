"""Write the Kotlin wrapper files, the list of missing functions and the function table.

The wrappers come from the public methods of the Java class FluidChannel. Run with --check to
compare the files on disk with the new text without a write.
"""

import re
import sys
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
JAVA_FILE = ROOT / "java/src/main/java/com/ricemath/fluidchannel/FluidChannel.java"
HEADERS = [
    ROOT / "capi/include/ricemath_fluidchannel.h",
    ROOT / "capi/include/ricemath_fluidchannel_expansion.h",
    ROOT / "capi/include/ricemath_fluid_channel_uncertain.h",
]
FUNCTIONS_MD = ROOT / "docs/pages/functions.md"
KOTLIN_DIR = ROOT / "kotlin/src/main/kotlin/com/ricemath/fluidchannel/kotlin"
TSV_FILE = ROOT / "kotlin/not-in-this-package.tsv"
PAGE_FILE = ROOT / "kotlin/README.md"
START = "<!-- functions:start -->"
END = "<!-- functions:end -->"
PREFIX = "rm_fluidchannel_"
BANNER = "// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.\n"
GRAVITY = "9.80665"

KOTLIN_TYPES = {
    "double": "Double",
    "float": "Float",
    "int": "Int",
    "double[]": "DoubleArray",
    "float[]": "FloatArray",
    "double[][]": "Array<DoubleArray>?",
    "String": "String",
}
JAVA_CLASSES = {
    "Section", "Reach", "Culvert", "Measured", "MeasuredSection", "MeasuredCulvert",
    "MeasuredReach", "UncertainResult", "ProfileClass",
}

SUPPORT_TEXT = """@file:JvmName("Support")

package com.ricemath.fluidchannel.kotlin

import com.ricemath.fluidchannel.Culvert
import com.ricemath.fluidchannel.Measured
import com.ricemath.fluidchannel.MeasuredCulvert
import com.ricemath.fluidchannel.MeasuredReach
import com.ricemath.fluidchannel.MeasuredSection
import com.ricemath.fluidchannel.Reach
import com.ricemath.fluidchannel.Section
import com.ricemath.fluidchannel.UncertainResult

/**
 * A result with a standard deviation.
 *
 * @property value the result
 * @property stdDev the standard deviation of the result
 * @property gradient the derivative of the result with respect to each input
 * @property warnings the notes of the library, for example `near_limit` with an input name
 */
data class Reading(
    val value: Double,
    val stdDev: Double,
    val gradient: List<Double>,
    val warnings: List<String>,
)

/**
 * Reads the fields of an uncertain result.
 *
 * @return the reading
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library has no result
 */
fun UncertainResult.reading(): Reading =
    Reading(value(), stdDev(), gradient().toList(), warnings())

/**
 * Makes a number with a standard deviation.
 *
 * @param value the number
 * @param stdDev the standard deviation, 0 or more
 * @return the measured number
 */
fun measured(value: Double, stdDev: Double = 0.0): Measured = Measured(value, stdDev)

/**
 * Makes a rectangular section.
 *
 * @param width the bottom width, in length units
 * @return the section
 */
fun rectangle(width: Double): Section = Section.rectangle(width)

/**
 * Makes a trapezoidal section.
 *
 * @param bottomWidth the bottom width, in length units
 * @param sideSlope the horizontal run for one unit of rise, no unit
 * @return the section
 */
fun trapezoid(bottomWidth: Double, sideSlope: Double): Section =
    Section.trapezoid(bottomWidth, sideSlope)

/**
 * Makes a triangular section.
 *
 * @param sideSlope the horizontal run for one unit of rise, no unit
 * @return the section
 */
fun triangle(sideSlope: Double): Section = Section.triangle(sideSlope)

/**
 * Makes a circular section.
 *
 * @param diameter the diameter, in length units
 * @return the section
 */
fun circle(diameter: Double): Section = Section.circle(diameter)

/**
 * Makes a reach for the standard step method.
 *
 * @param discharge the discharge, in volume per time
 * @param n the Manning roughness
 * @param slope the bed slope
 * @param k the unit factor of the Manning equation (1 for SI)
 * @param g the gravity, in length per time squared
 * @return the reach
 */
fun reach(
    discharge: Double,
    n: Double,
    slope: Double,
    k: Double = 1.0,
    g: Double = GRAVITY_SI,
): Reach = Reach(discharge, n, slope, k, g)

/**
 * Makes a circular culvert.
 *
 * @param diameter the barrel diameter
 * @param length the barrel length
 * @param n the Manning roughness
 * @param entranceLoss the entrance loss coefficient
 * @return the culvert
 */
fun circularCulvert(diameter: Double, length: Double, n: Double, entranceLoss: Double): Culvert =
    Culvert.circular(diameter, length, n, entranceLoss)

/**
 * Makes a box culvert.
 *
 * @param span the barrel width
 * @param rise the barrel height
 * @param length the barrel length
 * @param n the Manning roughness
 * @param entranceLoss the entrance loss coefficient
 * @return the culvert
 */
fun boxCulvert(
    span: Double,
    rise: Double,
    length: Double,
    n: Double,
    entranceLoss: Double,
): Culvert =
    Culvert.box(span, rise, length, n, entranceLoss)

/**
 * Makes a rectangular section of measured numbers.
 *
 * @param width the measured bottom width
 * @return the measured section
 */
fun measuredRectangle(width: Measured): MeasuredSection = MeasuredSection.rectangle(width)

/**
 * Makes a trapezoidal section of measured numbers.
 *
 * @param bottomWidth the measured bottom width
 * @param sideSlope the measured side slope
 * @return the measured section
 */
fun measuredTrapezoid(bottomWidth: Measured, sideSlope: Measured): MeasuredSection =
    MeasuredSection.trapezoid(bottomWidth, sideSlope)

/**
 * Makes a triangular section of measured numbers.
 *
 * @param sideSlope the measured side slope
 * @return the measured section
 */
fun measuredTriangle(sideSlope: Measured): MeasuredSection = MeasuredSection.triangle(sideSlope)

/**
 * Makes a circular section of measured numbers.
 *
 * @param diameter the measured diameter
 * @return the measured section
 */
fun measuredCircle(diameter: Measured): MeasuredSection = MeasuredSection.circle(diameter)

/**
 * Makes a circular culvert of measured numbers.
 *
 * @param diameter the measured diameter
 * @param length the measured length
 * @param n the measured Manning roughness
 * @param entranceLoss the measured entrance loss coefficient
 * @return the measured culvert
 */
fun measuredCircularCulvert(
    diameter: Measured,
    length: Measured,
    n: Measured,
    entranceLoss: Measured,
): MeasuredCulvert = MeasuredCulvert.circular(diameter, length, n, entranceLoss)

/**
 * Makes a box culvert of measured numbers.
 *
 * @param span the measured width
 * @param rise the measured height
 * @param length the measured length
 * @param n the measured Manning roughness
 * @param entranceLoss the measured entrance loss coefficient
 * @return the measured culvert
 */
fun measuredBoxCulvert(
    span: Measured,
    rise: Measured,
    length: Measured,
    n: Measured,
    entranceLoss: Measured,
): MeasuredCulvert = MeasuredCulvert.box(span, rise, length, n, entranceLoss)

/**
 * Makes a reach of measured numbers.
 *
 * @param discharge the measured discharge
 * @param n the measured Manning roughness
 * @param slope the measured bed slope
 * @param k the measured unit factor (exactly 1 for SI by default)
 * @param g the measured gravity (exactly the standard value by default)
 * @return the measured reach
 */
fun measuredReach(
    discharge: Measured,
    n: Measured,
    slope: Measured,
    k: Measured = Measured.exact(1.0),
    g: Measured = Measured.exact(GRAVITY_SI),
): MeasuredReach = MeasuredReach(discharge, n, slope, k, g)

/** The standard gravity in SI units, in metres per second squared. */
const val GRAVITY_SI: Double = 9.80665
"""


@dataclass(frozen=True)
class Method:
    """One public static method of the Java class."""

    name: str
    ret: str
    params: tuple[tuple[str, str], ...]
    summary: str
    docs: dict[str, str]


def snake(name: str) -> str:
    """Turn a lowerCamelCase name into a snake_case name."""
    return re.sub(r"([A-Z])", lambda m: "_" + m.group(1).lower(), name)


def clean_doc(text: str) -> str:
    """Turn Javadoc inline tags into Markdown text."""
    text = re.sub(r"\{@code ([^}]*)\}", r"`\1`", text)
    text = re.sub(r"\{@link ([^}]*)\}", r"[\1]", text)
    return " ".join(text.replace("*/", "").split())


def parse_doc(body: str) -> tuple[str, dict[str, str]]:
    """Return the summary and the tag texts of one Javadoc comment."""
    lines = [re.sub(r"^\s*\* ?", "", line) for line in body.splitlines()]
    text = "\n".join(lines)
    head, *tags = re.split(r"^@", text, flags=re.MULTILINE)
    docs: dict[str, str] = {}
    for tag in tags:
        parts = tag.split(None, 1)
        if parts[0] == "param":
            pname, _, desc = parts[1].partition(" ")
            docs[pname] = clean_doc(desc)
        else:
            docs["@" + parts[0]] = clean_doc(parts[1]) if len(parts) > 1 else ""
    return clean_doc(head), docs


def parse_java(text: str) -> list[Method]:
    """Read every public static method with its Javadoc."""
    pattern = re.compile(
        r"/\*\*((?:(?!\*/).)*)\*/\s*public static (\S+) (\w+)\(([^)]*)\)\s*\{", re.DOTALL,
    )
    found = []
    for doc, ret, name, args in pattern.findall(text):
        params = tuple(
            (a.split()[1], a.split()[0]) for a in (x.strip() for x in args.split(",")) if a
        )
        summary, docs = parse_doc(doc)
        found.append(Method(name, ret, params, summary, docs))
    return found


def kotlin_type(jtype: str) -> str:
    """Return the Kotlin type of a Java type."""
    return KOTLIN_TYPES.get(jtype, jtype)


def default_of(name: str, jtype: str) -> str | None:
    """Return the default value text of a parameter, or None."""
    table = {
        ("k", "double"): "1.0",
        ("k", "float"): "1.0f",
        ("k", "Measured"): "measured(1.0)",
        ("g", "double"): GRAVITY,
        ("g", "float"): GRAVITY + "f",
        ("g", "Measured"): "measured(" + GRAVITY + ")",
        ("corr", "double[][]"): "null",
    }
    return table.get((name, jtype))


def c_symbols(method: Method) -> list[str]:
    """Return the C functions that one method calls."""
    if method.name == "version":
        return [PREFIX + "version"]
    if method.name.endswith("Propagate"):
        return [PREFIX + snake(method.name[: -len("Propagate")]) + "_propagate"]
    base = PREFIX + snake(method.name)
    types = {t for _, t in method.params}
    if any(t.startswith("Measured") for t in types):
        return [base + "_u"]
    return [base + "_f32" if "float" in types or "float[]" in types else base]


def kotlin_function(method: Method) -> str:
    """Return the Kotlin source of one wrapper."""
    doc = [f" * {method.summary}", " *"]
    doc += [f" * @param {n} {method.docs.get(n, n)}" for n, _ in method.params]
    if method.ret != "void":
        doc.append(f" * @return {method.docs.get('@return', 'the result')}")
    doc.append(" * @throws com.ricemath.fluidchannel.FluidChannelException when the library"
               " rejects an input")
    lines = []
    for name, jtype in method.params:
        default = default_of(name, jtype)
        tail = f" = {default}" if default else ""
        lines.append(f"    {name}: {kotlin_type(jtype)}{tail},")
    ret = "Reading" if method.ret == "UncertainResult" else kotlin_type(method.ret)
    call = f"FluidChannel.{method.name}({', '.join(n for n, _ in method.params)})"
    if method.ret == "UncertainResult":
        call += ".reading()"
    marks = ", ".join(c_symbols(method))
    head = [f"// C: {marks}", "/**", *doc, " */"]
    return "\n".join([*head, f"fun {method.name}(", *lines, f"): {ret} =", f"    {call}", ""])


def wrappers_text(methods: list[Method]) -> str:
    """Return the text of Wrappers.kt."""
    body = "\n".join(kotlin_function(m) for m in methods)
    return (
        BANNER + '@file:JvmName("Wrappers")\n\n'
        "package com.ricemath.fluidchannel.kotlin\n\n"
        "import com.ricemath.fluidchannel.Culvert\n"
        "import com.ricemath.fluidchannel.FluidChannel\n"
        "import com.ricemath.fluidchannel.Measured\n"
        "import com.ricemath.fluidchannel.MeasuredCulvert\n"
        "import com.ricemath.fluidchannel.MeasuredReach\n"
        "import com.ricemath.fluidchannel.MeasuredSection\n"
        "import com.ricemath.fluidchannel.ProfileClass\n"
        "import com.ricemath.fluidchannel.Reach\n"
        "import com.ricemath.fluidchannel.Section\n\n" + body
    )


def header_functions() -> list[str]:
    """Read the C function names from the headers."""
    names: list[str] = []
    for path in HEADERS:
        text = path.read_text(encoding="utf-8")
        names += re.findall(
            r"^[A-Za-z][^(\n]*?\b(rm_fluidchannel_[a-z0-9_]+)\(", text, re.MULTILINE,
        )
    return sorted(set(names))


def reason_for(symbol: str) -> str:
    """Return the reason that the Java package has no call for a C function."""
    base = symbol[len(PREFIX):]
    if base in ("error_kind", "error_kind_name"):
        return "the package gives no status code to the program: use ErrorKind of the exception"
    if base == "note_text":
        return "the Java package has no call for it: the warnings of a result are already text"
    if base.endswith(("_f32_u", "_propagate_f32")):
        return "the Java package has only the binary64 form of the measured call"
    return "the Java package has no method for it"


def tsv_text(methods: list[Method]) -> str:
    """Return the text of not-in-this-package.tsv."""
    covered = {s for m in methods for s in c_symbols(m)}
    headers = header_functions()
    unknown = sorted(covered - set(headers))
    if unknown:
        message = "wrappers call C functions that the headers do not have: " + ", ".join(unknown)
        raise SystemExit(message)
    rows = [f"{s}\t{reason_for(s)}" for s in headers if s not in covered]
    return "\n".join(rows) + "\n"


def parse_functions_md(text: str) -> dict[str, dict[str, str]]:
    """Read the sections of docs/pages/functions.md that have the page bullets."""
    parts = re.split(r"^### (.*)$", text, flags=re.MULTILINE)
    result: dict[str, dict[str, str]] = {}
    for head, body in zip(parts[1::2], parts[2::2], strict=True):
        found = re.search(r"^\*\*In plain words:\*\*([^\n]*(?:\n(?!\s*$).+)*)", body, re.MULTILINE)
        if not found:
            continue
        item = {"plain": " ".join(found.group(1).split())}
        for label in ("Inputs", "Result", "It fails when", "Method"):
            bullet = re.search(rf"^- \*\*{label}:\*\* (.*)$", body, re.MULTILINE)
            item[label] = bullet.group(1) if bullet else ""
        result[head.strip().strip("`")] = item
    return result


def signature(method: Method) -> str:
    """Return the Kotlin call text of a method for the page."""
    args = ", ".join(f"{n}: {kotlin_type(t).rstrip('?')}" for n, t in method.params)
    ret = "Reading" if method.ret == "UncertainResult" else kotlin_type(method.ret)
    return f"{method.name}({args}): {ret}"


def cell(text: str) -> str:
    """Return text that is safe inside a table cell."""
    return text.replace("|", "/").replace("\n", " ")


def table_rows(methods: list[Method]) -> list[str]:
    """Return one table line for each function name."""
    names = list(dict.fromkeys(m.name for m in methods))
    lines = ["| Function | Inputs | Result | Forms |", "|---|---|---|---|"]
    for name in names:
        group = [m for m in methods if m.name == name]
        first = next((m for m in group if "float" not in {t for _, t in m.params}), group[0])
        inputs = "; ".join(f"`{n}` ({first.docs.get(n, '')})" for n, _ in first.params)
        forms = ["`Double`"]
        if any("float" in {t for _, t in m.params} for m in group):
            forms.append("`Float`")
        if any(m.ret == "UncertainResult" for m in group) and not name.endswith("Propagate"):
            forms.append("uncertain")
        if name.endswith("Propagate"):
            forms = ["arrays"]
        row = f"| `{name}` | {cell(inputs)} | {cell(first.summary)} | {', '.join(forms)} |"
        lines.append(row)
    return lines


def page_block(methods: list[Method]) -> str:
    """Return the generated text between the page markers."""
    md = parse_functions_md(FUNCTIONS_MD.read_text(encoding="utf-8"))
    java_names = {m.name for m in methods}
    missing = [k for k in md if re.sub(r"_(\w)", lambda m: m.group(1).upper(), k) not in java_names]
    out = [START, "", "Not in this language: " + ", ".join(sorted(missing)) + ".", ""]
    out += [*table_rows(methods), ""]
    for key, item in md.items():
        camel = re.sub(r"_(\w)", lambda m: m.group(1).upper(), key)
        plain = [m for m in methods if m.name == camel and m.ret != "UncertainResult"]
        if not plain:
            continue
        call = f"`fun {signature(plain[0])}`. The function of the same name with `Float` arguments"
        out += [f"### `{key}`", "", f"**In plain words:** {item['plain']}", ""]
        out += [f"- **Call:** {call} uses binary32 numbers."]
        out += [f"- **{k}:** {item[k]}" for k in ("Inputs", "Result", "It fails when", "Method")]
        out += [""]
    out.append(END)
    return "\n".join(out)


def page_text(methods: list[Method]) -> str:
    """Return the page with a new text between the markers."""
    page = PAGE_FILE.read_text(encoding="utf-8")
    if START not in page or END not in page:
        message = "kotlin/README.md has no function markers"
        raise SystemExit(message)
    head, rest = page.split(START, 1)
    tail = rest.split(END, 1)[1]
    return head + page_block(methods) + tail


def outputs() -> dict[Path, str]:
    """Return every file that the generator writes, with its text."""
    methods = parse_java(JAVA_FILE.read_text(encoding="utf-8"))
    return {
        KOTLIN_DIR / "Wrappers.kt": wrappers_text(methods),
        KOTLIN_DIR / "Support.kt": BANNER + SUPPORT_TEXT,
        TSV_FILE: tsv_text(methods),
        PAGE_FILE: page_text(methods),
    }


def main() -> int:
    """Write the files, or with --check compare them."""
    files = outputs()
    if "--check" in sys.argv:
        stale = [str(p.relative_to(ROOT)) for p, t in files.items()
                 if not p.is_file() or p.read_text(encoding="utf-8") != t]
        for name in stale:
            print(f"gen_kotlin: {name} differs from the generated text")
        return int(bool(stale))
    for path, text in files.items():
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")
    print(f"gen_kotlin: wrote {len(files)} files")
    return 0


if __name__ == "__main__":
    sys.exit(main())
