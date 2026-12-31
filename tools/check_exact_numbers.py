# Rule: in the files of tools/exact_scope.txt an exact number is a fraction of two integers (1.0 / 3.0), never rounded
# decimal text. A decimal literal passes when its value is an integer or has a power of two as denominator, or when it
# has a mark: `// cited: <source>` (measured number), `// exact-ok: <reason>` (tolerance or limit), the blocks
# `// cited-begin: <source>` ... `// cited-end` and `// exact-ok-begin: <reason>` ... `// exact-ok-end`.
"""Gate check: new numbers in the library stay exact (no rounded decimal text)."""

import re
import sys
from fractions import Fraction
from pathlib import Path

SCOPE = "tools/exact_scope.txt"
NUMBER = re.compile(
    r"(?<![\w.])(?:0[xob][0-9a-fA-F_]+|(\d[\d_]*(?:\.\d[\d_]*)?(?:[eE][+-]?[\d_]+)?))([A-Za-z]\w*)?"
)
MARKS = ("cited:", "exact-ok:", "cited-begin:", "exact-ok-begin:")
ENDS = ("cited-end", "exact-ok-end")


def is_ident(ch: str) -> bool:
    """Tell whether a character can be part of an identifier."""
    return ch.isalnum() or ch == "_"


def skip_block_comment(src: str, i: int, out: list[str]) -> int:
    """Blank a nested block comment that starts at i; return the index after it."""
    depth = 0
    n = len(src)
    while i < n:
        if src.startswith("/*", i):
            depth += 1
            i += 2
        elif src.startswith("*/", i):
            depth -= 1
            i += 2
            if depth == 0:
                return i
        else:
            out.append("\n" if src[i] == "\n" else " ")
            i += 1
    return i


def skip_string(src: str, i: int, out: list[str]) -> int:
    """Blank a string literal whose opening quote is at i; return the index after it."""
    out.append(" ")
    i += 1
    while i < len(src) and src[i] != '"':
        step = 2 if src[i] == "\\" else 1
        out.append("\n" if src[i : i + step] == "\n" else " ")
        i += step
    out.append(" ")
    return i + 1


def raw_string_end(src: str, i: int) -> int:
    """Return the index after a raw string that starts at i, or -1 when none starts there."""
    if i > 0 and is_ident(src[i - 1]):
        return -1
    m = re.compile(r'b?r(#*)"').match(src, i)
    if not m:
        return -1
    end = src.find('"' + m.group(1), m.end())
    return len(src) if end < 0 else end + 1 + len(m.group(1))


def char_literal_end(src: str, i: int) -> int:
    """Return the index after a character literal at i, or -1 when it is a lifetime."""
    if src.startswith("'\\", i):
        end = src.find("'", i + 3)
        return len(src) if end < 0 else end + 1
    if src[i + 2 : i + 3] == "'":
        return i + 3
    return -1


def blank(text: str) -> str:
    """Replace a skipped text by spaces and keep its newlines."""
    return "".join("\n" if c == "\n" else " " for c in text)


def scan(src: str) -> tuple[str, dict[int, str]]:
    """Return the code with comments and literals blanked, and the `//` comments by line."""
    out: list[str] = []
    comments: dict[int, str] = {}
    i = 0
    n = len(src)
    while i < n:
        ch = src[i]
        end = -1
        if src.startswith("//", i):
            end = src.find("\n", i)
            end = n if end < 0 else end
            comments[src.count("\n", 0, i) + 1] = src[i + 2 : end]
            out.append(blank(src[i:end]))
            i = end
            continue
        if src.startswith("/*", i):
            i = skip_block_comment(src, i, out)
            continue
        if ch == '"':
            i = skip_string(src, i, out)
            continue
        if ch in "rb":
            end = raw_string_end(src, i)
        elif ch == "'":
            end = char_literal_end(src, i)
        if end >= 0:
            out.append(blank(src[i:end]))
            i = end
        else:
            out.append(ch)
            i += 1
    return "".join(out), comments


def cut_tests(src: str) -> str:
    """Drop the text from the first line that is `#[cfg(test)]`."""
    lines = src.split("\n")
    for k, line in enumerate(lines):
        if line.strip() == "#[cfg(test)]":
            return "\n".join(lines[:k])
    return src


def literals(code: str) -> list[tuple[int, str, Fraction]]:
    """List the decimal literals of the code as (line, text, value)."""
    found = []
    for m in NUMBER.finditer(code):
        body, suffix = m.group(1), m.group(2) or ""
        if body is None:
            continue
        if suffix and suffix.lstrip("_") not in ("f32", "f64"):
            if not re.fullmatch(r"[eE][+-]?\d+", suffix):
                continue
        if not ("." in body or "e" in body.lower() or suffix in ("f32", "f64")):
            continue
        line = code.count("\n", 0, m.start()) + 1
        found.append((line, m.group(0), Fraction(body.replace("_", ""))))
    return found


