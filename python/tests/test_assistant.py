"""The wheel carries assistant.json, and it equals docs/assistant/functions.json."""

import importlib.resources
import json
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]


def packaged() -> bytes:
    """Return the bytes of assistant.json in the package."""
    return importlib.resources.files("pyrmathfluidchannel").joinpath("assistant.json").read_bytes()


def test_package_has_assistant_json() -> None:
    """The package holds an entry for each function, in sorted order."""
    data = json.loads(packaged())
    names = [entry["function"] for entry in data["functions"]]
    assert data["library"] == "fluidchannel"
    assert names == sorted(set(names))
    assert len(names) >= 40


def test_package_copy_equals_docs() -> None:
    """In the repository, the copy is the file of docs/assistant/."""
    source = ROOT / "docs" / "assistant" / "functions.json"
    if not source.is_file():
        pytest.skip("not a repository checkout")
    assert packaged() == source.read_bytes()
