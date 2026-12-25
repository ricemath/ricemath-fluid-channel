"""Generate the base C API's MATLAB wrappers and MEX dispatch table."""

import argparse
import difflib
import pathlib
import re

ROOT = pathlib.Path(__file__).resolve().parents[2]
OUT = ROOT / "matlab/generated"
# These exports postdate the row's 760bc75aca1b scope.
LATER = {"culvert_full_flow_discharge", "culvert_outlet_control_discharge",
         "minimum_specific_energy", "energy_discharge", "max_discharge_at_energy"}
EXPANSION = ROOT / "capi/include/ricemath_fluidchannel_expansion.h"
COPYRIGHT = "% Copyright (c) 2026 Kevin J. Rice\n"


def bind_expansion(files: dict[str, str], table: list[str]) -> list[str]:
    """Add the wrappers and calls of the expansion header; return their names."""
    extra = []
    for name, signature in expansion_declarations():
        inputs = [p.rsplit(" ", 1) for p in signature.split(", ")][:-2]
        args = ", ".join(n for _, n in inputs)
        extra.append(name)
        files[f"+ricemath/+fluidchannel/{name}.m"] = (
            f"function varargout = {name}({args})\n"
            f"% {name.upper()} {name.replace('_', ' ')} (C library expansion header).\n"
            f"% Usage: result = ricemath.fluidchannel.{name}({args})\n"
            "% Parabola x = c sqrt(y); a compound section has a floodplain on each side.\n"
            "% Sediment functions use SI units.\n"
            "% Output: real array, input broadcast shape; single inputs select f32.\n"
            "% Errors: ricemath:fluidchannel:<C kind name>, with C field and reason.\n"
            + COPYRIGHT
            + "    [varargout{1:max(1, nargout)}] = "
            + f"ricemath_fluidchannel_call('{name}', {args});\nend\n"
        )
        for suffix, real in (("", "double"), ("_f32", "float")):
            table.append(
                f"static int32_t call_{name}{suffix}(const mxArray **a, mwIndex i, "
                "const mxArray *out, rm_fluidchannel_error_detail *detail) {\n"
            )
            for index, (_, arg) in enumerate(inputs):
                cast = "(float)" if suffix else ""
                table.append(f"    const {real} {arg} = {cast}number(a[{index}], i);\n")
            call = [n for _, n in inputs] + [f"&(({real} *)mxGetData(out))[i]", "detail"]
            table.append(f"    return rm_fluidchannel_{name}{suffix}({', '.join(call)});\n}}\n")
    return extra


def propagate_declarations() -> list[tuple[str, list[tuple[str, str]]]]:
    """Return name and (type, name) inputs of each f64 _propagate declaration."""
    text = (ROOT / "capi/include/ricemath_fluid_channel_uncertain.h").read_text()
    found = []
    for name, signature in re.findall(r"int32_t rm_fluidchannel_(\w+)_propagate\(([^;]+)\);", text):
        params = signature.split(", ")
        stop = next(i for i, p in enumerate(params) if p.endswith(" *std_dev"))
        found.append((name, [tuple(p.rsplit(" ", 1)) for p in params[:stop]]))
    return found


LEADS = {"section": 2, "reach": 5, "culvert": 5}


def measured_calls(known: set[str]) -> list[str]:
    """Return the C text of the measured calls and their dispatch table."""
    table, names = [], []
    for name, inputs in propagate_declarations():
        if name not in known:
            continue
        names.append(name)
        table.append(
            f"static int32_t mcall_{name}(const mxArray **a, Record *r, "
            "rm_fluidchannel_error_detail *detail) {\n"
        )
        slot, call = 0, []
        for index, (ctype, raw_arg) in enumerate(inputs):
            arg = raw_arg.lstrip("*")
            if ctype.startswith("const rm_fluidchannel_"):
                kind = ctype.split("_")[-1]
                table.append(f"    rm_fluidchannel_{kind} {arg} = {{0}};\n")
                if kind == "reach":
                    table.append(f"    reach_slots(a[{index}], &{arg}, r, {slot});\n")
                else:
                    table.append(f"    {kind}_slots(a[{index}], &{arg}, r);\n")
                call.append(f"&{arg}")
                slot += LEADS[kind]
            else:
                table.append(
                    f'    const double {arg} = scalar_slot(a[{index}], r, {slot}, "{arg}");\n'
                )
                call.append(arg)
                slot += 1
        table.append(f"    r->count = {slot};\n")
        call += ["r->sd", "NULL", "&r->value", "&r->std_dev", "&r->note", "r->grad", "detail"]
        table.append(
            f"    return rm_fluidchannel_{name}_propagate({', '.join(call)});\n}}\n"
        )
    table.append("static const MeasuredEntry measured_entries[] = {\n")
    table += [f'    {{"{name}", mcall_{name}}},\n' for name in names]
    table.append("};\n")
    table.append(
        "static MeasuredCall find_measured(const char *command) {\n"
        "    for (size_t j = 0; j < sizeof(measured_entries) / "
        "sizeof(measured_entries[0]); ++j) {\n"
        "        if (strcmp(command, measured_entries[j].name) == 0) {\n"
        "            return measured_entries[j].call;\n        }\n    }\n"
        "    return NULL;\n}\n"
    )
    return table


def add_tables(
    files: dict[str, str], table: list[str], entries: list[str], extra: list[str]
) -> None:
    """Append the two dispatch arrays of the MEX table."""
    for array, names in (("entries", entries), ("expansion_entries", extra)):
        table.append(f"static const Entry {array}[] = {{\n")
        for name in names:
            wrapper = files[f"+ricemath/+fluidchannel/{name}.m"]
            count = wrapper.splitlines()[0].count(",") + 1
            table.append(f'    {{"{name}", {count}, call_{name}, call_{name}_f32}},\n')
        table.append("};\n")


