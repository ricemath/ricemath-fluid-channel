"""Check shared user-page text and public function coverage with --self-test."""

import re
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MARK = "<!-- user-page -->"
HOME = "https://github.com/ricemath/ricemath-fluid-channel/blob/main/"
LANGS = [
    ("Rust", HOME + "README.md"),
    ("Go", HOME + "go/README.md"),
    ("Python", HOME + "python/README.md"),
    ("JavaScript and TypeScript", HOME + "wasm/js/README.md"),
    ("C", HOME + "docs/c-api.md"),
    ("R", HOME + "r/README.md"),
    ("Perl", HOME + "docs/perl.md"),
    ("Java", HOME + "java/README.md"),
    ("Ada", HOME + "docs/ada.md"),
    ("Kotlin", HOME + "kotlin/README.md"),
    ("Fortran", HOME + "fortran/README.md"),
    ("MATLAB and Octave", HOME + "docs/matlab.md"),
    ("C# and .NET", HOME + "csharp/README.md"),
    ("Excel", HOME + "docs/excel-xll.md"),
    ("PHP", HOME + "php/README.md"),
    ("Swift", HOME + "swift/README.md"),
    ("Visual Basic", HOME + "vb/README.md"),
    ("COBOL", HOME + "cobol/README.md"),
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
    "factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture",
    "route O", "route X", "not yet published", "names no overlap",
]
PAGES = ["README.md", "python/README.md", "wasm/js/README.md", "go/README.md", "fortran/README.md",
         "java/README.md", "csharp/README.md", "r/README.md", "kotlin/README.md", "php/README.md",
         "swift/README.md", "vb/README.md"]
PREP = "<!-- package: in preparation -->"
NO_NOTES = ("functions.md", "under-construction.md")
FLAGS = re.MULTILINE | re.DOTALL


def norm(name: str) -> str:
    """Compare names without case and without underscores."""
    return name.replace("_", "").lower()


def public_functions(root: Path) -> list[str]:
    """Find root function exports and the methods of exported public traits."""
    text = (root / "src/lib.rs").read_text(encoding="utf-8")
    names = re.findall(r"^pub fn (\w+)", text, re.MULTILINE)
    for module, body in re.findall(r"^pub use ([\w:]+)::(\{.*?\}|\w+);", text, FLAGS):
        names += re.findall(r"\b[a-z][a-z0-9_]*\b", body)
        path = root / "src" / (module.replace("::", "/") + ".rs")
        if path.is_file():
            source = path.read_text(encoding="utf-8")
            for trait, methods in re.findall(r"pub trait (\w+)\b(.*?)^}", source, FLAGS):
                # Float methods have function pages. ExactNumber methods describe
                # the input type and are covered by the trait's rustdoc instead.
                if trait == "Float" and re.search(rf"\b{trait}\b", body):
                    names += re.findall(r"^    fn (\w+)\(", methods, re.MULTILINE)
    # Generated forms share the page of their plain function.
    generated = root / "src/generated"
    made = {
        name for path in generated.glob("*.rs")
        for name in re.findall(r"^pub fn (\w+)", path.read_text(encoding="utf-8"), re.MULTILINE)
    }
    return sorted(set(names) - made)


def sections(text: str) -> dict[str, str]:
    """Map a function heading to its body; ignore fenced code examples."""
    text = re.sub(r"^(`{3,}|~{3,}).*?^\1[^\n]*$", "", text, flags=re.MULTILINE | re.DOTALL)
    parts = re.split(r"^#{1,6} +(.*)$", text, flags=re.MULTILINE)
    return {norm(h.replace("`", "").replace("()", "").strip().split(".")[-1]): b
            for h, b in zip(parts[1::2], parts[2::2], strict=True)}


def plain(body: str) -> str | None:
    """Return the plain words paragraph, preserving its words and punctuation."""
    found = re.search(r"^\*\*In plain words:\*\*([^\n]*(?:\n(?!\s*$).+)*)", body, re.MULTILINE)
    return " ".join(found.group(1).split()) if found else None


def check_page(name: str, text: str, ref: dict[str, str | None], funcs: list[str]) -> list[str]:
    """Return named faults, including omissions and changed shared text."""
    errs: list[str] = []
    base = name.rsplit("/", 1)[-1]
    if LANGUAGES_LINE not in text.splitlines():
        errs.append(f"{name}: the Languages line is missing or changed")
    if FOOTER not in text:
        errs.append(f"{name}: the footer is missing or changed")
    before, sep, notes = text.partition("\n## Technical notes\n")
    if sep and re.search(r"^#{1,2} ", notes, re.MULTILINE):
        errs.append(f"{name}: Technical notes must be the last section")
    if base not in NO_NOTES and "## Release notes" not in text.splitlines():
        errs.append(f"{name}: the section '## Release notes' is missing")
    errs += [f"{name}: banned text '{b}'" for b in BANNED if b.lower() in before.lower()]
    if base == "under-construction.md" or PREP in text.splitlines():
        return errs
    secs = sections(before)
    skipped = {
        norm(x.strip("`"))
        for m in re.findall(r"^Not in this language: (.*)$", before, re.MULTILINE)
        for x in re.split(r"[,\s]+", m.strip(" ."))
        if x
    }
    heads = re.findall(r"^#{3} +([^\n]+)$" if base == "functions.md" else
                       r"^#{1,6} +([^\n]+)$", before, re.MULTILINE)
    for fn in funcs:
        key = "new" + fn if name in ("go/README.md", "docs/go.md") and "new" + fn in secs else fn
        count = sum(key in sections(f"### {h}\n") for h in heads) if key in secs else 0
        if count > 1:
            errs.append(f"{name}: duplicate section for function {fn}")
        if not count and (fn not in skipped or base == "functions.md"):
            errs.append(f"{name}: no section for function {fn}")
        elif count and (not plain(secs[key]) or plain(secs[key]) != ref[fn]):
            errs.append(f"{name}: the plain words of {fn} differ from docs/pages/functions.md")
    return errs


