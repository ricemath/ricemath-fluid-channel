"""Check the documents that the PyPI sidebar links: files, links, metadata and examples."""

import os
import re
import subprocess
import sys
import tomllib
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]
BASE = "https://github.com/ricemath/ricemath-fluid-channel/blob/main/"
DOCS = ["docs/python-install.md", "docs/python-wheels.md", "docs/python-notes.md"]


def read(name: str) -> str:
    """Return the text of a repository file."""
    return (ROOT / name).read_text(encoding="utf-8")


def python_blocks(name: str) -> list[str]:
    """Return the python blocks of a document that the test must run."""
    blocks = re.findall(r"^```python\n(.*?)^```", read(name), re.MULTILINE | re.DOTALL)
    return [block for block in blocks if not block.startswith("# not run\n")]


@pytest.mark.parametrize("name", DOCS)
def test_document_has_a_title_and_existing_links(name: str) -> None:
    """Given a document, when read, then it has a title and each relative link has a file."""
    text = read(name)
    assert text.startswith("# ")
    for link in re.findall(r"\]\(([^)]*)\)", text):
        target = link.split("#")[0]
        if target and not target.startswith("https://"):
            assert ((ROOT / name).parent / target).is_file(), link


@pytest.mark.parametrize("name", DOCS)
def test_document_has_no_repository_work_text(name: str) -> None:
    """Given a document, when read, then it holds no text about the work on the repository."""
    for word in ("factory-progress", "dev-0", "owner", "path/to/"):
        assert word not in read(name)


def test_project_urls_and_readme_links() -> None:
    """Given the metadata and the readme, when read, then both link the documents."""
    urls = tomllib.loads(read("python/pyproject.toml"))["project"]["urls"]
    expected: dict[str, str] = dict(zip(("Install", "Wheels", "Python notes"), DOCS, strict=True))
    if (ROOT / "CHANGELOG.md").is_file():
        expected["Changelog"] = "CHANGELOG.md"
    for key, name in expected.items():
        assert urls[key] == BASE + name
    readme = read("python/README.md")
    for name in DOCS:
        assert f"]({BASE}{name})" in readme


@pytest.mark.parametrize("name", [DOCS[0], DOCS[2]])
def test_python_blocks_run(name: str) -> None:
    """Given each python block, when run in the test environment, then it has no error."""
    blocks = python_blocks(name)
    assert blocks
    for block in blocks:
        result = subprocess.run(
            [sys.executable, "-"],
            input=block,
            env=os.environ | {"PYTHONDONTWRITEBYTECODE": "1"},
            capture_output=True,
            text=True,
            check=False,
            timeout=10,
        )
        assert result.returncode == 0, f"{block}\n{result.stderr}"
