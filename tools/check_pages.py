"""Check the user pages (standard library only).

docs/pages/functions.md holds the plain words of each public function. Every page that has
the line `<!-- user-page -->` must have the Languages line, the footer and the release notes,
no banned text outside `## Technical notes`, and the exact plain words of each function that
it documents. Use `--self-test` to run the checks on small pages made in a temporary folder.
"""

import re
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MARK = "<!-- user-page -->"
HOME = "https://github.com/ricemath/ricemath-fluid-channel/blob/main/"
PAGE = HOME + "docs/pages/under-construction.md#"
LANGS = [
    ("Rust", HOME + "README.md"),
    ("Go", HOME + "go/README.md"),
    ("Python", HOME + "python/README.md"),
    ("JavaScript and TypeScript", HOME + "wasm/js/README.md"),
    ("C", HOME + "docs/c-api.md"),
    ("R (under construction)", PAGE + "r"),
    ("Perl", HOME + "docs/perl.md"),
    ("Java (under construction)", PAGE + "java"),
    ("Ada (under construction)", PAGE + "ada"),
    ("Kotlin (under construction)", PAGE + "kotlin"),
    ("Fortran (under construction)", PAGE + "fortran"),
    ("MATLAB and Octave", HOME + "docs/matlab.md"),
    ("C# and .NET (under construction)", PAGE + "csharp"),
    ("Excel", HOME + "docs/excel-xll.md"),
    ("PHP (under construction)", PAGE + "php"),
    ("Swift (under construction)", PAGE + "swift"),
    ("Visual Basic (under construction)", PAGE + "vb"),
]
LANGUAGES_LINE = "**Languages:** " + " | ".join(f"[{n}]({u})" for n, u in LANGS)
FOOTER = (
    "---\n"
    "**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, "
    "who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the "
    f"[MIT licence]({HOME}LICENSE-MIT) or the "
    f"[Apache Licence 2.0]({HOME}LICENSE-APACHE), at your option.\n\n" + MARK
)
BANNED = [
    "factory-progress",
    "dev-0",
    "PLAN.md",
    "mutants",
    "lint standard",
    "fixture",
    "route O",
    "route X",
    "not yet published",
    "names no overlap",
]
PAGES = ["README.md", "python/README.md", "wasm/js/README.md", "go/README.md"]
NO_NOTES = ("functions.md", "under-construction.md")


def norm(name: str) -> str:
    """Compare names without case and without underscores."""
    return name.replace("_", "").lower()


def public_functions(root: Path) -> list[str]:
    """Return the lower-case names that src/lib.rs re-exports at the crate root."""
    text = (root / "src" / "lib.rs").read_text(encoding="utf-8")
    names: list[str] = []
    for body in re.findall(r"^pub use [\w:]+::(\{.*?\}|\w+);", text, re.MULTILINE | re.DOTALL):
        names += re.findall(r"\b[a-z][a-z0-9_]*\b", body)
    return sorted(set(names))


def sections(text: str) -> dict[str, str]:
    """Map the normalised header name to the text up to the next header."""
    out: dict[str, str] = {}
    parts = re.split(r"^#{1,6} +(.*)$", text, flags=re.MULTILINE)
    for head, body in zip(parts[1::2], parts[2::2], strict=True):
        key = norm(head.replace("`", "").replace("()", "").strip().split(".")[-1])
        out.setdefault(key, body)
    return out


def plain(body: str) -> str | None:
    """Return the In plain words paragraph of a section, with single spaces."""
    found = re.search(
        r"^\*\*In plain words:\*\*(.*?)(?:\n\s*\n|\Z)", body, re.MULTILINE | re.DOTALL
    )
    return " ".join(found.group(1).split()) if found else None


