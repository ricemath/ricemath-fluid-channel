"""Generate the Swift wrappers and the function table of swift/README.md from the C headers.

Run it from any folder: python3 -I tools/gen_swift.py. With --check it writes nothing and
exits 1 when a generated file differs from its generator output (standard library only).
"""

import re
import sys
from dataclasses import dataclass, field
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
INCLUDE = ROOT / "capi/include"
HEADERS = [
    "ricemath_fluidchannel.h",
    "ricemath_fluidchannel_expansion.h",
    "ricemath_fluid_channel_uncertain.h",
]
SOURCES = ROOT / "swift/Sources/RiceMathFluidChannel"
REPLAY = ROOT / "swift/tests/RiceMathFluidChannelTests/ReplayTable.swift"
PAGE = ROOT / "swift/README.md"
DOCS = ROOT / "docs/pages/functions.md"
BEGIN = "<!-- BEGIN GENERATED FUNCTIONS (tools/gen_swift.py) -->"
END = "<!-- END GENERATED FUNCTIONS -->"
BANNER = "// DO NOT EDIT: written by tools/gen_swift.py from the C headers.\n"
UTILITIES = {"error_kind", "error_kind_name", "version", "note_text"}
SUFFIXES = (
    ("_propagate_f32", "prop32"),
    ("_propagate", "prop"),
    ("_f32_u", "u32"),
    ("_u", "u"),
    ("_f32", "f32"),
)
PROTO = re.compile(r"^int32_t rm_fluidchannel_(\w+)\((.*)\);$")
NAMED = {
    "std_dev": "std_dev",
    "corr": "corr",
    "out_value": "out_value",
    "out_std_dev": "out_std",
    "out_note": "out_note",
    "out_grad": "out_grad",
    "stations": "stations",
    "stations_len": "len",
    "depths_len": "len",
    "steps": "steps",
    "detail": "detail",
}
STRUCTS = {
    "Section": (["width", "bottom_width", "side_slope", "diameter"], "kind"),
    "Reach": (["discharge", "n", "slope", "k", "g"], ""),
    "Culvert": (["diameter", "span", "rise", "length", "n", "entrance_loss"], "barrel"),
}
UNKNOWN = "see the C header"
SLOTS = {"section": 2, "reach": 5, "culvert": 5, "scalar": 1}


@dataclass
class Param:
    """One C parameter: its normalised type text and its name."""

    ctype: str
    name: str


@dataclass
class Proto:
    """One C function of the headers."""

    short: str
    params: list[Param]
    doc: str
    base: str = ""
    variant: str = "plain"
    kinds: list[str] = field(default_factory=list)
    signature: str = ""


def camel(name: str) -> str:
    """Return the lowerCamelCase form of a snake_case name."""
    head, *rest = name.split("_")
    return head + "".join(word.capitalize() for word in rest)


def classify(param: Param) -> str:
    """Return the role of a C parameter."""
    text = param.ctype
    for kind in ("section", "reach", "culvert"):
        if text.startswith(f"rm_fluidchannel_{kind}") and text.endswith("*"):
            return kind
    if param.name in NAMED:
        return NAMED[param.name]
    if param.name == "out":
        if text.startswith("rm_measured_out"):
            return "out_measured"
        return "out_int" if text == "int32_t*" else "out_real"
    if text in ("double", "float", "rm_measured", "rm_measured_f32"):
        return "scalar"
    message = f"unknown C parameter {param.ctype} {param.name}"
    raise ValueError(message)


def split_variant(short: str) -> tuple[str, str]:
    """Return the base name and the variant of a function name without its prefix."""
    for suffix, variant in SUFFIXES:
        if short.endswith(suffix):
            return short[: -len(suffix)], variant
    return short, "plain"


def parse_param(text: str) -> Param:
    """Parse one C parameter text."""
    clean = text.replace("const ", "").strip()
    match = re.match(r"^(.*?)\s*(\w+)$", clean)
    if match is None:
        message = f"cannot read C parameter {text}"
        raise ValueError(message)
    return Param(match.group(1).replace(" ", ""), match.group(2))