def run(root: Path) -> list[str]:
    """Check the canonical function sections and all marked user pages."""
    names = public_functions(root)
    funcs = [norm(f) for f in names]
    ftext = (root / "docs/pages/functions.md").read_text(encoding="utf-8")
    secs = sections(ftext)
    ref = {fn: plain(secs.get(fn, "")) for fn in funcs}
    errs: list[str] = []
    for name, fn in zip(names, funcs, strict=True):
        if f"### {name}" not in ftext.splitlines():
            errs.append(f"docs/pages/functions.md: no Rust header for {name}")
        errs.extend(
            f"docs/pages/functions.md: no {label} for {name}"
            for label in ("In plain words", "Inputs", "Result", "It fails when", "Method")
            if not re.search(rf"\*\*{label}:\*\*[ \t]*\S", secs.get(fn, ""))
        )
    paths = PAGES + sorted(
        str(p.relative_to(root)) for pat in ("docs/*.md", "docs/pages/*.md") for p in root.glob(pat)
    )
    for rel in dict.fromkeys(paths):
        path = root / rel
        if path.is_file():
            text = path.read_text(encoding="utf-8")
            if MARK in text.splitlines():
                errs += check_page(rel, text, ref, funcs)
    return errs


def self_test() -> int:
    """Given small pages, when checking each mutation, then name its fault."""
    fields = "\n".join(f"- **{x}:** Text." for x in ("Inputs", "Result", "It fails when", "Method"))
    head = f"### alpha_fn\n\n**In plain words:** One two.\n\n{fields}\n\n"
    good = f"# t\n{LANGUAGES_LINE}\n{head}## Release notes\n\nx\n\n{FOOTER}\n"
    cases = [
        (good, "README.md", None),
        (good.replace("### alpha_fn", "### other"), "README.md", "no section"),
        (good.replace("One two", "One three"), "README.md", "differ"),
        (good.replace("Kevin J. Rice", "X"), "README.md", "footer"),
        (good + "See PLAN.md\n", "README.md", "banned"),
        (good.replace("**Languages:**", "Languages:"), "README.md", "Languages"),
        (good.replace("## Release notes", "## Other"), "README.md", "Release notes"),
        (good + "\n## Technical notes\nPLAN.md\n", "README.md", None),
        (good + "\n## Technical notes\nPLAN.md\n## More\nx\n", "README.md", "last"),
        (good.replace("### alpha_fn", "## alpha_fn"), "functions.md", "no section"),
        (good + head, "README.md", "duplicate"),
        (good.replace("alpha_fn", "NewAlphaFn"), "README.md", "no section"),
        (good.replace("alpha_fn", "NewAlphaFn"), "go/README.md", None),
        (good.replace(head, "Not in this language: alpha_fn\n"), "README.md", None),
        (good.replace(head, f"```rust\n{head}```\n"), "README.md", "no section"),
        (good.replace(head, ""), "kotlin/README.md", "no section"),
        (good.replace(head, "") + PREP + "\n", "kotlin/README.md", None),
    ]
    for page, name, want in cases:
        errs = check_page(name, page, {"alphafn": "One two."}, ["alphafn"])
        assert not errs if want is None else any(want in e and name in e for e in errs), errs
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        (root / "src").mkdir()
        (root / "docs/pages").mkdir(parents=True)
        (root / "src/lib.rs").write_text("pub use a::{alpha_fn, Beta};\npub use float::Float;\n")
        (root / "src/float.rs").write_text("pub trait Float {\n    fn sqrt(self) -> Self;\n}\n")
        (root / "docs/pages/functions.md").write_text(good)
        assert public_functions(root) == ["alpha_fn", "sqrt"]
        (root / "src/lib.rs").write_text(
            "pub use a::{alpha_fn, Beta};\npub use float::Float;\npub use number::ExactNumber;\n"
        )
        (root / "src/number.rs").write_text(
            "pub trait ExactNumber {\n    fn to_fraction(self) -> Option<u8>;\n}\n"
        )
        assert public_functions(root) == ["alpha_fn", "sqrt"]
        assert any("sqrt" in e for e in run(root))
        (root / "docs/pages/functions.md").write_text(good.replace("**Method:** Text.", ""))
        assert any("Method for alpha_fn" in e for e in run(root))
    print("check_pages self-test: ok")
    return 0


def main() -> int:
    """Run the self-test or the repository check."""
    if "--self-test" in sys.argv:
        return self_test()
    errs = run(ROOT)
    for err in errs:
        print(err)
    print("check_pages: " + (f"{len(errs)} fault(s)" if errs else "ok"))
    return int(bool(errs))


if __name__ == "__main__":
    sys.exit(main())
