#!/usr/bin/env python3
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
    return list(enumerate(path.read_text(encoding="utf-8").splitlines(), 1))


def spec_lines(path: Path) -> list[tuple[int, str]]:
    return [(n, t) for n, t in plain_lines(path) if CITATION_FIELD.match(t)]


def doc_comment_lines(path: Path) -> list[tuple[int, str]]:
    return [(n, t) for n, t in plain_lines(path) if re.match(r"\s*(///|//!)", t)]


def targets(root: Path) -> list[tuple[Path, list[tuple[int, str]]]]:
    """Return (file, lines to check) for every scanned file under root."""
    out: list[tuple[Path, list[tuple[int, str]]]] = []

    def add_md(path: Path) -> None:
        if path.name not in WORK_NOTES:
            out.append((path, markdown_lines(path)))

    for name in ("README.md", "CHANGELOG.md"):
        if (root / name).is_file():
            add_md(root / name)
    for path in sorted(root.glob("*/README.md")):
        add_md(path)
    for path in sorted((root / "docs").glob("*.md")):
        add_md(path)
    for folder in ("docs/pages", "docs/guide", "docs/validation"):
        base = root / folder
        if base.is_dir():
            for path in sorted(p for p in base.rglob("*") if p.is_file()):
                if path.suffix == ".md":
                    add_md(path)
                else:
                    out.append((path, plain_lines(path)))
    for path in sorted((root / "spec").glob("*.yaml")):
        out.append((path, spec_lines(path)))
    for path in sorted((root / "src").rglob("*.rs")):
        out.append((path, doc_comment_lines(path)))
    return out


def scan(root: Path) -> list[str]:
    failures: list[str] = []
    for path, lines in targets(root):
        for number, text in lines:
            for label in check_line(text):
                rel = path.relative_to(root).as_posix()
                failures.append(f"{rel}:{number}: {label}: {text.strip()}")
    return failures


def self_test() -> int:
    bad = {
        "a plan row names it": ["plan row"],
        "see the plan rows": ["plan row"],
        "named FCHAN-ALPHA-BETA-GAMMA here": ["task name"],
        "Row FCHAN-ALPHA here": ["row or task before task name"],
        "task FCHAN-ALPHA-BETA here": ["row or task before task name"],
    }
    good = [
        "RM-SECTION-AREA-OK is a COBOL name",
        "- source: \"Chow, V. T., Open-Channel Hydraulics, McGraw-Hill, 1959 (not read)\"",
        "the row: key of a spec stays",
    ]
    errors = []
    for text, expected in bad.items():
        if check_line(text) != expected:
            errors.append(f"self-test: expected {expected} for {text!r}, got {check_line(text)}")
    for text in good:
        if check_line(text):
            errors.append(f"self-test: expected pass for {text!r}")
    for message in errors:
        print(message, file=sys.stderr)
    if errors:
        return 1
    print("check_user_text self-test: OK")
    return 0


def main(argv: list[str]) -> int:
    if "--self-test" in argv:
        return self_test()
    if self_test() != 0:
        return 1
    failures = scan(ROOT)
    for line in failures:
        print(line, file=sys.stderr)
    if failures:
        print(f"check_user_text: {len(failures)} user-visible line(s) name work words", file=sys.stderr)
        return 1
    print("check_user_text: OK")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