def parse_headers() -> list[Proto]:
    """Read every prototype of the three headers, in file order."""
    protos: list[Proto] = []
    for name in HEADERS:
        doc = ""
        for line in (INCLUDE / name).read_text(encoding="utf-8").splitlines():
            comment = re.match(r"^/\* (.*) \*/$", line)
            if comment:
                doc = comment.group(1)
            found = PROTO.match(line)
            if found is None or found.group(1) in UTILITIES:
                continue
            # The number forms of this language come with their own task.
            if found.group(1).endswith(("_ratio", "_i64")) and re.search(
                r"\b"
                + re.escape("rm_fluidchannel_" + found.group(1).rsplit("_", 1)[0])
                + r"\(",
                "\n".join((INCLUDE / h).read_text() for h in HEADERS),
            ):
                continue
            params = [parse_param(x) for x in found.group(2).split(",")]
            proto = Proto(found.group(1), params, doc)
            proto.base, proto.variant = split_variant(proto.short)
            proto.kinds = [classify(p) for p in params]
            protos.append(proto)
            doc = ""
    return protos


def is_f32(variant: str) -> bool:
    """Tell whether a variant uses binary32 numbers."""
    return variant in ("f32", "u32", "prop32")


def real(variant: str) -> str:
    """Return the Swift number type of a variant."""
    if variant in ("u", "u32"):
        return "MeasuredF32" if variant == "u32" else "Measured"
    return "Float" if is_f32(variant) else "Double"


def struct_name(kind: str, variant: str) -> str:
    """Return the Swift struct name for a section, reach or culvert."""
    measured = "Measured" if variant in ("u", "u32") else ""
    return measured + kind.capitalize() + ("F32" if is_f32(variant) else "")


def input_count(proto: Proto) -> int:
    """Count the uncertain input slots of a propagate call."""
    return sum(SLOTS.get(kind, 0) for kind in proto.kinds)


def result_type(proto: Proto) -> str:
    """Return the Swift result type of a function."""
    suffix = "F32" if is_f32(proto.variant) else ""
    if proto.variant.startswith("prop"):
        return "Propagated" + suffix
    if proto.variant in ("u", "u32"):
        return "MeasuredResult" + suffix
    if "out_int" in proto.kinds:
        return "ProfileClass"
    if "stations" in proto.kinds:
        return f"[{real(proto.variant)}]"
    return real(proto.variant)


def swift_name(proto: Proto) -> str:
    """Return the Swift function name."""
    return camel(proto.base) + ("Propagate" if proto.variant.startswith("prop") else "")


def argument(prm: Param, kind: str, variant: str) -> tuple[str, str, str]:
    """Return the Swift signature text, the prelude line and the call argument of a parameter."""
    local = camel(prm.name)
    number = real(variant)
    handlers = {
        "scalar": (
            f"{local}: {number}",
            "",
            f"{local}.c" if number[0] == "M" else local,
        ),
        "steps": ("steps: UInt32", "", "steps"),
        "stations": (f"stations: [{number}]", "", "stations"),
        "len": ("", "", "stations.count"),
        "std_dev": (f"stdDev: [{number}]", "", "stdDev"),
        "corr": (f"correlation: [{number}]? = nil", "", "correlation"),
        "detail": ("", "var detail = rm_fluidchannel_error_detail()", "&detail"),
    }
    if kind in handlers:
        return handlers[kind]
    name = struct_name(kind, variant)
    return f"_ {kind}: {name}", f"var c_{kind} = {kind}.c", f"&c_{kind}"


def output(proto: Proto, kind: str) -> tuple[str, str]:
    """Return the prelude line and the call argument of an output parameter."""
    number = real(proto.variant)
    suffix = "_f32" if is_f32(proto.variant) else ""
    pre = {
        "out_real": f"var out: {number} = 0",
        "out_int": "var out: Int32 = 0",
        "out_measured": f"var out = rm_measured_out{suffix}()",
        "out_value": f"var outValue: {number} = 0",
        "out_std": f"var outStdDev: {number} = 0",
        "out_note": "var outNote: Int32 = 0",
        "out_grad": f"var outGrad = [{number}](repeating: 0, count: {input_count(proto)})",
    }
    if kind == "out_real" and "stations" in proto.kinds:
        pre["out_real"] = f"var out = [{number}](repeating: 0, count: stations.count)"
    names = {
        "out_value": "outValue",
        "out_std": "outStdDev",
        "out_note": "outNote",
        "out_grad": "outGrad",
    }
    return pre[kind], "&" + names.get(kind, "out")


