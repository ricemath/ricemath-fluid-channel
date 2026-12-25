"""Gate check: each C function with an uncertainty form has a measured generic in fortran/.

Run: python3 -I tools/check_fortran_uncertainty.py [--self-test]

The check reads the C headers in capi/include/. A function has an uncertainty form when a header
declares `rm_fluidchannel_<name>_u(` or `rm_fluidchannel_<name>_propagate(`; the `_f32` forms count
with the f64 form. The Fortran form is `module procedure m_<name>` in the generic `fc_<name>` of
fortran/src/ricemath_fluidchannel.f90 (written by tools/gen_fortran_measured.py). A function that
cannot have a Fortran form goes in EXCLUDED with its reason.
"""

import importlib.util
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
MODULE = ROOT / "fortran" / "src" / "ricemath_fluidchannel.f90"

# name -> reason. "Not written yet" is not a reason. Empty: none of the functions is excluded.
_spec = importlib.util.spec_from_file_location(
    "check_ada_uncertainty", ROOT / "tools" / "check_ada_uncertainty.py"
)
if _spec is None or _spec.loader is None:
    raise ImportError("cannot load tools/check_ada_uncertainty.py")
_ada = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(_ada)
c_functions = _ada.c_functions
bad_reasons = _ada.bad_reasons

EXCLUDED: dict[str, str] = {}

FORM = re.compile(r"module procedure m_([a-z0-9_]+)")


def fortran_forms(text: str) -> set[str]:
    """Return the names that have a measured module procedure."""
    return set(FORM.findall(text))


def missing(include_dir: pathlib.Path, text: str, excluded: dict[str, str]) -> list[str]:
    """Return the sorted C function names with no Fortran form and no reason."""
    have = fortran_forms(text)
    return sorted(n for n in c_functions(include_dir) if n not in have and n not in excluded)


def self_test() -> int:
    """Check that a removed form fails and names the function."""
    include = ROOT / "capi" / "include"
    text = MODULE.read_text(encoding="utf-8")
    for name in ("parabola_area", "bedload_eb", "sequent_depth", "standard_step_depth"):
        if name not in fortran_forms(text):
            print(f"self-test: {name} form not found in fortran/src", file=sys.stderr)
            return 1
        cut = text.replace(f"module procedure m_{name}\n", "")
        if name not in missing(include, cut, {}):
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
        print(f"check_fortran_uncertainty: {name} has no real reason", file=sys.stderr)
        status = 1
    text = MODULE.read_text(encoding="utf-8")
    for name in missing(ROOT / "capi" / "include", text, EXCLUDED):
        print(f"check_fortran_uncertainty: no Fortran uncertainty form for {name}", file=sys.stderr)
        status = 1
    return status


if __name__ == "__main__":
    sys.exit(main())
