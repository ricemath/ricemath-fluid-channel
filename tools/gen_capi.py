"""Generate the C99 interface from the deliberately restricted Rust export syntax."""

import argparse
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SOURCE = ROOT / "capi/src/lib.rs"
HEADER = ROOT / "capi/include/ricemath_fluidchannel.h"
TYPES = {"i32": "int32_t", "u32": "uint32_t", "u64": "uint64_t", "f64": "double"}
SHAPES = {
    "numbers": (),
    "profile": ("section", "reach"),
    "section": ("section",),
    "culvert": ("culvert",),
    "reach": ("section", "reach"),
    "reach_steps": ("section", "reach"),
    "reach_profile": ("section", "reach"),
}
FIXED = {
    "rm_fluidchannel_error_kind": ("code: i32", "i32", "int32_t", "int32_t code"),
    "rm_fluidchannel_error_kind_name": (
        "code: i32",
        "*const c_char",
        "const char *",
        "int32_t code",
    ),
    "rm_fluidchannel_version": ("", "*const c_char", "const char *", "void"),
}
COMMENT = """/*
 * Result: 0, or kind + 256 * (position + 1); position is the zero-based C
 * parameter position, counting inputs, lengths and output pointers. Kind alone
 * is returned when no parameter applies.
 * Kinds: 0 ok, 1 invalid_input, 2 out_of_range, 3 no_value,
 * 4 no_convergence, 5 null_pointer, 6 panic, 7 unknown_error.
 * Use one consistent set of units per call; g and Manning factor k are inputs.
 * The V-notch weir angle is in radians.
 * Section kinds: 0 rectangle reads width; 1 trapezoid reads bottom_width,
 * side_slope; 2 triangle reads side_slope; 3 circle reads diameter.
 * Barrel codes: 0 circle reads diameter; 1 box reads span, rise.
 * Culverts also read length, n, entrance_loss; reaches read discharge, n, slope, k, g.
 * A bad struct field or unknown kind/barrel gives the position of its section,
 * reach or culvert pointer. Other core error names match C parameter names.
 * Exception: direct_step_length profile depth above a circle diameter has core
 * name depth (no matching C parameter), so returns kind 1 alone.
 * The first null required pointer in parameter order gives kind 5 and its
 * position before any other check. An error writes no single output value.
 * Optional caller-owned rm_fluidchannel_error_detail *detail is last; NULL never changes the code.
 * Non-NULL writes the whole struct on every outcome: all zero on success; else code, core field,
 * reason; set is 0 in this version. Use one struct for each call in progress.
 * No stored state: concurrent calls need different outputs and different detail structs.
 * Returned strings are static and must not be freed.
 * Nonnull pointers must be aligned and valid for one value; outputs and detail
 * must be writable and must not overlap other arguments. Inputs must not be
 * concurrently mutated during a call.
 */"""


def fail(line: int, text: str) -> None:
    """Reject syntax rather than silently omit part of the interface."""
    message = f"capi/src/lib.rs:{line}: {text}"
    raise ValueError(message)


def require(pattern: str, text: str, line: int) -> re.Match[str]:
    """Match a complete supported construct or identify its source line."""
    match = re.fullmatch(pattern, text, re.DOTALL)
    if match is None:
        fail(line, text)
    assert match is not None
    return match


def register(name: str, names: set[str], line: int) -> str:
    """Keep constants, typedefs and function names in one unique namespace."""
    if name in names:
        fail(line, f"duplicate name: {name}")
    names.add(name)
    return name


def field_decl(field: str, kind: str, scalar: str, line: int) -> str:
    """Translate one field, including the fixed character arrays."""
    if kind == "T" and scalar:
        return f"{scalar} {field};"
    if kind in TYPES:
        return f"{TYPES[kind]} {field};"
    array = require(r"\[c_char; (32|128)\]", kind, line)
    return f"char {field}[{array[1]}];"


