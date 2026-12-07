"""Scenarios of features/pyo3_wheel.feature: the wheel, its two layers, the workflow and the docs.

pytest-bdd is not installed on the gate machine, so each scenario is one plain test function
with the scenario's name; the Given, When and Then steps are the comments in its body.
The installed-wheel scenarios run in the gate wheel step, where pyrmfluidchannel comes from the
wheel and RICEMATH_FLUID_CHANNEL_WHEEL names the wheel file.
"""

import ast
import importlib.machinery
import inspect
import os
import subprocess
import sys
import zipfile
from pathlib import Path

import pyrmfluidchannel
import pytest
import yaml
from pyrmfluidchannel import _errors, _functions
from test_replay import compiled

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
    """The package folder of the imported pyrmfluidchannel; skip when it is the repository copy."""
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


def test_fallback_to_the_ctypes_layer() -> None:
    """Scenario: fallback to the ctypes layer."""
    # Given the import of _native_pyo3 is blocked
    code = (
        "import sys\n"
        "sys.modules['pyrmfluidchannel._native_pyo3'] = None\n"
        # When import pyrmfluidchannel runs
        "import pyrmfluidchannel as p\n"
        "from pyrmfluidchannel import _errors, _functions\n"
        "assert p.BACKEND == 'ctypes', p.BACKEND\n"
        "assert p.manning_discharge is _functions.manning_discharge\n"
        "assert p.FluidChannelError is _errors.FluidChannelError\n"
        "sys.path.insert(0, sys.argv[1])\n"
        "import test_replay as t\n"
        "rows, end = t.read_replay()\n"
        "assert len(rows) == end\n"
        "bad = [d for row in rows if (d := t.compare_call(row)) is not None]\n"
        "assert not bad, bad[:5]\n"
        "print('ctypes', len(rows))\n"
    )
    environment = dict(os.environ, PYTHONPATH=os.pathsep.join(sys.path))
    result = subprocess.run(
        [sys.executable, "-c", code, str(Path(__file__).parent)],
        capture_output=True,
        text=True,
        timeout=50,
        check=False,
        env=environment,
    )
    # Then the ctypes layer is in use and the fixture replay still passes
    assert result.returncode == 0, result.stderr
    assert result.stdout.startswith("ctypes ")


def test_stubs_match_both_layers() -> None:
    """Scenario: stubs match both layers."""
    # Given the ctypes layer, the pyo3 module and the .pyi stubs
    native = compiled()
    if native is None:
        pytest.skip("the pyo3 module is not installed and RICEMATH_FLUID_CHANNEL_PYO3 is unset")
    tree = ast.parse(STUBS.read_text(encoding="utf-8"))
    stubs = {node.name: node for node in tree.body if isinstance(node, ast.FunctionDef)}
    classes = {node.name: node for node in tree.body if isinstance(node, ast.ClassDef)}
    # When their public names are compared
    assert sorted(stubs) == sorted(FUNCTIONS)
    for name in FUNCTIONS:
        arguments = stubs[name].args
        expected = [argument.arg for argument in arguments.args]
        # Then each name exists in all three with the same signature
        for layer in (_functions, native):
            assert list(inspect.signature(getattr(layer, name)).parameters) == expected, name
    # and the same error classes, with the same base class names
    for name in ERRORS:
        stub_bases = [ast.unparse(base) for base in classes[name].bases]
        for layer in (_errors, native):
            bases = [base.__name__ for base in getattr(layer, name).__bases__]
            assert bases == stub_bases, (layer, name)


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
