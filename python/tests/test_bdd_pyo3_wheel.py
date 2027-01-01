"""Scenarios of features/pyo3_wheel.feature: the wheel, its two layers, the workflow and the docs.

pytest-bdd is not installed on the gate machine, so each scenario is one plain test function
with the scenario's name; the Given, When and Then steps are the comments in its body.
The installed-wheel scenarios run in the gate wheel step, where pyrmathfluidchannel comes from the
wheel and RICEMATH_FLUID_CHANNEL_WHEEL names the wheel file.
"""

import ast
import importlib
import importlib.machinery
import inspect
import os
import struct
import sys
import zipfile
from pathlib import Path
from types import SimpleNamespace

import pyrmathfluidchannel
import pytest
import yaml
from pyrmathfluidchannel import _errors, _functions
from test_replay import compare_call, read_replay

REPO = Path(__file__).resolve().parents[2]
FEATURE = Path(__file__).parent / "features" / "pyo3_wheel.feature"
STUBS = REPO / "python" / "pyrmathfluidchannel" / "__init__.pyi"
WORKFLOW = REPO / ".github" / "workflows" / "wheels.yml"
DOCS = REPO / "docs" / "python.md"
# The required native platforms of the template workflow.
PLATFORMS = {
    ("ubuntu-24.04", "linux-x86_64"),
    ("ubuntu-24.04-arm", "linux-aarch64"),
    ("macos-15-intel", "macos-x86_64"),
    ("macos-15", "macos-arm64"),
    ("windows-2025", "windows-x64"),
}
FUNCTIONS = [
    name + suffix
    for name in (_functions.FUNCTIONS | _functions.PART2_FUNCTIONS)
    for suffix in ("", "_f32")
]
ERRORS = [name for name in vars(_errors) if name.endswith("Error")]


def test_installed_wheel_uses_the_pyo3_module() -> None:
    """Scenario: installed wheel uses the pyo3 module."""
    # Given the wheel built from the head and installed in a fresh virtual environment
    folder = Path(pyrmathfluidchannel.__file__).resolve().parent
    if folder == REPO / "python" / "pyrmathfluidchannel":
        pytest.skip("pyrmathfluidchannel is the repository copy, not an installed wheel")
    # When import pyrmathfluidchannel runs
    native = sys.modules["pyrmathfluidchannel._native_pyo3"]
    # Then pyrmathfluidchannel._native_pyo3 is the compiled module in use
    assert pyrmathfluidchannel.BACKEND == "pyo3"
    assert isinstance(native.__loader__, importlib.machinery.ExtensionFileLoader)
    assert native.__file__ is not None
    assert Path(native.__file__).resolve().parent == folder
    for name in FUNCTIONS:
        assert inspect.unwrap(getattr(pyrmathfluidchannel, name)) is getattr(native, name), name
    section = pyrmathfluidchannel.Section(width=3.0)
    assert struct.pack("d", pyrmathfluidchannel.flow_area(section, 0.5)) == struct.pack(
        "d", native.flow_area(section, 0.5)
    )
    # the error classes are the compiled classes themselves, not wrapped
    for name in ERRORS:
        assert getattr(pyrmathfluidchannel, name) is getattr(native, name), name


def test_fallback_to_the_ctypes_layer(monkeypatch: pytest.MonkeyPatch) -> None:
    """Scenario: fallback to the ctypes layer."""
    # Given the import of _native_pyo3 is blocked
    for name in [name for name in sys.modules if name.startswith("pyrmathfluidchannel")]:
        monkeypatch.delitem(sys.modules, name)
    monkeypatch.setitem(sys.modules, "pyrmathfluidchannel._native_pyo3", None)
    # When import pyrmathfluidchannel runs
    package = importlib.import_module("pyrmathfluidchannel")
    functions = importlib.import_module("pyrmathfluidchannel._functions")
    errors = importlib.import_module("pyrmathfluidchannel._errors")
    # Then the ctypes layer is in use
    assert package.BACKEND == "ctypes"
    assert package.manning_discharge is functions.manning_discharge
    assert package.FluidChannelError is errors.FluidChannelError
    # and the fixture replay still passes
    rows, end = read_replay()
    assert len(rows) == end
    calls = SimpleNamespace(
        error=package.FluidChannelError,
        **{name: getattr(package, name) for name in FUNCTIONS},
    )
    differences = [d for row in rows if (d := compare_call(row, calls)) is not None]
    assert not differences, differences[:5]