def structure(block: str, names: set[str], line: int) -> list[str]:
    """Translate a repr(C) struct with public scalar or character-array fields."""
    clean = re.sub(r"(?m)^\s*///[^\n]*\n|^#\[derive\([^\n]*\n", "", block)
    match = require(r"#\[repr\(C\)\]\n\s*pub struct (\w+)(<T>)? \{\n(.*?)\n\}", clean, line)
    fields = []
    for text in match[3].splitlines():
        member_line = line + block.splitlines().index(text)
        member = require(r"\s*pub (\w+): (.+),", text, member_line)
        fields.append((member[1], member[2], member_line))
    base = re.sub(r"(?<!^)([A-Z])", r"_\1", match[1]).lower()
    result = []
    for scalar, suffix in (("double", ""), ("float", "_f32")) if match[2] else (("", ""),):
        name = register(base + suffix, names, line)
        body = " ".join(field_decl(f, t, scalar, n) for f, t, n in fields)
        result.append(f"typedef struct {{ {body} }} {name};")
    return result


def macro_shape(block: str, line: int) -> str:
    """Check the template signature, especially the optional detail pointer."""
    shape = require(r"macro_rules! (\w+) \{.*", block, line)[1]
    if shape not in SHAPES:
        fail(line, block)
    signature = re.search(r'pub unsafe extern "C" fn \$f\((.*?)\) -> i32', block, re.DOTALL)
    prefix = "".join(f"{p}: *const RmFluidchannel{p.title()}<$t>," for p in SHAPES[shape])
    args = "$a: $t,$b: $t," if shape.startswith("reach") else "$($arg: $t,)+"
    if shape == "reach_profile":
        args = "$depth: $t,stations: *const $t,station_count: u32,depths: *mut $t,depth_count: u32,"
        expected = prefix + args + "detail: *mut RmFluidchannelErrorDetail"
    else:
        expected = ""
    steps = "$steps: u32," if shape == "reach_steps" else ""
<<<<<<< HEAD
    expected = prefix + args + steps + "out: *mut $t,detail: *mut RmFluidchannelErrorDetail"
    if shape == "profile":
        expected = (
            prefix
            + "depth: $t,stations: *const $t,stations_len: u32,depths: *mut $t,"
            "depths_len: u32,detail: *mut RmFluidchannelErrorDetail"
        )
=======
    expected = (
        expected or prefix + args + steps + "out: *mut $t,detail: *mut RmFluidchannelErrorDetail"
    )
>>>>>>> origin/dev-001
    if signature is None or re.sub(r"\s", "", signature[1]).rstrip(",") != re.sub(
        r"\s", "", expected
    ):
        fail(
            line,
            f"unsupported {shape} signature; expected final "
            f"detail: *mut RmFluidchannelErrorDetail\n{block}",
        )
    return shape


def export(text: str, names: set[str], line: int, shapes: set[str]) -> list[str]:
    """Expand one complete macro invocation into its two declarations."""
    match = require(
        r'(\w+)! \{ "([^"\\]*)", (rm_fluidchannel_\w+), (rm_fluidchannel_\w+), '
        r"\w+::\w+, (\w+(?:, \w+)*) \}",
        text,
        line,
    )
    shape, doc, double, single, arguments = match.groups()
    if shape not in shapes:
        fail(line, text)
    args = arguments.split(", ")
    if (shape == "reach" and len(args) != 2) or (
        shape == "reach_steps" and (len(args) != 3 or args[-1] != "steps")
    ):
        fail(line, text)
    result = [f"/* {doc.replace('*/', '* /')} */"]
    for name, scalar, suffix in ((double, "double", ""), (single, "float", "_f32")):
        register(name, names, line)
        params = [f"const rm_fluidchannel_{p}{suffix} *{p}" for p in SHAPES[shape]]
        params += [
            f"{'uint32_t' if shape == 'reach_steps' and a == 'steps' else scalar} {a}" for a in args
        ]
<<<<<<< HEAD
        if shape == "profile":
            params = [
                *params[:2],
                f"{scalar} depth",
                f"const {scalar} *stations",
                "uint32_t stations_len",
                f"{scalar} *depths",
                "uint32_t depths_len",
            ]
        else:
            params.append(f"{scalar} *out")
        params.append("rm_fluidchannel_error_detail *detail")
