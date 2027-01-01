"""Rustdoc section check (standard library only): python3 -I tools/lint/check_fn_docs.py [ROOT].

Every `pub fn` in ROOT/src/**/*.rs (ROOT defaults to this repository) needs the headings
`# Usage`, `# Examples` and `# See also` in the `///` block above it, and `# Errors` when its
return type names `Result`. A heading inside a code fence does not count. `pub(crate)` and the
other restricted forms are not public. Block comments and `#[doc]` attributes are not read.

Prints `<file>:<line>: <name>: missing <sections>` per fault and exits 1; also exits 1 when it
finds no public function.
"""

import pathlib
import re
import sys

PUB_FN = re.compile(r'pub\s+(?:(?:const|async|unsafe|extern(?:\s+"[^"]*")?)\s+)*fn\s+(\w+)')
WHERE = re.compile(r"\bwhere\b")
SECTIONS = ("Usage", "Examples", "See also")
OPEN = "([{<"
CLOSE = ")]}>"


def returns_result(signature: str) -> bool:
    """Tell whether the return type of a signature, which may run on into its body, is a Result."""
    depth = 0
    arrow = None
    i = 0
    while i < len(signature):
        if signature.startswith("->", i):
            if depth == 0:
                arrow = i + 2
            i += 2
            continue
        c = signature[i]
        if depth == 0 and (c in "{;" or WHERE.match(signature, i)):
            break
        depth += (c in OPEN) - (c in CLOSE)
        i += 1
    return arrow is not None and re.search(r"\bResult\b", signature[arrow:i]) is not None


def headings(doc: list[str]) -> set[str]:
    """Return the level-one headings of a doc block that are outside code fences."""
    found = set()
    fence = ""
    for line in doc:
        text = line.strip()
        mark = re.match(r"`{3,}|~{3,}", text)
        if fence:
            if mark and mark.group() == text and text.startswith(fence):
                fence = ""
        elif mark:
            fence = mark.group()
        elif text.startswith("# "):
            found.add(text[2:].strip())
    return found


def check_file(text: str) -> tuple[int, list[tuple[int, str, list[str]]]]:
    """Return the number of public functions and (line, name, missing sections) per fault."""
    lines = text.splitlines()
    count = 0
    faults = []
    doc: list[str] = []
    attribute_depth = 0
    for number, raw in enumerate(lines, 1):
        s = raw.strip()
        if attribute_depth or s.startswith("#["):
            code = re.sub(r'"(?:\\.|[^"\\])*"', '""', s)
            attribute_depth += code.count("[") - code.count("]")
            # An item may follow its attribute on the same line.
            if attribute_depth or code.endswith("]"):
                continue
            s = s[s.rindex("]") + 1:].strip()
        if s.startswith("///") and not s.startswith("////"):
            doc.append(s[3:])
            continue
        if not s or (s.startswith("//") and not s.startswith("//!")):
            continue
        # Visibility and qualifiers may be on different lines from `fn`.
        signature = ""
        if re.match(r"pub\b", s):
            signature = "\n".join(x.split("//")[0] for x in [s, *lines[number:]])
        found = PUB_FN.match(signature)
        if found:
            count += 1
            wanted = [*SECTIONS, "Errors"] if returns_result(signature) else list(SECTIONS)
            have = headings(doc)
            missing = [f"# {name}" for name in wanted if name not in have]
            if missing:
                faults.append((number, found.group(1), missing))
        doc = []
    return count, faults


def main() -> None:
    """Check every .rs file below ROOT/src."""
    args = sys.argv[1:]
    root = pathlib.Path(args[0]) if args else pathlib.Path(__file__).resolve().parent.parent.parent
    total = 0
    bad = False
    for path in sorted((root / "src").rglob("*.rs")):
        # Generated forms use the documentation of their plain function.
        if "generated" in path.relative_to(root / "src").parts:
            continue
        count, faults = check_file(path.read_text(encoding="utf-8"))
        total += count
        for number, name, missing in faults:
            bad = True
            print(f"{path.relative_to(root)}:{number}: {name}: missing {', '.join(missing)}")
    if not total:
        print(f"check_fn_docs: no public function found below {root / 'src'}")
        sys.exit(1)
    if bad:
        sys.exit(1)
    print(f"check_fn_docs: ok, {total} public functions have their sections")


if __name__ == "__main__":
    main()