@pytest.mark.parametrize("backend", ["pyo3"], indirect=True)
def test_stubs_match_both_layers(backend: SimpleNamespace) -> None:
    """Scenario: stubs match both layers."""
    # Given the ctypes layer, the pyo3 module and the .pyi stubs
    native = backend.module
    tree = ast.parse(STUBS.read_text(encoding="utf-8"))
    stubs = {node.name: node for node in tree.body if isinstance(node, ast.FunctionDef)}
    # An alias such as `flow_area_f32 = flow_area` has the signature of its target.
    for node in tree.body:
        if isinstance(node, ast.Assign) and isinstance(node.value, ast.Name):
            for target in node.targets:
                if isinstance(target, ast.Name) and node.value.id in stubs:
                    stubs[target.id] = stubs[node.value.id]
    classes = {node.name: node for node in tree.body if isinstance(node, ast.ClassDef)}
    # When their public names are compared
    assert sorted(stubs) == sorted(FUNCTIONS)
    for name in FUNCTIONS:
        arguments = stubs[name].args
        expected = [argument.arg for argument in arguments.args]
        # Then each name exists in all three with the same signature
        for layer in (_functions, native):
            assert list(inspect.signature(getattr(layer, name)).parameters) == expected, name
    # and the same error classes, with the base classes of the stubs
    for name in ERRORS:
        stub_bases = [ast.unparse(base) for base in classes[name].bases]
        for layer in (_errors, native):
            # A stub may leave out a base that another base implies (Exception).
            bases = [base.__name__ for base in getattr(layer, name).__mro__]
            assert set(stub_bases) <= set(bases), (layer, name)


def test_wheel_holds_both_layers() -> None:
    """Scenario: wheel holds both layers."""
    # Given the wheel built by maturin from python/pyproject.toml
    wheel = os.environ.get("RICEMATH_FLUID_CHANNEL_WHEEL")
    if not wheel:
        pytest.skip("RICEMATH_FLUID_CHANNEL_WHEEL does not name a built wheel")
    # When its file list is read
    with zipfile.ZipFile(wheel) as archive:
        names = archive.namelist()
    # Then it holds one abi3 _native_pyo3 extension and the ctypes layer files
    extensions = [name for name in names if name.startswith("pyrmathfluidchannel/_native_pyo3.")]
    assert len(extensions) == 1, extensions
    assert ".abi3." in extensions[0] or extensions[0].endswith(".pyd")
    assert "-abi3-" in Path(wheel).name
    for name in ("__init__.py", "__init__.pyi", "_errors.py", "_functions.py", "_native.py"):
        assert f"pyrmathfluidchannel/{name}" in names, name
    assert any(
        "pyrmathfluidchannel/_lib/" in name and "fluid_channel_capi" in name for name in names
    )


def test_workflow_builds_without_publish() -> None:
    """Scenario: workflow builds without publish."""
    # Given .github/workflows/wheels.yml
    text = WORKFLOW.read_text(encoding="utf-8")
    # When it is parsed
    workflow = yaml.safe_load(text)
    jobs = workflow["jobs"]
    steps = [step for job in jobs.values() for step in job["steps"]]
    matrix = jobs["wheels"]["strategy"]["matrix"]["include"]
    # Then the template builds with the maturin module for the required platforms
    # Two steps of the job wheels (image and runner) and one of the job freethreaded.
    assert sum("-m maturin build --release --locked" in step.get("run", "") for step in steps) == 3
    assert {(row["os"], row["name"]) for row in matrix} >= PLATFORMS
    # with no secrets, and the only publish step is the trusted-publishing step of the publish job
    assert "secrets" not in text
    assert "publish" not in " ".join(
        f"{step.get('uses', '')} {step.get('run', '')} {step.get('with', '')}".lower()
        for name, job in jobs.items()
        if name != "publish"
        for step in job["steps"]
    )
    for step in steps:
        if str(step.get("uses", "")).startswith("pypa/gh-action-pypi-publish@"):
            continue
        words = f"{step.get('uses', '')} {step.get('run', '')} {step.get('with', '')}".lower()
        assert "publish" not in words, step
        assert "twine" not in words, step
        assert "upload " not in (step.get("with") or {}).get("command", ""), step


def test_docs_name_the_compiled_module() -> None:
    """Scenario: docs name the compiled module."""
    # Given docs/python.md
    # When it is read
    text = " ".join(DOCS.read_text(encoding="utf-8").split())
    # Then it says that the wheel uses the compiled pyo3 module and the ctypes layer is the fallback
    assert "The wheel uses the compiled pyo3 module `pyrmathfluidchannel._native_pyo3`" in text
    assert "The ctypes layer is the fallback" in text
    # and the feature file names each scenario of this module
    feature = FEATURE.read_text(encoding="utf-8")
    for name in [name for name in globals() if name.startswith("test_")]:
        assert f"Scenario: {name[5:].replace('_', ' ')}\n" in feature, name