=======
        if shape == "reach_profile":
            params += [
                f"const {scalar} *stations",
                "uint32_t station_count",
                f"{scalar} *depths",
                "uint32_t depth_count",
            ]
        else:
            params += [f"{scalar} *out"]
        params += ["rm_fluidchannel_error_detail *detail"]
>>>>>>> origin/dev-001
        result.append(f"int32_t {name}({', '.join(params)});")
    return result


def fixed(block: str, names: set[str], line: int) -> tuple[str, str]:
    """Validate an unmangled fixed function's signature before rendering it."""
    match = require(
        r'#\[unsafe\(no_mangle\)\]\n(pub extern "C" fn (\w+)\((.*?)\) -> ([^{]+)) \{.*', block, line
    )
    name = match[2]
    if name not in FIXED or (match[3], match[4]) != FIXED[name][:2]:
        fail(line, block)
    register(name, names, line)
    result, params = FIXED[name][2:]
    return name, f"{result}{'' if result.endswith('*') else ' '}{name}({params});"


def generate(source: str) -> str:
    """Read all relevant constructs before producing any header bytes."""
    lines = source.split("#[cfg(test)]", 1)[0].splitlines()
    names: set[str] = set()
    shapes: set[str] = set()
    constants, structs, exports = [], [], []
    functions: dict[str, str] = {}
    index = 0
    while index < len(lines):
        text, line = lines[index], index + 1
        index += 1
        if text.startswith("pub const RM_"):
            match = require(
                r"pub const (RM_\w+): (i32|u32|f64) = (-?[\d_]+(?:\.[\d_]+)?);", text, line
            )
            name = register(match[1], names, line)
            constants.append(f"#define {name} {match[3].replace('_', '')}")
        elif text.startswith(("#[repr(C)]", "macro_rules!", "#[unsafe(no_mangle)]")):
            start = index - 1
            while index < len(lines) and lines[index] != "}":
                index += 1
            if index == len(lines):
                fail(line, text)
            block = "\n".join(lines[start : index + 1])
            index += 1
            if text.startswith("#[repr(C)]"):
                structs.extend(structure(block, names, line))
            elif text.startswith("macro_rules!"):
                shape = macro_shape(block, line)
                register(shape, shapes, line)
            else:
                name, declaration = fixed(block, names, line)
                functions[name] = declaration
        elif re.match(r"\w+!", text):
            exports.extend(export(text, names, line, shapes))
    if functions.keys() != FIXED.keys():
        fail(len(lines), f"missing fixed functions: {FIXED.keys() - functions.keys()}")
    return "\n".join(
        [
            "/* Generated by python3 -I tools/gen_capi.py. Do not edit by hand. */",
            "#ifndef RICEMATH_FLUIDCHANNEL_H",
            "#define RICEMATH_FLUIDCHANNEL_H",
            "#include <stddef.h>",
            "#include <stdint.h>",
            "#ifdef __cplusplus",
            'extern "C" {',
            "#endif",
            COMMENT,
            *constants,
            *structs,
            *(functions[n] for n in FIXED),
            *exports,
            "#ifdef __cplusplus",
            "}",
            "#endif",
            "#endif",
            "",
        ]
    )


def main() -> int:
    """Write the header, or check it without changing any file."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="check the header without writing")
    args = parser.parse_args()
    try:
        header = generate(SOURCE.read_text(encoding="utf-8"))
        if args.check:
            if not HEADER.is_file() or HEADER.read_bytes() != header.encode("utf-8"):
                print(
                    "capi/include/ricemath_fluidchannel.h: missing or not current", file=sys.stderr
                )
                return 1
        else:
            HEADER.parent.mkdir(parents=True, exist_ok=True)
            HEADER.write_text(header, encoding="utf-8", newline="\n")
    except (ValueError, OSError) as error:
        print(error, file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