def checks(proto: Proto) -> list[str]:
    """Return the lines that check the sizes of the arrays of a propagate call."""
    if not proto.variant.startswith("prop"):
        return []
    count = input_count(proto)
    return [
        f'try requireCount(stdDev.count, expected: {count}, field: "std_dev")',
        "if let matrix = correlation {",
        f'    try requireCount(matrix.count, expected: {count * count}, field: "corr")',
        "}",
    ]


def return_expression(proto: Proto) -> str:
    """Return the Swift expression that builds the result."""
    suffix = "F32" if is_f32(proto.variant) else ""
    if proto.variant.startswith("prop"):
        return (
            "Propagated" + suffix + "(value: outValue, stdDev: outStdDev, "
            "note: Note(code: outNote), gradient: outGrad)"
        )
    if proto.variant in ("u", "u32"):
        return f"MeasuredResult{suffix}(out)"
    if "out_int" in proto.kinds:
        return "try ProfileClass.checked(out)"
    return "out"


def render(proto: Proto) -> str:
    """Return the Swift source of one wrapper function."""
    sig: list[str] = []
    pre: list[str] = []
    args: list[str] = []
    for prm, kind in zip(proto.params, proto.kinds, strict=True):
        if kind.startswith("out"):
            line, arg = output(proto, kind)
            pre.append(line)
            args.append(arg)
            continue
        text, line, arg = argument(prm, kind, proto.variant)
        sig += [text] if text else []
        pre += [line] if line else []
        args.append(arg)
    proto.signature = (
        f"{swift_name(proto)}({', '.join(sig)}) throws -> {result_type(proto)}"
    )
    body = [*checks(proto), *pre]
    body.append(f"let code = rm_fluidchannel_{proto.short}({', '.join(args)})")
    body += ["try check(code, detail)", f"return {return_expression(proto)}"]
    doc = proto.doc or f"Call rm_fluidchannel_{proto.short}."
    lines = [f"/// {doc}", f"public func {proto.signature} {{"]
    lines += ["    " + x for x in body] + ["}", ""]
    return "\n".join(lines)


def struct_source(kind: str, variant: str) -> str:
    """Return the Swift source of one section, reach or culvert struct."""
    fields, extra = STRUCTS[kind.capitalize()]
    measured = variant in ("u", "u32")
    number = real(variant)
    default = f"{number}(0)" if measured else "0"
    suffix = "_f32" if is_f32(variant) else ""
    cname = f"rm_fluidchannel_{kind}{suffix}{'_u' if measured else ''}"
    name = struct_name(kind, variant)
    props = [(camel(x), number, default) for x in fields]
    if extra:
        props.append((extra, "Int32", "0"))
    out = [f"public struct {name}: Sendable, Equatable {{"]
    out += [f"    public var {n}: {t}" for n, t, _ in props]
    params = ", ".join(f"{n}: {t} = {d}" for n, t, d in props)
    out.append(f"    public init({params}) {{")
    out += [f"        self.{n} = {n}" for n, _, _ in props] + ["    }"]
    out += constructors(kind, name, number)
    cargs = ", ".join(f"{x}: {camel(x)}{'.c' if measured else ''}" for x in fields) + (
        f", {extra}: {extra}" if extra else ""
    )
    out += [f"    var c: {cname} {{ {cname}({cargs}) }}", "}", ""]
    return "\n".join(out)


