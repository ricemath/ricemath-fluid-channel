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
COPYRIGHT = "% Copyright (c) 2026 Kevin J. Rice\n"


def generate() -> tuple[dict[str, str], list[str], list[str]]:
    """Derive wrappers, struct conversions, and dispatch from header declarations."""
    header = (ROOT / "capi/include/ricemath_fluidchannel.h").read_text()
    structs = {
        name: re.findall(r"(\w+) (\w+);", fields)
        for fields, name in re.findall(r"typedef struct \{ ([^}]+) \} (\w+);", header)
    }
    files = {"miss_hit.cfg": "enable: false\n"}
    # standard_step_profile has no C export yet; keep its deferred binding visible.
    table, entries, skipped = [], [], ["standard_step_profile"]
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
            f"% Usage: [result, err] = ricemath.fluidchannel.{name}({args})\n"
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
    table.append("static const Entry entries[] = {\n")
    for name in entries:
        wrapper = files[f"+ricemath/+fluidchannel/{name}.m"]
        count = wrapper.splitlines()[0].count(",") + 1
        table.append(f'    {{"{name}", {count}, call_{name}, call_{name}_f32}},\n')
    code = "".join(table)
    code = re.sub(r"\(int32_t\)(field_value\([^;]+?\))",
                  r"(int32_t)integer(\1, INT32_MIN, INT32_MAX)", code)
    code = re.sub(r"\(uint32_t\)(number\([^;]+?\))",
                  r"(uint32_t)integer(\1, 0, UINT32_MAX)", code)
    files["ricemath_fluidchannel_mex_table.h"] = "/* Generated; do not edit. */\n" + code + "};\n"
    files["+ricemath/+fluidchannel/version.m"] = (
        "function varargout = version()\n% VERSION C library version.\n"
        + COPYRIGHT
        + "    [varargout{1:max(1, nargout)}] = ricemath_fluidchannel_call('version');\nend\n"
    )
    return files, entries, skipped


def main() -> None:
    """Write outputs or compare all generated files, including stale files."""
    parser = argparse.ArgumentParser(description=__doc__)
    for flag in ("check", "list", "list-skipped"):
        parser.add_argument("--" + flag, action="store_true")
    args = parser.parse_args()
    files, names, skipped = generate()
    if args.list or args.list_skipped:
        print("\n".join(skipped if args.list_skipped else names))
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
