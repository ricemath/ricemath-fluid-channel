"""Gate check: each C function with an uncertainty form has a _U function in excel-xll/.

Run: python3 -I tools/check_xll_uncertainty.py [--self-test]

The check reads the C headers in capi/include/. A function has an uncertainty form when a header
declares `rm_fluidchannel_<name>_u(` or `rm_fluidchannel_<name>_propagate(`. The XLL form is the
row `UUDF(<name>, ...)` of excel-xll/src/uncertain_list.h (written by tools/gen_xll_uncertain.py).
A function that cannot have an XLL form goes in EXCLUDED with its reason.
"""

import importlib.util
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
LIST = ROOT / "excel-xll" / "src" / "uncertain_list.h"

_spec = importlib.util.spec_from_file_location(
    "check_ada_uncertainty", ROOT / "tools" / "check_ada_uncertainty.py"
)
if _spec is None or _spec.loader is None:
    sys.exit("cannot load tools/check_ada_uncertainty.py")
_ada = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(_ada)
c_functions = _ada.c_functions
bad_reasons = _ada.bad_reasons

# name -> reason. "Not written yet" is not a reason. Empty: none of the functions is excluded.
EXCLUDED: dict[str, str] = {}

ROW = re.compile(r"^UUDF\(([a-z0-9_]+),", re.MULTILINE)


def xll_forms(text: str) -> set[str]:
    """Return the names that have a UUDF row."""
    return set(ROW.findall(text))


def missing(
    include_dir: pathlib.Path, text: str, excluded: dict[str, str]
) -> list[str]:
    """Return the sorted C function names with no XLL form and no reason."""
    have = xll_forms(text)
    return sorted(
        n for n in c_functions(include_dir) if n not in have and n not in excluded
    )


def self_test() -> int:
    """Check that a removed row fails and names the function."""
    include = ROOT / "capi" / "include"
    text = LIST.read_text(encoding="utf-8")
    for name in ("parabola_area", "bedload_eb", "sequent_depth", "standard_step_depth"):
        cut = "\n".join(
            ln for ln in text.splitlines() if not ln.startswith(f"UUDF({name},")
        )
        if name not in xll_forms(text) or name not in missing(include, cut, {}):
            print(
                f"self-test: a removed row of {name} was not reported", file=sys.stderr
            )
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
        print(f"check_xll_uncertainty: {name} has no real reason", file=sys.stderr)
        status = 1
    text = LIST.read_text(encoding="utf-8")
    for name in missing(ROOT / "capi" / "include", text, EXCLUDED):
        print(
            f"check_xll_uncertainty: no XLL uncertainty form for {name}",
            file=sys.stderr,
        )
        status = 1
    return status


if __name__ == "__main__":
    sys.exit(main())
