"""Keep the executable Python example and its API documentation checked."""

import os
import re
import subprocess
import sys
from pathlib import Path

import ricemath_fluid_channel as channel

ROOT = Path(__file__).resolve().parents[2]


def output_block(document: str, example: str) -> str:
    """Extract the nonempty expected-output block attached to an example marker."""
    pattern = rf"<!-- expected output of {re.escape(example)} -->\s*```text\n(.+?)```"
    match = re.search(pattern, document, re.DOTALL)
    assert match is not None, f"missing or empty output for {example}"
    assert match[1].strip(), "expected output must not be empty"
    return match[1]


def test_example_matches_python_and_c_docs() -> None:
    """Given the example, when run, then stdout equals both documented blocks."""
    document = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    expected = output_block(document, "python/examples/example.py")
    c_document = (ROOT / "docs/c-api.md").read_text(encoding="utf-8")
    assert expected == output_block(c_document, "capi/examples/example.c")
    environment = os.environ | {
        "PYTHONPATH": str(ROOT / "python"),
        "PYTHONDONTWRITEBYTECODE": "1",
    }
    result = subprocess.run(
        [sys.executable, "python/examples/example.py"],
        cwd=ROOT,
        env=environment,
        capture_output=True,
        text=True,
        check=True,
        timeout=10,
    )
    assert result.stdout == expected
    assert result.stderr == ""


def test_document_sections_and_api_exports() -> None:
    """Given Python docs, when inspected, then required sections and all exports exist."""
    document = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    for section in ("Status", "Why ctypes", "Setup", "API", "Threads", "Equal bits", "Example"):
        assert f"## {section}\n" in document
    table = document.split("## API\n", 1)[1].split("## Threads\n", 1)[0]
    names = set(
        re.findall(
            r"`([A-Za-z_][A-Za-z_0-9]*)`",
            "\n".join(line for line in table.splitlines() if line.startswith("|")),
        )
    )
    assert set(channel.__all__) <= names
