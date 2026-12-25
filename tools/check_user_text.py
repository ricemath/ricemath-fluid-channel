"""Check the text that a user reads for words of the library's work.

Fails, with file and line, on:
  - `plan row` and `plan rows`;
  - a task name: `FCHAN-` and at least three more words in capitals, joined by `-`;
  - `Row ` or `task ` before a word in capitals that starts with `FCHAN-`.

Scanned: README.md, CHANGELOG.md, */README.md, docs/*.md, docs/pages/, docs/guide/,
docs/validation/, the citation fields of spec/ (source, via, read, locator, note) and the
doc comments (/// and //!) of src/. Fenced code blocks of Markdown are skipped.

Not scanned (names there are real COBOL or planning names): cobol/, PROVENANCE.md, PLAN.md,
docs/planning/, docs/expansion/, docs/sources/. The key `row:` of a spec file is not checked.

Usage: check_user_text.py [--self-test]
Standard library only.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

# Work notes in docs/ that no page links to. Each entry: file name and the reason it is not a page.
# Such a file is not scanned. The list is empty: every docs/*.md is scanned.
WORK_NOTES: dict[str, str] = {}

PLAN_ROW = re.compile(r"\bplan rows?\b", re.IGNORECASE)
TASK_NAME = re.compile(r"\bFCHAN-[A-Z0-9]+(?:-[A-Z0-9]+){2}\b")
ROW_BEFORE_TASK = re.compile(r"\b(?:Row|task) FCHAN-[A-Z0-9-]+")
CITATION_FIELD = re.compile(r"^\s*(?:-\s*)?(source|via|read|locator|note):")

RULES = (
    ("plan row", PLAN_ROW),
    ("task name", TASK_NAME),
    ("row or task before task name", ROW_BEFORE_TASK),
)


def check_line(text: str) -> list[str]:
    """Return the names of the rules that the line breaks."""
    return [label for label, pattern in RULES if pattern.search(text)]


def markdown_lines(path: Path) -> list[tuple[int, str]]:
    """Return (line number, text) of a Markdown file, without fenced code blocks."""
    out: list[tuple[int, str]] = []
    fenced = False
    for number, text in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        if text.lstrip().startswith("```"):
            fenced = not fenced
            continue
        if not fenced:
            out.append((number, text))
    return out


def plain_lines(path: Path) -> list[tuple[int, str]]:
    """Return (line number, text) of every line of a file."""
    return list(enumerate(path.read_text(encoding="utf-8").splitlines(), 1))


def spec_lines(path: Path) -> list[tuple[int, str]]:
    """Return the citation-field lines of a spec file."""
    return [(n, t) for n, t in plain_lines(path) if CITATION_FIELD.match(t)]


def doc_comment_lines(path: Path) -> list[tuple[int, str]]:
    """Return the doc-comment lines of a Rust file."""
    return [(n, t) for n, t in plain_lines(path) if re.match(r"\s*(///|//!)", t)]


def markdown_targets(root: Path) -> list[tuple[Path, list[tuple[int, str]]]]:
    """Return the Markdown files that a user reads, with their lines."""
    paths = [root / name for name in ("README.md", "CHANGELOG.md") if (root / name).is_file()]
    paths += sorted(root.glob("*/README.md"))
    paths += sorted((root / "docs").glob("*.md"))
    paths += sorted(p for p in (root / "docs" / "pages").rglob("*.md") if p.is_file())
    return [(p, markdown_lines(p)) for p in paths if p.name not in WORK_NOTES]


def page_folder_targets(root: Path) -> list[tuple[Path, list[tuple[int, str]]]]:
    """Return the non-Markdown files of the user page folders, with their lines."""
    paths: list[Path] = []
    for folder in ("docs/pages", "docs/guide", "docs/validation"):
        base = root / folder
        if base.is_dir():
            paths += sorted(p for p in base.rglob("*") if p.is_file() and p.suffix != ".md")
    return [(p, plain_lines(p)) for p in paths]


def targets(root: Path) -> list[tuple[Path, list[tuple[int, str]]]]:
    """Return (file, lines to check) for every scanned file under root."""
    out = markdown_targets(root) + page_folder_targets(root)
    out += [(p, spec_lines(p)) for p in sorted((root / "spec").glob("*.yaml"))]
    out += [(p, doc_comment_lines(p)) for p in sorted((root / "src").rglob("*.rs"))]
    return out


def scan(root: Path) -> list[str]:
    """Return one failure line per user-visible line that breaks a rule."""
    failures: list[str] = []
    for path, lines in targets(root):
        for number, text in lines:
            for label in check_line(text):
                rel = path.relative_to(root).as_posix()
                failures.append(f"{rel}:{number}: {label}: {text.strip()}")
    return failures


def self_test() -> int:
    """Check that the rules fail on bad text and pass on good text."""
    bad = {
        "a plan row names it": ["plan row"],
        "see the plan rows": ["plan row"],
        "named FCHAN-ALPHA-BETA-GAMMA here": ["task name"],
        "Row FCHAN-ALPHA here": ["row or task before task name"],
        "task FCHAN-ALPHA-BETA here": ["row or task before task name"],
    }
    good = [
        "RM-SECTION-AREA-OK is a COBOL name",
        '- source: "Chow, V. T., Open-Channel Hydraulics, McGraw-Hill, 1959 (not read)"',
        "the row: key of a spec stays",
    ]
    errors = [
        f"self-test: expected {expected} for {text!r}, got {check_line(text)}"
        for text, expected in bad.items()
        if check_line(text) != expected
    ]
    errors += [f"self-test: expected pass for {text!r}" for text in good if check_line(text)]
    for message in errors:
        print(message, file=sys.stderr)
    if errors:
        return 1
    print("check_user_text self-test: OK")
    return 0


def main(argv: list[str]) -> int:
    """Run the self-test, then the scan of the repository."""
    if "--self-test" in argv:
        return self_test()
    if self_test() != 0:
        return 1
    failures = scan(ROOT)
    for line in failures:
        print(line, file=sys.stderr)
    if failures:
        print(
            f"check_user_text: {len(failures)} user-visible line(s) name work words",
            file=sys.stderr,
        )
        return 1
    print("check_user_text: OK")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
