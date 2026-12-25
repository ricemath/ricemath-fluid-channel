"""Gate check: each C function with an uncertainty form has a Measured overload in ada/.

Run: python3 -I tools/check_ada_uncertainty.py [--self-test]

The check reads the C headers in capi/include/. A function has an uncertainty form when a header
declares `rm_fluidchannel_<name>_u(` or `rm_fluidchannel_<name>_propagate(`; the `_f32` forms count
with the f64 form. The Ada form is a `function <Name> (...)` in ada/src/*.ads whose parameter list
names a `Measured` type. A function that cannot have an Ada form goes in EXCLUDED with its reason.
"""

import pathlib
import re
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parent.parent

# name -> reason. "Not written yet" is not a reason. Empty: none of the functions is excluded.
EXCLUDED: dict[str, str] = {}

DECL = re.compile(r"rm_fluidchannel_([a-z0-9_]+?)(?:_f32)?_(?:u|propagate)(?:_f32)?\(")


def c_functions(include_dir: pathlib.Path) -> set[str]:
    """Return the names of the C functions that have an uncertainty form."""
    names: set[str] = set()
    for header in sorted(include_dir.glob("*.h")):
        names.update(DECL.findall(header.read_text(encoding="utf-8")))
    return names


def ada_functions(src_dir: pathlib.Path) -> set[str]:
    """Return lower-case names of Ada functions with a Measured parameter."""
    names: set[str] = set()
    pattern = re.compile(r"\bfunction\s+(\w+)\s*([^;]*);", re.IGNORECASE)
    for spec in sorted(src_dir.glob("*.ads")):
        text = re.sub(r"--[^\n]*", "", spec.read_text(encoding="utf-8"))
        for name, rest in pattern.findall(text):
            if "measured" in rest.lower():
                names.add(name.lower())
    return names


def missing(include_dir: pathlib.Path, src_dir: pathlib.Path,
            excluded: dict[str, str]) -> list[str]:
    """Return the sorted C function names with no Ada form and no reason."""
    have = ada_functions(src_dir)
    return sorted(n for n in c_functions(include_dir) if n not in have and n not in excluded)


def bad_reasons(excluded: dict[str, str]) -> list[str]:
    """Return the names whose reason is empty or is 'not written yet'."""
    return sorted(n for n, why in excluded.items()
                  if not why.strip() or "not written yet" in why.lower())


def self_test() -> int:
    """Check that a removed form fails and names the function."""
    include = ROOT / "capi" / "include"
    have = ada_functions(ROOT / "ada" / "src")
    expect = sorted(n for n in c_functions(include) if n in have)
    if "flow_area" not in expect:
        print("self-test: flow_area form not found in ada/src", file=sys.stderr)
        return 1
    with tempfile.TemporaryDirectory() as tmp:
        copy = pathlib.Path(tmp)
        for spec in (ROOT / "ada" / "src").glob("*.ads"):
            text = spec.read_text(encoding="utf-8")
            text = re.sub(r"(?i)\bfunction\s+Flow_Area\b[^;]*;", "", text)
            (copy / spec.name).write_text(text, encoding="utf-8")
        if "flow_area" not in missing(include, copy, {}):
            print("self-test: a removed form was not reported", file=sys.stderr)
            return 1
    if bad_reasons({"x": "", "y": "Not written yet"}) != ["x", "y"]:
        print("self-test: bad reasons were not found", file=sys.stderr)
        return 1
    return 0


def main() -> int:
    """Run the check and return the exit status."""
    if "--self-test" in sys.argv:
        return self_test()
    status = 0
    for name in bad_reasons(EXCLUDED):
        print(f"check_ada_uncertainty: {name} has no real reason", file=sys.stderr)
        status = 1
    for name in missing(ROOT / "capi" / "include", ROOT / "ada" / "src", EXCLUDED):
        print(f"check_ada_uncertainty: no Ada uncertainty form for {name}", file=sys.stderr)
        status = 1
    return status


if __name__ == "__main__":
    sys.exit(main())
