"""Check the PyPI page: the example, the metadata and the text rules of python/README.md."""

import os
import re
import subprocess
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
README = (ROOT / "python/README.md").read_text(encoding="utf-8")
PROJECT = tomllib.loads((ROOT / "python/pyproject.toml").read_text(encoding="utf-8"))["project"]


def _examples() -> list[tuple[str, str]]:
    """Return each python block with the text block that follows it."""
    pattern = r"```python\n((?:(?!```).)+)```\n+(?:Output:\n+)?```text\n((?:(?!```).)+)```"
    return [(m[1], m[2]) for m in re.finditer(pattern, README, re.DOTALL)]


def test_readme_examples_print_the_documented_output() -> None:
    """Given each python block with an output block, when run, then stdout equals the output block."""
    examples = _examples()
    assert len(examples) >= 40
    for code, expected in examples:
        result = subprocess.run(
            [sys.executable, "-"],
            input=code,
            env=os.environ | {"PYTHONDONTWRITEBYTECODE": "1"},
            capture_output=True,
            text=True,
            check=True,
            timeout=10,
        )
        assert result.stdout == expected, code


def test_readme_sections_are_in_order() -> None:
    """Given the readme, when read, then the title, sections and pip command are present."""
    assert README.startswith("# pyrmathfluidchannel\n")
    assert re.findall(r"^## (.+)$", README, re.MULTILINE) == [
        "Install",
        "Quick start",
        "Functions",
        "Errors",
        "Number types",
        "Accuracy",
        "Release notes",
        "Help",
    ]
    assert "pip install pyrmathfluidchannel" in README
    assert README.rstrip().endswith("<!-- user-page -->")


def test_readme_functions_have_the_fixed_fields() -> None:
    """Given each function section, when read, then it holds the fixed fields."""
    body = README.split("\n## Functions\n", 1)[1].split("\n## Errors\n", 1)[0]
    sections = re.split(r"^### `", body, flags=re.MULTILINE)[1:]
    assert len(sections) >= 40
    for section in sections:
        for field in ("In plain words", "Call", "Inputs", "Result", "Errors", "Example", "Method"):
            assert f"**{field}:**" in section, section[:40]


def test_readme_links_are_absolute() -> None:
    """Given the readme, when read, then every link starts with https://."""
    links = re.findall(r"\]\(([^)]*)\)|^\[[^\]]+\]:\s*(\S+)", README, re.MULTILINE)
    assert links
    for inline, reference in links:
        assert (inline or reference).startswith(("https://", "#"))


def test_readme_has_no_repository_work_text() -> None:
    """Given the readme, when read, then it holds no text about the work on the repository."""
    for word in ("factory-progress", "dev-0", "owner", "path/to/"):
        assert word not in README


def test_pyproject_metadata() -> None:
    """Given pyproject.toml, when read, then PyPI gets the readme file and the four links."""
    assert PROJECT["readme"] == "README.md"
    assert len(PROJECT["description"]) <= 120
    assert {"Homepage", "Documentation", "Repository", "Issues"} <= set(PROJECT["urls"])
