"""Write python/pyo3/src/keep.rs: one pointer to every C function of the capi headers.

The pyo3 module links the capi crate as a Rust library. A used static that holds the address of
each exported function makes the linker keep the exports in the module file, so the ctypes layer
can load that file as the C library. Usage: gen_keep.py [--check | --self-test]; --check writes
nothing and fails when keep.rs differs from the generated text.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADERS = sorted((ROOT / "capi/include").glob("*.h"))
SOURCES = ROOT / "capi/src"
TARGET = ROOT / "python/pyo3/src/keep.rs"
CRATE = "ricemath_fluid_channel_capi"
DECLARATION = re.compile(r"^[A-Za-z_][\w \*]*?\b(rm_fluid\w+)\(", re.MULTILINE)


def exported_names() -> list[str]:
    """Return the sorted names of the functions that the headers declare."""
    names = set()
    for header in HEADERS:
        names.update(DECLARATION.findall(header.read_text(encoding="utf-8")))
    return sorted(names)


def module_paths() -> dict[str, str]:
    """Map each source file of capi/src to its module path inside the crate."""
    paths = {"lib.rs": ""}
    paths["number_forms.rs"] = "number_forms::"
    paths["expansion.rs"] = "expansion::"
    paths["uncertain.rs"] = "uncertain::"
    paths["measured.rs"] = "uncertain::measured::"
    return paths


def locate(name: str, paths: dict[str, str]) -> str:
    """Return the crate path of the function name, from the source file that spells it."""
    word = re.compile(r"\b" + re.escape(name) + r"\b")
    found = [
        prefix
        for file, prefix in sorted(paths.items())
        if word.search(re.sub(r"//[^\n]*", "", (SOURCES / file).read_text(encoding="utf-8")))
    ]
    if len(found) != 1:
        message = f"gen_keep: {name} is in {len(found)} source files of capi/src"
        raise SystemExit(message)
    return f"{CRATE}::{found[0]}{name}"


def render(skip: str = "") -> str:
    """Return the text of keep.rs; skip names a function to leave out (for the self test)."""
    paths = module_paths()
    names = [name for name in exported_names() if name != skip]
    lines = [
        "//! Pointers to every C function of the capi crate, so that the linker keeps them.",
        "//!",
        "//! Made by `tools/gen_keep.py` from the C headers. Do not edit it by hand.",
        "",
        "use core::sync::atomic::AtomicPtr;",
        "",
        "/// Count of the exported C functions.",
        f"const COUNT: usize = {len(names)};",
        "",
        "/// One pointer for each exported C function. The static is never read: it only keeps the",
        "/// exports in the module file.",
        "#[used]",
        "pub(crate) static KEEP: [AtomicPtr<()>; COUNT] = [",
    ]
    lines += [f"    AtomicPtr::new({locate(name, paths)} as *mut ())," for name in names]
    lines.append("];")
    return "\n".join(lines) + "\n"


def main() -> int:
    """Write keep.rs, or with --check compare it."""
    if "--self-test" in sys.argv[1:]:
        # A header function that is missing from keep.rs must make the check fail.
        missing = render(skip=exported_names()[0]) == TARGET.read_text(encoding="utf-8")
        if missing or render() != TARGET.read_text(encoding="utf-8"):
            print("gen_keep: self test failed", file=sys.stderr)
            return 1
        return 0
    text = render()
    if "--check" in sys.argv[1:]:
        if not TARGET.exists() or TARGET.read_text(encoding="utf-8") != text:
            print("gen_keep: python/pyo3/src/keep.rs is not the generated text", file=sys.stderr)
            return 1
        return 0
    TARGET.write_text(text, encoding="utf-8")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