def generate() -> tuple[dict[str, str], list[str], list[str]]:
    """Derive wrappers, struct conversions, and dispatch from header declarations."""
    header = (ROOT / "capi/include/ricemath_fluidchannel.h").read_text()
    structs = {
        name: re.findall(r"(\w+) (\w+);", fields)
        for fields, name in re.findall(r"typedef struct \{ ([^}]+) \} (\w+);", header)
    }
    files = {"miss_hit.cfg": "enable: false\n"}
    # Derive deferred slice/buffer bindings from the C signatures.
    table, entries, skipped = [], [], []
    for help_text, name, signature in re.findall(
        r"/\* ([^*]+) \*/\nint32_t rm_fluidchannel_(\w+)\(([^;]+)\);", header
    ):
        if name in LATER:
            continue
        params = [p.rsplit(" ", 1) for p in signature.split(", ")]
        if any(
            "[" in p or "callback" in p or "size_t" in p
            or ("*" in p and not p.startswith("const rm_fluidchannel_")
                and p not in {"double *out", "rm_fluidchannel_error_detail *detail"})
            for p in signature.split(", ")
        ):
            skipped.append(name)
            continue
        inputs = [(t, n.lstrip("*")) for t, n in params[:-2]]
        entries.append(name)
        args = ", ".join(n for _, n in inputs)
        files[f"+ricemath/+fluidchannel/{name}.m"] = (
            f"function varargout = {name}({args})\n% {name.upper()} {help_text}\n"
            f"% Usage: result = ricemath.fluidchannel.{name}({args})\n"
            "% Inputs use consistent length/time units; angles are radians; k is the unit factor.\n"
            f"% Inputs: {args}; section/reach/culvert are structs with C field names.\n"
            "% Output: real array, input broadcast shape; single inputs select f32.\n"
            "% Errors: ricemath:fluidchannel:<C kind name>, with C field and reason.\n"
            + COPYRIGHT
            + "    [varargout{1:max(1, nargout)}] = "
            + f"ricemath_fluidchannel_call('{name}', {args});\nend\n"
        )
        for suffix, real in (("", "double"), ("_f32", "float")):
            table.append(
                f"static int32_t call_{name}{suffix}(const mxArray **a, mwIndex i, "
                "const mxArray *out, rm_fluidchannel_error_detail *detail) {\n"
            )
            call = []
            for index, (ctype, arg) in enumerate(inputs):
                if ctype.startswith("const "):
                    struct = ctype[6:] + suffix
                    table.append(f"    const {struct} {arg} = {{\n")
                    for typ, field in structs[struct]:
                        cast = "" if typ == "double" else f"({typ})"
                        line = f'        .{field} = {cast}field_value(a[{index}], "{field}", i),\n'
                        table.append(line)
                    table.append("    };\n")
                    call.append(f"&{arg}")
                else:
                    typ = real if ctype == "double" else ctype
                    cast = "" if typ == "double" else f"({typ})"
                    table.append(f"    const {typ} {arg} = {cast}number(a[{index}], i);\n")
                    call.append(arg)
            call.extend([f"&(({real} *)mxGetData(out))[i]", "detail"])
            table.append(f"    return rm_fluidchannel_{name}{suffix}({', '.join(call)});\n}}\n")
    extra = bind_expansion(files, table)
    add_tables(files, table, entries, extra)
    table += measured_calls(set(entries) | set(extra))
    code = "".join(table)
    code = re.sub(r"\(int32_t\)(field_value\([^;]+?\))",
                  r"(int32_t)integer(\1, INT32_MIN, INT32_MAX)", code)
    code = re.sub(r"\(uint32_t\)(number\([^;]+?\))",
                  r"(uint32_t)integer(\1, 0, UINT32_MAX)", code)
    files["ricemath_fluidchannel_mex_table.h"] = "/* Generated; do not edit. */\n" + code
    files["+ricemath/+fluidchannel/version.m"] = (
        "function varargout = version()\n% VERSION C library version.\n"
        + COPYRIGHT
        + "    [varargout{1:max(1, nargout)}] = ricemath_fluidchannel_call('version');\nend\n"
    )
    return files, entries, skipped


def expansion_declarations() -> list[tuple[str, str]]:
    """Return name and f64 signature of each expansion export."""
    found = re.findall(r"int32_t rm_fluidchannel_(\w+)\(([^;]+)\);", EXPANSION.read_text())
    return [(name, signature) for name, signature in found if not name.endswith("_f32")]


def main() -> None:
    """Write outputs or compare all generated files, including stale files."""
    parser = argparse.ArgumentParser(description=__doc__)
    for flag in ("check", "list", "list-skipped", "list-expansion"):
        parser.add_argument("--" + flag, action="store_true")
    args = parser.parse_args()
    files, names, skipped = generate()
    if args.list or args.list_skipped:
        print("\n".join(skipped if args.list_skipped else names))
        return
    if args.list_expansion:
        print("\n".join(name for name, _ in expansion_declarations()))
        return
    bad = False
    paths = set(files) | {str(p.relative_to(OUT)) for p in OUT.rglob("*") if p.is_file()}
    for name in sorted(paths):
        path = OUT / name
        old = path.read_text() if path.exists() else ""
        new = files.get(name, "")
        if args.check:
            if old != new or name not in files:
                diff = difflib.unified_diff(
                    old.splitlines(keepends=True), new.splitlines(keepends=True),
                    fromfile=name, tofile=name + " (generated)")
                print("".join(diff))
                print(f"generated mismatch: {name}")
                bad = True
        elif name in files:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(new)
        else:
            path.unlink()
    if bad:
        raise SystemExit(1)


if __name__ == "__main__":
    main()
