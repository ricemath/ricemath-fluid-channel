"""Scenarios of features/pyo3_wheel.feature: the wheel, its two layers, the workflow and the docs.

pytest-bdd is not installed on the gate machine, so each scenario is one plain test function
with the scenario's name; the Given, When and Then steps are the comments in its body.
The installed-wheel scenarios run in the gate wheel step, where pyrmfluidchannel comes from the
wheel and RICEMATH_FLUID_CHANNEL_WHEEL names the wheel file.
"""

import ast
import importlib
import importlib.machinery
import inspect
import os
import sys
import zipfile
from pathlib import Path
from types import SimpleNamespace

import pyrmfluidchannel
import pytest
import yaml
from pyrmfluidchannel import _errors, _functions
from test_replay import compare_call, compiled, read_replay

REPO = Path(__file__).resolve().parents[2]
FEATURE = Path(__file__).parent / "features" / "pyo3_wheel.feature"
STUBS = REPO / "python" / "pyrmfluidchannel" / "__init__.pyi"
WORKFLOW = REPO / ".github" / "workflows" / "wheels.yml"
DOCS = REPO / "docs" / "python.md"
# The platforms of the cibuildwheel workflow that maturin-action replaces.
PLATFORMS = {
    ("ubuntu-24.04", "x86_64"),
    ("ubuntu-24.04-arm", "aarch64"),
    ("macos-13", "x86_64"),
    ("macos-14", "aarch64"),
    ("windows-2022", "x64"),
}
FUNCTIONS = [
    name + suffix
    for name in (_functions.FUNCTIONS | _functions.PART2_FUNCTIONS)
    for suffix in ("", "_f32")
]
ERRORS = [name for name in vars(_errors) if name.endswith("Error")]


def installed() -> Path:
    """Return the folder of the imported package; skip when it is the repository copy."""
    folder = Path(pyrmfluidchannel.__file__).resolve().parent
    if folder == REPO / "python" / "pyrmfluidchannel":
        pytest.skip("pyrmfluidchannel is the repository copy, not an installed wheel")
    return folder


def test_scenarios_are_in_the_feature() -> None:
    """Each scenario of the feature file has a test function in this module."""
    text = FEATURE.read_text(encoding="utf-8")
    for name in (
        "installed wheel uses the pyo3 module",
        "fallback to the ctypes layer",
        "stubs match both layers",
        "wheel holds both layers",
        "workflow builds without publish",
        "docs name the compiled module",
    ):
        assert f"Scenario: {name}\n" in text
        assert callable(globals()["test_" + name.replace(" ", "_")])


def test_installed_wheel_uses_the_pyo3_module() -> None:
    """Scenario: installed wheel uses the pyo3 module."""
    # Given the wheel built from the head and installed in a fresh virtual environment
    folder = installed()
    # When import pyrmfluidchannel runs
    native = sys.modules["pyrmfluidchannel._native_pyo3"]
    # Then pyrmfluidchannel._native_pyo3 is the compiled module in use
    assert pyrmfluidchannel.BACKEND == "pyo3"
    assert isinstance(native.__loader__, importlib.machinery.ExtensionFileLoader)
    assert native.__file__ is not None
    assert Path(native.__file__).resolve().parent == folder
    for name in FUNCTIONS + ERRORS:
        assert getattr(pyrmfluidchannel, name) is getattr(native, name), name


def test_fallback_to_the_ctypes_layer(monkeypatch: pytest.MonkeyPatch) -> None:
    """Scenario: fallback to the ctypes layer."""
    # Given the import of _native_pyo3 is blocked
    for name in [name for name in sys.modules if name.startswith("pyrmfluidchannel")]:
        monkeypatch.delitem(sys.modules, name)
    monkeypatch.setitem(sys.modules, "pyrmfluidchannel._native_pyo3", None)
    # When import pyrmfluidchannel runs
    package = importlib.import_module("pyrmfluidchannel")
    functions = importlib.import_module("pyrmfluidchannel._functions")
    errors = importlib.import_module("pyrmfluidchannel._errors")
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


def test_stubs_match_both_layers() -> None:
    """Scenario: stubs match both layers."""
    # Given the ctypes layer, the pyo3 module and the .pyi stubs
    native = compiled()
    if native is None:
        pytest.skip("the pyo3 module is not installed and RICEMATH_FLUID_CHANNEL_PYO3 is unset")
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
    extensions = [name for name in names if name.startswith("pyrmfluidchannel/_native_pyo3.")]
    assert len(extensions) == 1, extensions
    assert ".abi3." in extensions[0] or extensions[0].endswith(".pyd")
    assert "-abi3-" in Path(wheel).name
    for name in ("__init__.py", "__init__.pyi", "_errors.py", "_functions.py", "_native.py"):
        assert f"pyrmfluidchannel/{name}" in names, name
    assert any("pyrmfluidchannel/_lib/" in name and "fluid_channel_capi" in name for name in names)


def test_workflow_builds_without_publish() -> None:
    """Scenario: workflow builds without publish."""
    # Given .github/workflows/wheels.yml
    text = WORKFLOW.read_text(encoding="utf-8")
    # When it is parsed
    workflow = yaml.safe_load(text)
    jobs = workflow["jobs"]
    steps = [step for job in jobs.values() for step in job["steps"]]
    uses = [step.get("uses", "") for step in steps]
    matrix = jobs["wheels"]["strategy"]["matrix"]["include"]
    # Then it builds with maturin-action for the same platforms as before
    assert any(use.startswith("PyO3/maturin-action@") for use in uses)
    assert {(row["os"], row["target"]) for row in matrix} >= PLATFORMS
    # with no publish step and no reference to secrets
    assert "secrets" not in text
    for step in steps:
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
    assert "The wheel uses the compiled pyo3 module `pyrmfluidchannel._native_pyo3`" in text
    assert "The ctypes layer is the fallback" in text
