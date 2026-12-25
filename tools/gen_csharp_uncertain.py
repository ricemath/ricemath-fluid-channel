"""Writes csharp/src/Uncertain.Generated.cs and csharp/src/NativeUncertain.cs.

The input is capi/include/ricemath_fluid_channel_uncertain.h (the _propagate prototypes) and the
plain C# methods in csharp/src/FluidChannel.cs. One method pair is written for each plain double
method that has a _propagate entry point. Run it from the repository root; the gate checks that the
two files are what it writes (python3 tools/gen_csharp_uncertain.py --check).
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADER = (ROOT / "capi/include/ricemath_fluid_channel_uncertain.h").read_text()
PLAIN = (ROOT / "csharp/src/FluidChannel.cs").read_text()

SLOTS = {"section": 2, "culvert": 5, "reach": 5}


def pascal(s: str) -> str:
    """Return PascalCase for a snake_case name."""
    return "".join(p[:1].upper() + p[1:] for p in s.split("_"))


def camel(s: str) -> str:
    """Return camelCase for a snake_case name."""
    p = pascal(s)
    return p[:1].lower() + p[1:]


def prototypes() -> list[tuple[str, list[tuple[str, str]]]]:
    """Return the _propagate prototypes that have a plain C# method."""
    out = []
    for m in re.finditer(r"int32_t rm_fluidchannel_(\w+?)_propagate\((.*?)\);", HEADER):
        name, params = m.group(1), m.group(2)
        items = []
        for raw in params.split(","):
            p = raw.strip()
            if p.startswith("const double *std_dev"):
                break
            kind = re.match(r"const rm_fluidchannel_(section|culvert|reach) \*(\w+)", p)
            if kind:
                items.append((kind.group(1), kind.group(2)))
            else:
                items.append(("double", p.split()[-1]))
        if f"public static double {pascal(name)}(" in PLAIN:
            out.append((name, items))
    return out


def count(items: list[tuple[str, str]]) -> int:
    """Return the number of deviation slots of the inputs."""
    return sum(SLOTS.get(k, 1) for k, _ in items)


def native_decl(name: str, items: list[tuple[str, str]]) -> str:
    """Return the LibraryImport declaration."""
    args = []
    for k, n in items:
        if k == "double":
            args.append(f"double {camel(n)}")
        else:
            args.append(f"in Native{k.capitalize()} {camel(n)}")
    args += [
        "double* stdDev",
        "double* corr",
        "out double value",
        "out double stdDevOut",
        "out int note",
        "double* grad",
        "out NativeDetail detail",
    ]
    return (
        f"    [LibraryImport(Library)]\n"
        f"    internal static partial int rm_fluidchannel_{name}_propagate({', '.join(args)});\n"
    )


def method(name: str, items: list[tuple[str, str]]) -> str:
    """Return the Propagate method and the Measured overload."""
    P = pascal(name)
    n = count(items)
    sig = []
    for k, nm in items:
        t = {"section": "Section", "culvert": "Culvert", "reach": "Reach"}.get(
            k, "double"
        )
        sig.append(f"{t} {camel(nm)}")
    sig_s = ", ".join(
        [*sig, "ReadOnlySpan<double> stdDev", "ReadOnlySpan<double> corr"]
    )
    pre, call, names = [], [], []
    for k, nm in items:
        c = camel(nm)
        if k == "double":
            call.append(c)
            names.append(f'"{nm}"')
        else:
            pre.append(f"        var {c}Native = {c}.ToNative();")
            call.append(f"in {c}Native")
            names.append(f"..{k.capitalize()}Names({c})")
    call += [
        "sd",
        "cr",
        "out double value",
        "out double spread",
        "out int note",
        "gp",
        "out NativeDetail detail",
    ]
    mp = []
    for k, nm in items:
        t = {
            "section": "MeasuredSection",
            "culvert": "MeasuredCulvert",
            "reach": "MeasuredReach",
        }.get(k, "Measured")
        mp.append(f"{t} {camel(nm)}")
    parts = []
    for k, nm in items:
        c = camel(nm)
        parts.append(f"..{c}.Slots()" if k != "double" else f"{c}.StdDev")
    nominal = []
    for k, nm in items:
        c = camel(nm)
        nominal.append(f"{c}.Nominal" if k != "double" else f"{c}.Value")
    doc2 = (
        '    /// <summary>The same calculation with one <see cref="Measured"/> number '
        "for each input, in the order of the plain call.</summary>"
    )
    doc1 = (
        f"    /// <summary>Calls <c>rm_fluidchannel_{name}_propagate</c>"
        f": nominal inputs, {n} standard deviations and an optional row-major "
        f"{n} x {n} correlation matrix (empty for independent inputs).</summary>"
    )
    return f"""{doc1}
    public static MeasuredResult {P}Propagate({sig_s})
    {{
        CheckLengths(stdDev, corr, {n});
{chr(10).join(pre)}
        var gradient = new double[{n}];
        fixed (double* sd = stdDev)
        fixed (double* cr = corr)
        fixed (double* gp = gradient)
        {{
            int code = Native.rm_fluidchannel_{name}_propagate({", ".join(call)});
            Check(code, in detail);
            return MeasuredResult.From(note, value, spread, gradient, [{", ".join(names)}]);
        }}
    }}

{doc2}
    public static MeasuredResult {P}({", ".join(mp)})
    {{
        double[] stdDev = [{", ".join(parts)}];
        return {P}Propagate({", ".join(nominal)}, stdDev, default);
    }}
"""


def main() -> int:
    """Write or check the two files."""
    protos = prototypes()
    gen = [
        "// <auto-generated> by tools/gen_csharp_uncertain.py; do not edit. </auto-generated>",
        "namespace RiceMath.FluidChannel;",
        "",
        "public static unsafe partial class FluidChannel",
        "{",
    ]
    gen.append("\n".join(method(n, i) for n, i in protos))
    gen.append("}")
    nat = [
        "// <auto-generated> by tools/gen_csharp_uncertain.py; do not edit. </auto-generated>",
        "using System.Runtime.InteropServices;",
        "",
        "namespace RiceMath.FluidChannel;",
        "",
        "internal static unsafe partial class Native",
        "{",
        "    [LibraryImport(Library)]",
        "    internal static partial IntPtr rm_fluidchannel_note_text(int note);",
        "",
    ]
    nat.append("\n".join(native_decl(n, i) for n, i in protos))
    nat.append("}")
    files = {
        ROOT / "csharp/src/Uncertain.Generated.cs": "\n".join(gen) + "\n",
        ROOT / "csharp/src/NativeUncertain.cs": "\n".join(nat) + "\n",
    }
    bad = 0
    for p, text in files.items():
        if "--check" in sys.argv:
            if not p.exists() or p.read_text() != text:
                print(f"{p} is not what the generator writes")
                bad = 1
        else:
            p.write_text(text)
    print(f"{len(protos)} functions")
    return bad


sys.exit(main())