def is_exact(value: Fraction) -> bool:
    """Tell whether the denominator of the value is a power of two."""
    d = value.denominator
    return d & (d - 1) == 0


def mark_errors(comments: dict[int, str]) -> list[tuple[int, str]]:
    """Return the errors of marks that have no text."""
    errors = []
    for line, text in sorted(comments.items()):
        t = text.strip()
        for mark in MARKS:
            if t.startswith(mark) and not t[len(mark) :].strip():
                errors.append((line, f"mark {mark} has no text"))
    return errors


def covered_lines(comments: dict[int, str], last: int) -> set[int]:
    """Return the lines that a mark covers."""
    covered = set()
    active = False
    for line in range(1, last + 1):
        t = comments.get(line, "").strip()
        if t.startswith(("cited-begin:", "exact-ok-begin:")):
            active = True
        elif t in ENDS:
            active = False
        elif active or t.startswith(("cited:", "exact-ok:")):
            covered.add(line)
        if active:
            covered.add(line)
    return covered


def check_text(name: str, src: str) -> list[str]:
    """Return the error messages for one source text."""
    code, comments = scan(cut_tests(src))
    covered = covered_lines(comments, code.count("\n") + 1)
    errors = [(ln, msg) for ln, msg in mark_errors(comments)]
    for line, text, value in literals(code):
        if not is_exact(value) and line not in covered:
            errors.append((line, f"literal {text} is not exact; use a fraction or mark"))
    return [f"{name}:{ln}: {msg}" for ln, msg in sorted(errors)]


PASSES = [
    "let a = 1.0 / 3.0;",
    "0.5 + 1.5 + 0.125 + 1e3 + 1e0 + 2.0e1",
    "let a = 0.1; // cited: Smith 1990",
    "// cited-begin: Smith 1990\n0.1\n0.2\n// cited-end",
    "let a = 1e-18; // exact-ok: stop limit",
    "// exact-ok-begin: formula 4/405\n0.3\n// exact-ok-end",
    "7 + 0xFF + 0b1 + 0o7 + 1_000",
    "pair.0 + pair.1.0 + 1..2 + 1.max(2) + 3u8",
    'let s = "0.1"; // 0.1\n/* a /* 0.1 */ 0.2 */\nlet r = r#"0.3"#;',
    "3f64 + 2_f32 + 1_000.5",
    "fn f() {}\n#[cfg(test)]\nlet a = 0.3;",
    "fn f<'a>(x: &'a f64) {}",
]
FAILS = [
    "let a = 0.3333333333333333;",
    "0.1_f64",
    "0.1f32",
    "1e-7",
    "2.5e-3",
    "3.1_41",
    "1_000.1",
    "1.1e0",
    "0.1; // cited:",
    "0.1; // exact-ok:",
    "// cited-begin:\n1.0",
    "// cited-begin: x\n// cited-end\n0.1",
    "0.1; // note: cited: x",
]


def self_test() -> int:
    """Run the in-memory cases; return the exit code."""
    bad = [f"pass case fails: {c!r}" for c in PASSES if check_text("t.rs", c)]
    bad += [f"fail case passes: {c!r}" for c in FAILS if not check_text("t.rs", c)]
    msg = check_text("t.rs", "a\nlet a = 0.3333333333333333;")
    if msg != ["t.rs:2: literal 0.3333333333333333 is not exact; use a fraction or mark"]:
        bad.append(f"message form: {msg}")
    for b in bad:
        print(b)
    if not bad:
        print("check_exact_numbers self-test: ok")
    return 1 if bad else 0


def scope_files() -> list[str] | None:
    """Read the scope file; return None when a path is not a file."""
    paths = [p.strip() for p in Path(SCOPE).read_text().splitlines() if p.strip()]
    missing = [p for p in paths if not Path(p).is_file()]
    for p in missing:
        print(f"{SCOPE}: {p} is not a file")
    return None if missing else paths


def main(argv: list[str]) -> int:
    """Run the self-test or the check of the scope."""
    if argv[1:] == ["--self-test"]:
        return self_test()
    paths = scope_files()
    if paths is None:
        return 1
    errors = [e for p in paths for e in check_text(p, Path(p).read_text())]
    for e in errors:
        print(e)
    if not errors:
        print("check_exact_numbers: ok")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