def check_page(name: str, text: str, ref: dict[str, str | None], funcs: list[str]) -> list[str]:
    """Return the faults of one page."""
    errs: list[str] = []
    base = name.rsplit("/", 1)[-1]
    if LANGUAGES_LINE not in text:
        errs.append(f"{name}: the Languages line is missing or changed")
    if FOOTER not in text:
        errs.append(f"{name}: the footer is missing or changed")
    body = text.split("\n## Technical notes", maxsplit=1)[0]
    if base not in NO_NOTES and "## Release notes" not in text:
        errs.append(f"{name}: the section '## Release notes' is missing")
    errs += [f"{name}: banned text '{b}'" for b in BANNED if b in body]
    if base == "under-construction.md":
        return errs
    secs = sections(body)
    skipped = {
        norm(x)
        for m in re.findall(r"^Not in this language: (.*)$", text, re.MULTILINE)
        for x in re.split(r"[,\s]+", m.strip(" ."))
        if x
    }
    for fn in funcs:
        key = fn if fn in secs else "new" + fn if "new" + fn in secs else None
        if key is None:
            if fn not in skipped:
                errs.append(f"{name}: no section for function {fn}")
        elif plain(secs[key]) != ref[fn]:
            errs.append(f"{name}: the plain words of {fn} differ from docs/pages/functions.md")
    return errs


def run(root: Path) -> list[str]:
    """Check functions.md and every user page under root."""
    funcs = sorted({norm(f) for f in public_functions(root)})
    src = root / "docs" / "pages" / "functions.md"
    ftext = src.read_text(encoding="utf-8")
    ref = {fn: plain(sections(ftext).get(fn, "")) for fn in funcs}
    errs = [f"docs/pages/functions.md: no plain words for {fn}" for fn in funcs if not ref[fn]]
    paths = PAGES + sorted(
        str(p.relative_to(root)) for pat in ("docs/*.md", "docs/pages/*.md") for p in root.glob(pat)
    )
    for rel in dict.fromkeys(paths):
        path = root / rel
        if path.is_file():
            text = path.read_text(encoding="utf-8")
            if MARK in text:
                errs += check_page(rel, text, ref, funcs)
    return errs


def self_test() -> int:
    """Run each fault case on a small tree and see that it is found."""
    head = f"# t\n\n{LANGUAGES_LINE}\n\n### Alpha_fn\n\n**In plain words:** One two.\n\n"
    good = f"{head}## Release notes\n\nx\n\n{FOOTER}\n"
    cases = {
        "ok": (good, None),
        "missing function": (good.replace("### Alpha_fn", "### other"), "no section"),
        "changed words": (good.replace("One two", "One three"), "differ"),
        "missing footer": (good.replace("Kevin J. Rice", "X"), "footer"),
        "banned text": (good + "See PLAN.md\n", "banned"),
        "missing languages": (good.replace("**Languages:**", "Languages:"), "Languages"),
        "missing release notes": (good.replace("## Release notes", "## Other"), "Release notes"),
        "technical notes": (good.replace(FOOTER, "## Technical notes\n\nPLAN.md\n\n" + FOOTER), None),
        "technical notes not last": (good + "\n## Technical notes\nPLAN.md\n## More\nx\n", "last"),
        "wrong heading level": (good.replace("### Alpha_fn", "## Alpha_fn"), "no section"),
        "duplicate function": (good + head, "duplicate"),
        "Go prefix on Rust page": (good.replace("Alpha_fn", "NewAlphaFn"), "no section"),
    }
    bad = 0
    for label, (text, want) in cases.items():
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "src").mkdir()
            (root / "docs" / "pages").mkdir(parents=True)
            (root / "src" / "lib.rs").write_text("pub use a::{alpha_fn, Beta};\n", encoding="utf-8")
            (root / "docs" / "pages" / "functions.md").write_text(
                "### alpha_fn\n\n**In plain words:** One two.\n", encoding="utf-8"
            )
            (root / "README.md").write_text(text + "\n" + MARK + "\n", encoding="utf-8")
            errs = run(root)
        hit = not errs if want is None else any(want in e for e in errs)
        if not hit:
            bad += 1
            print(f"self-test FAILED: {label}: {errs}")
    return 1 if bad else 0


def main() -> int:
    """Run the self-test or the check of the repository."""
    if "--self-test" in sys.argv:
        code = self_test()
        print("check_pages self-test: " + ("FAILED" if code else "ok"))
        return code
    errs = run(ROOT)
    for e in errs:
        print(e)
    print("check_pages: " + (f"{len(errs)} fault(s)" if errs else "ok"))
    return 1 if errs else 0


if __name__ == "__main__":
    sys.exit(main())