def constructors(kind: str, name: str, number: str) -> list[str]:
    """Return the named constructors of a section or a culvert."""
    shapes = {
        "section": [
            ("rectangle", ["width"], "kind", 0),
            ("trapezoid", ["bottomWidth", "sideSlope"], "kind", 1),
            ("triangle", ["sideSlope"], "kind", 2),
            ("circle", ["diameter"], "kind", 3),
        ],
        "culvert": [
            ("circular", ["diameter", "length", "n", "entranceLoss"], "barrel", 0),
            ("box", ["span", "rise", "length", "n", "entranceLoss"], "barrel", 1),
        ],
    }.get(kind, [])
    out: list[str] = []
    for label, names, extra, value in shapes:
        params = ", ".join(f"{n}: {number}" for n in names)
        call = ", ".join(f"{n}: {n}" for n in names)
        out.extend(
            (
                f"    public static func {label}({params}) -> {name} {{",
                f"        {name}({call}, {extra}: {value})",
                "    }",
            )
        )
    return out


def types_source() -> str:
    """Return the source of Types.swift."""
    out = [BANNER, "import CRiceMathFluidChannel", ""]
    for variant in ("plain", "f32", "u", "u32"):
        out += [struct_source(k, variant) for k in ("section", "reach", "culvert")]
    for number, suffix in (("Double", ""), ("Float", "F32")):
        out.append(measured_source(number, suffix))
    return "\n".join(out)


def measured_source(number: str, suffix: str) -> str:
    """Return the source of the measured number and the two result structs."""
    low = "_f32" if suffix else ""
    return f"""public struct Measured{suffix}: Sendable, Equatable {{
    public var value: {number}
    public var stdDev: {number}
    public init(_ value: {number}, stdDev: {number} = 0) {{
        self.value = value
        self.stdDev = stdDev
    }}
    var c: rm_measured{low} {{ rm_measured{low}(value: value, std_dev: stdDev) }}
}}

public struct MeasuredResult{suffix}: Sendable, Equatable {{
    public let value: {number}
    public let stdDev: {number}
    public let note: Note
    init(_ c: rm_measured_out{low}) {{
        value = c.value
        stdDev = c.std_dev
        note = Note(code: c.note)
    }}
}}

public struct Propagated{suffix}: Sendable, Equatable {{
    public let value: {number}
    public let stdDev: {number}
    public let note: Note
    public let gradient: [{number}]
    init(value: {number}, stdDev: {number}, note: Note, gradient: [{number}]) {{
        self.value = value
        self.stdDev = stdDev
        self.note = note
        self.gradient = gradient
    }}
}}
"""


def wrappers(protos: list[Proto], variants: tuple[str, ...]) -> str:
    """Return the source of a wrapper file for the given variants."""
    out = [BANNER, "import CRiceMathFluidChannel", ""]
    out += [render(p) for p in protos if p.variant in variants]
    return "\n".join(out)


def replay_expression(proto: Proto, *, f32: bool) -> str:
    """Return the closure text of one replay table entry."""
    letter = "f" if f32 else "d"
    tail = "F" if f32 else ""
    args: list[str] = []
    first = True
    for prm, kind in zip(proto.params, proto.kinds, strict=True):
        label = camel(prm.name) + ": "
        if kind in ("section", "reach", "culvert"):
            args.append(f"r.{kind}{tail}()")
        elif kind == "steps":
            args.append(label + "r.steps()")
        elif kind == "scalar":
            lead = "r.lead()" if first and "culvert" in proto.kinds else f"r.{letter}()"
            args.append(
                label + (f"Float({lead})" if lead == "r.lead()" and f32 else lead)
            )
            first = False
    call = f"{swift_name(proto)}({', '.join(args)})"
    result = f"try {call}"
    if "out_int" in proto.kinds:
        result = f"try Double({call}.rawValue)"
    elif f32:
        result = f"try Double({call})"
    return f'        "{proto.base}": {{ r in {result} }},'


def replay_source(protos: list[Proto]) -> str:
    """Return the source of the replay table for the test target."""
    out = [BANNER, "import RiceMathFluidChannel", ""]
    for name, f32, variant in (
        ("replayDouble", False, "plain"),
        ("replayFloat", True, "f32"),
    ):
        out.append(
            f"let {name}: [String: @Sendable (ReplayArguments) throws -> Double] = ["
        )
        out.extend(
            replay_expression(proto, f32=f32)
            for proto in protos
            if proto.variant == variant and "stations" not in proto.kinds
        )
        out += ["]", ""]
    return "\n".join(out).replace("{ r in", "{ (r: ReplayArguments) in")


