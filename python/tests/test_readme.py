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


def test_readme_example_prints_the_documented_output() -> None:
    """Given the first python block, when run, then stdout equals the next block."""
    match = re.search(r"```python\n(.+?)```.*?```text\n(.+?)```", README, re.DOTALL)
    assert match is not None
    result = subprocess.run(
        [sys.executable, "-"],
        input=match[1],
        env=os.environ | {"PYTHONDONTWRITEBYTECODE": "1"},
        capture_output=True,
        text=True,
        check=True,
        timeout=10,
    )
    assert result.stdout == match[2]


def test_readme_sections_are_in_order() -> None:
    """Given the readme, when read, then the title, sections and pip command are present."""
    assert README.startswith("# pyrmathfluidchannel\n")
    assert re.findall(r"^## (.+)$", README, re.MULTILINE) == [
        "Install",
        "Example",
        "What you can calculate",
        "Errors and number types",
        "Accuracy",
        "Rust core",
        "Licence",
    ]
    assert "pip install pyrmathfluidchannel" in README


def test_readme_links_are_absolute() -> None:
    """Given the readme, when read, then every link starts with https://."""
    links = re.findall(r"\]\(([^)]*)\)|^\[[^\]]+\]:\s*(\S+)", README, re.MULTILINE)
    assert links
    for inline, reference in links:
        assert (inline or reference).startswith("https://")


def test_readme_has_no_repository_work_text() -> None:
    """Given the readme, when read, then it holds no text about the work on the repository."""
    for word in ("factory-progress", "dev-0", "owner", "path/to/"):
        assert word not in README


def test_pyproject_metadata() -> None:
    """Given pyproject.toml, when read, then PyPI gets the readme file and the four links."""
    assert PROJECT["readme"] == "README.md"
    assert len(PROJECT["description"]) <= 120
    assert {"Homepage", "Documentation", "Repository", "Issues"} <= set(PROJECT["urls"])
