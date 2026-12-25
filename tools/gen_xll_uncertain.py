"""Write the Excel XLL forms with an uncertainty (the ending _U) from the C header.

Run: python3 -I tools/gen_xll_uncertain.py [--check]

Reads capi/include/ricemath_fluid_channel_uncertain.h and writes three files:
  excel-xll/src/uncertain_list.h   one row for each form (registration and coverage)
  excel-xll/src/uncertain_udf.h    the UDF functions
  excel-xll/tests/uncertain_cases.h  the replay test: each UDF against the C call, and one bad input
--check writes nothing and fails when a file is not the output of this script.
A UDF takes the plain inputs, then one standard deviation for each input; a section or a barrel is a
range, and its standard deviations are a range of the same size (the last cell, kind, is ignored).
It gives a 1 x 3 range: value, std_dev and note (text).
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
HEADER = ROOT / "capi" / "include" / "ricemath_fluid_channel_uncertain.h"
OUT_LIST = ROOT / "excel-xll" / "src" / "uncertain_list.h"
OUT_UDF = ROOT / "excel-xll" / "src" / "uncertain_udf.h"
OUT_CASES = ROOT / "excel-xll" / "tests" / "uncertain_cases.h"

DECL = re.compile(r"int32_t rm_fluidchannel_([a-z0-9_]+?)_u\((.*?), rm_measured_out \*out,")
# Typical inputs for the replay test (not expected results: the expected value is the C call).
DEFAULTS = {
    "depth": 0.3,
    "discharge": 2.0,
    "g": 9.81,
    "n": 0.013,
    "slope": 0.002,
    "k": 1.0,
    "c": 30.0,
    "cd": 0.6,
    "width": 3.0,
    "head": 0.4,
    "angle": 1.5,
    "side_slope": 1.0,
    "energy": 1.5,
    "density": 1000.0,
    "loss": 0.5,
    "headwater": 2.0,
    "outlet_depth": 0.3,
    "dx": 5.0,
    "bottom_width": 2.0,
    "bank_height": 1.0,
    "left_width": 3.0,
    "right_width": 3.0,
    "shear_stress": 5.0,
    "critical_shields": 0.05,
    "sediment_density": 2650.0,
    "water_density": 1000.0,
    "n_main": 0.03,
    "n_plain": 0.04,
    "grain_diameter": 0.002,
    "viscosity": 1e-6,
}
OVERRIDES = {"compound_flow_area": {"depth": 1.5}, "standard_step_depth": {"dx": -0.2}}
STRUCT_VALUES = {
    "section": [3.0, 0.0, 0.0, 0.0, 0],
    "culvert": [1.2, 0.0, 0.0, 30.0, 0.013, 0.5, 0],
}
STRUCT_LEN = {"section": 5, "culvert": 7}
REACH = ["discharge", "n", "slope", "k", "g"]


def forms() -> list[dict]:
    """Return the forms from the header: name, struct kind or None, scalar names."""
    text = HEADER.read_text(encoding="utf-8")
    found = []
    for name, params in DECL.findall(text):
        if name.endswith("_f32"):
            continue
        struct = None
        scalars: list[str] = []
        for part in [p.strip() for p in params.split(",")]:
            words = part.split()
            if words[-1].lstrip("*") in ("section", "culvert"):
                struct = words[-1].lstrip("*")
            elif words[-1].lstrip("*") == "reach":
                scalars.extend(REACH)
            else:
                scalars.append(words[-1])
        found.append(
            {
                "name": name,
                "struct": struct,
                "scalars": scalars,
                "reach": "reach" in params,
            }
        )
    return found


def signature(f: dict) -> tuple[str, str]:
    """Return the C argument list and the Excel type text."""
    args, types = [], "Q"
    if f["struct"]:
        args += ["XLOPER12 *input", "XLOPER12 *input_sd"]
        types += "QQ"
    args += [f"double {s}" for s in f["scalars"]] + [f"double {s}_sd" for s in f["scalars"]]
    types += "B" * (2 * len(f["scalars"])) + "$"
    return ", ".join(args), types


def call_args(f: dict) -> str:
    """Return the arguments of the C _u call, before the output pointer."""
    parts = []
    if f["struct"]:
        parts.append("&s")
    if f["reach"]:
        parts.append("&r")
        rest = f["scalars"][len(REACH) :]
    else:
        rest = f["scalars"]
    parts += [f"(rm_measured){{{s}, {s}_sd}}" for s in rest]
    return ", ".join(parts)


def gen_list(fs: list[dict]) -> str:
    """Return the list file text: one row for each form with an uncertainty."""
    banner = (
        "/* Written by tools/gen_xll_uncertain.py: do not edit. "
        "One row for each form with an uncertainty. */"
    )
    out = [banner]
    for f in fs:
        _, types = signature(f)
        lead = f"{f['struct']} range, its std_dev range, " if f["struct"] else ""
        help_text = (
            f"Uncertain form of {f['name']}: gives value, std_dev, note. Inputs: "
            + lead
            + ", ".join(f["scalars"])
            + "; then one std_dev for each of these scalars."
        )
        out.append(f'UUDF({f["name"]}, {f["name"].upper()}, "{types}", "{help_text}")')
    return "\n".join(out) + "\n"


def gen_udf(fs: list[dict]) -> str:
    """Return the C text of the UDF wrappers."""
    out = ["/* Written by tools/gen_xll_uncertain.py: do not edit. */"]
    for f in fs:
        args, _ = signature(f)
        n = f["name"]
        out.extend((
            f"__declspec(dllexport) XLOPER12 *WINAPI xll_{n}_U({args});",
            f"XLOPER12 *WINAPI xll_{n}_U({args}) {{",
        ))
        out.append("    int32_t code = 0; rm_measured_out out = {0};")
        if f["struct"]:
            zeros = ", ".join(["{0, 0}"] * (4 if f["struct"] == "section" else 6))
            k = f["struct"]
            out.extend((
                f"    rm_fluidchannel_{k}_u s = {{{zeros}, 0}};",
                f"    code = unpack_{k}_u(input, input_sd, &s);",
            ))
            out.append("    if (code != 0) { return finish(code, 0); }")
        if f["reach"]:
            r = ", ".join(f"{{{s}, {s}_sd}}" for s in REACH)
            out.append(f"    rm_fluidchannel_reach_u r = {{{r}}};")
        out.extend((
            f"    code = rm_fluidchannel_{n}_u({call_args(f)}, &out, NULL);",
            "    return finish_u(code, &out);",
        ))
        out.append("}")
    return "\n".join(out) + "\n"


def value_of(f: dict, name: str) -> float:
    """Return the test value of one scalar input."""
    return OVERRIDES.get(f["name"], {}).get(name, DEFAULTS[name])


def struct_lines(f: dict) -> list[str]:
    """Return the C lines that build the struct input of one case."""
    k = f["struct"]
    ln = STRUCT_LEN[k]
    fields = ", ".join(repr(v * 1.0) for v in STRUCT_VALUES[k])
    devs = ", ".join(["0.01"] * ln)
    pairs = ", ".join(f"{{fields[{i}], deviations[{i}]}}" for i in range(ln - 1))
    return [
        f"    static const double fields[{ln}] = {{{fields}}};",
        f"    static const double deviations[{ln}] = {{{devs}}};",
        (
            f"    make_range(&range[0], cells[0], fields, {ln});"
            f" make_range(&range[1], cells[1], deviations, {ln});"
        ),
        f"    rm_fluidchannel_{k}_u s = {{{pairs}, (int32_t)fields[{ln - 1}]}};",
    ]


def case_lines(f: dict) -> list[str]:
    """Return the C lines of one UDF case."""
    args, _ = signature(f)
    n = f["name"]
    out = [f"static int ucase_{n}(HMODULE module, int bad) {{"]
    bare = ", ".join(re.sub(r"\w+$", "", a).strip() for a in args.split(", "))
    out.extend((
        f"    XLOPER12 *(WINAPI *call)({bare}) = NULL;",
        f'    FARPROC address = GetProcAddress(module, "xll_{n}_U");',
    ))
    out.append("    memcpy((void *)&call, (const void *)&address, sizeof(call));")
    missing = '    if (call == NULL) { (void)fprintf(stderr, "missing UDF row: '
    out.append(missing + f'rm_fluidchannel_{n}_U\\n"); return 1; }}')
    decl = "    rm_measured_out out = {0}; XLOPER12 cells[2][7]; XLOPER12 range[2];"
    out.append(decl + " (void)cells; (void)range;")
    if f["struct"]:
        out.extend(struct_lines(f))
    if f["reach"]:
        r = ", ".join(f"{{{value_of(f, s)!r}, {abs(value_of(f, s)) * 0.01!r}}}" for s in REACH)
        out.append(f"    rm_fluidchannel_reach_u r = {{{r}}};")
    out.extend(
        f"    double {s} = {value_of(f, s)!r}; double {s}_sd = {abs(value_of(f, s)) * 0.01!r};"
        for s in f["scalars"]
    )
    last = f["scalars"][-1]
    out.extend((
        f"    if (bad != 0) {{ {last}_sd = -1.0; }}",
        f"    int32_t status = rm_fluidchannel_{n}_u({call_args(f)}, &out, NULL);",
    ))
    call_in = ", ".join(
        (["&range[0]", "&range[1]"] if f["struct"] else [])
        + f["scalars"]
        + [f"{s}_sd" for s in f["scalars"]]
    )
    out.extend((f'    return ucase_check("{n}", bad, status, &out, call({call_in}));', "}"))
    return out


def gen_cases(fs: list[dict]) -> str:
    """Return the C text of the UDF cases."""
    banner = (
        "/* Written by tools/gen_xll_uncertain.py: do not edit. "
        "Each case: UDF against the C call. */"
    )
    out = [banner]
    for f in fs:
        out.extend(case_lines(f))
    out.append("static int uncertain_cases(HMODULE module) {\n    int failures = 0;")
    out.extend(
        f"    failures += ucase_{f['name']}(module, 0) + ucase_{f['name']}(module, 1);" for f in fs
    )
    out.append("    return failures;\n}")
    return "\n".join(out) + "\n"


def outputs() -> dict[pathlib.Path, str]:
    """Return each output path with its text."""
    fs = forms()
    return {OUT_LIST: gen_list(fs), OUT_UDF: gen_udf(fs), OUT_CASES: gen_cases(fs)}


def main() -> int:
    """Write the outputs, or check them with --check."""
    files = outputs()
    if "--check" in sys.argv:
        for path, text in files.items():
            if not path.exists() or path.read_text(encoding="utf-8") != text:
                print(
                    f"{path.relative_to(ROOT)} is not the output of tools/gen_xll_uncertain.py",
                    file=sys.stderr,
                )
                return 1
        return 0
    for path, text in files.items():
        path.write_text(text, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main())