def doc_sections() -> dict[str, dict[str, str]]:
    """Read the plain words, inputs and result of each function of docs/pages/functions.md."""
    text = DOCS.read_text(encoding="utf-8")
    parts = re.split(r"^### (\S+)\s*$", text, flags=re.MULTILINE)
    found: dict[str, dict[str, str]] = {}
    for name, body in zip(parts[1::2], parts[2::2], strict=True):
        words = re.search(
            r"^\*\*In plain words:\*\*([^\n]*(?:\n(?!\s*$).+)*)", body, re.MULTILINE
        )
        inputs = re.search(r"^- \*\*Inputs:\*\* (.*)$", body, re.MULTILINE)
        result = re.search(r"^- \*\*Result:\*\* (.*)$", body, re.MULTILINE)
        found[name] = {
            "plain": " ".join(words.group(1).split()) if words else "",
            "inputs": inputs.group(1) if inputs else UNKNOWN,
            "result": result.group(1) if result else UNKNOWN,
        }
    return found


def page_block(protos: list[Proto]) -> str:
    """Return the generated block of the page: the table and one section for each function."""
    docs = doc_sections()
    bases = sorted({p.base for p in protos})
    forms = {(p.base, p.variant): p for p in protos}
    rows = ["| Function | Swift call | Inputs | Result |", "| --- | --- | --- | --- |"]
    sections: list[str] = []
    for base in bases:
        info = docs.get(base, {"plain": "", "inputs": UNKNOWN, "result": UNKNOWN})
        name = swift_name(forms[(base, "plain")])
        inputs = info["inputs"].replace("|", "/")
        rows.append(
            f"| `{base}` | `{name}` | {inputs} | {info['result'].replace('|', '/')} |"
        )
        if base in docs and info["plain"]:
            sections.append(section_text(base, info["plain"], forms))
    return "\n".join([*rows, "", *sections])


def section_text(base: str, plain: str, forms: dict[tuple[str, str], Proto]) -> str:
    """Return the page section of one function."""
    lines = [f"### `{base}`", "", f"**In plain words:** {plain}", ""]
    labels = (
        ("plain", "Call"),
        ("f32", "Float form"),
        ("u", "With a standard deviation"),
        ("prop", "With a standard deviation and a gradient"),
    )
    for variant, label in labels:
        if (base, variant) in forms:
            lines.append(f"- **{label}:** `{forms[(base, variant)].signature}`")
    return "\n".join([*lines, ""])


def page_source(protos: list[Proto]) -> str:
    """Return the page text with the generated block replaced."""
    text = PAGE.read_text(encoding="utf-8")
    head, _, rest = text.partition(BEGIN + "\n")
    _, _, tail = rest.partition(END)
    return head + BEGIN + "\n" + page_block(protos) + "\n" + END + tail


def outputs() -> dict[Path, str]:
    """Return every file that the generator writes, with its text."""
    protos = parse_headers()
    for proto in protos:
        render(proto)
    page = page_source(protos) if BEGIN in PAGE.read_text(encoding="utf-8") else None
    files = {
        SOURCES / "Types.swift": types_source(),
        SOURCES / "Plain.swift": wrappers(protos, ("plain", "f32")),
        SOURCES / "Measured.swift": wrappers(protos, ("u", "u32")),
        SOURCES / "Propagate.swift": wrappers(protos, ("prop", "prop32")),
        REPLAY: replay_source(protos),
    }
    if page is not None:
        files[PAGE] = page
    return files


def main() -> int:
    """Write the generated files, or with --check compare them with the files on disk."""
    files = outputs()
    if "--check" in sys.argv[1:]:
        bad = [
            p for p, text in files.items() if not p.is_file() or p.read_text() != text
        ]
        for path in bad:
            print(
                f"gen_swift: {path.relative_to(ROOT)} differs from the generator output"
            )
        return 1 if bad else 0
    for path, text in files.items():
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main())
