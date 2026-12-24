"""Write the measured (_u, _f32_u) declarations of the optional uncertainty header.

Each `_propagate` declaration of capi/include/ricemath_fluid_channel_uncertain.h gives one `_u`
and one `_f32_u` declaration: plain parameter order, real numbers as measured structs, one
measured output, the trailing error detail. The block between the BEGIN and END markers is
replaced. `--check` only compares.
"""

import re
import sys
from pathlib import Path

HEADER = Path(__file__).resolve().parent.parent / "capi/include/ricemath_fluid_channel_uncertain.h"
BEGIN = "/* BEGIN MEASURED CALLS (tools/gen_capi_measured.py) */"
END = "/* END MEASURED CALLS */"
DROP = {"std_dev", "corr", "out_value", "out_std_dev", "out_note", "out_grad"}
DECL = re.compile(r"^int32_t (rm_fluidchannel_\w+?)_propagate(_f32)?\((.*)\);$")


def convert(name: str, params: str, *, f32: bool) -> str:
    """Return the measured declaration for one propagate declaration."""
    suffix = "_f32" if f32 else ""
    measured = "rm_measured" + suffix
    out = []
    for param in params.split(", "):
        ident = param.split("*")[-1].split()[-1]
        if ident in DROP or ident == "detail":
            continue
        if param.startswith(("double ", "float ")):
            out.append(f"{measured} {ident}")
        elif re.match(r"const rm_fluidchannel_(section|reach|culvert)(_f32)? \*", param):
            out.append(re.sub(r"(rm_fluidchannel_\w+?)( \*)", r"\1_u\2", param, count=1))
        else:
            print(f"unexpected parameter: {param}")
            raise SystemExit(1)
    out.append(f"{measured.replace('measured', 'measured_out')} *out")
    out.append("rm_fluidchannel_error_detail *detail")
    return f"int32_t {name}{suffix}_u({', '.join(out)});"


def block(text: str) -> str:
    """Return all measured declarations for the declarations in text."""
    lines = []
    for line in text.splitlines():
        m = DECL.match(line)
        if m and not m.group(2):
            lines.append(convert(m.group(1), m.group(3), f32=False))
        elif m:
            lines.append(convert(m.group(1), m.group(3), f32=True))
    return "\n".join(lines)


def main() -> int:
    """Rewrite or check the generated block."""
    text = HEADER.read_text()
    head, rest = text.split(BEGIN, 1)
    old, tail = rest.split(END, 1)
    new = f"{BEGIN}\n{block(head + tail)}\n"
    if old == new[len(BEGIN) :]:
        return 0
    if "--check" in sys.argv:
        print("measured declarations are out of date; run tools/gen_capi_measured.py")
        return 1
    HEADER.write_text(head + new + END + tail)
    return 0


if __name__ == "__main__":
    sys.exit(main())
