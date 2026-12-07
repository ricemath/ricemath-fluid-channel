"""Scenarios of features/pyo3_errors.feature: pyo3 classes against the ctypes classes.

pytest-bdd is not installed on the gate machine, so each scenario is one plain test function
with the scenario's name; the Given, When and Then steps are the comments in its body.
"""

import importlib.machinery
import importlib.util
import os
import sys
from pathlib import Path
from types import ModuleType

import pytest
from pyrmfluidchannel import _errors
from pyrmfluidchannel._native import Detail

MODULE = "pyrmfluidchannel._native_pyo3"
FIELDS = (
    "status",
    "kind",
    "kind_name",
    "name",
    "reason",
    "position",
    "expected",
    "found",
    "index",
    "expected_value",
    "found_value",
)
# Kind 1 to 7, a position-coded status, a low byte above 7 and a low byte of 0.
STATUSES = (1, 2, 3, 4, 5, 6, 7, 257, 513, 773, 1026, 8, 255, 256)
FEATURE = Path(__file__).parent / "features" / "pyo3_errors.feature"


def native() -> ModuleType:
    """Load the built module under its package name, from RICEMATH_FLUID_CHANNEL_PYO3."""
    if MODULE in sys.modules:
        return sys.modules[MODULE]
    path = os.environ.get("RICEMATH_FLUID_CHANNEL_PYO3")
    if not path:
        pytest.fail("RICEMATH_FLUID_CHANNEL_PYO3 must name the built pyo3 module (tools/gate.sh)")
    loader = importlib.machinery.ExtensionFileLoader(MODULE, path)
    spec = importlib.util.spec_from_file_location(MODULE, path, loader=loader)
    assert spec is not None
    module = importlib.util.module_from_spec(spec)
    sys.modules[MODULE] = module
    loader.exec_module(module)
    return importlib.import_module(MODULE)


def ctypes_error(status: int, name: str, reason: str) -> _errors.FluidChannelError:
    """Make the exception that the ctypes layer raises for this status and detail."""
    detail = Detail()
    detail.code, detail.field, detail.reason = status, name.encode(), reason.encode()
    return _errors.ERRORS[min(status & 255, 7)](status, detail)


def same(error: BaseException, expected: _errors.FluidChannelError) -> None:
    """Check class name, base names, message and every field."""
    assert type(error).__name__ == type(expected).__name__
    assert [base.__name__ for base in type(error).__bases__] == [
        base.__name__ for base in type(expected).__bases__
    ]
    assert str(error) == str(expected)
    for field in FIELDS:
        assert getattr(error, field) == getattr(expected, field), field


def test_feature_names_the_scenarios() -> None:
    """Given the feature file, when it is read, then each scenario has a test here."""
    scenarios = [
        line.strip().removeprefix("Scenario: ")
        for line in FEATURE.read_text(encoding="utf-8").splitlines()
        if line.strip().startswith("Scenario: ")
    ]
    assert scenarios == [
        "exception classes match the ctypes layer",
        "each status maps to the ctypes class",
    ]


def test_exception_classes_match_the_ctypes_layer() -> None:
    """Scenario: exception classes match the ctypes layer."""
    # Given the module built from python/pyo3; when import pyrmfluidchannel._native_pyo3 runs:
    module = native()
    # then each class of _errors.py exists in it with the same name, bases, fields and status.
    assert len(module.ERRORS) == len(_errors.ERRORS) == 8
    for kind, (ours, theirs) in enumerate(zip(module.ERRORS, _errors.ERRORS, strict=True)):
        assert ours.__name__ == theirs.__name__
        assert getattr(module, theirs.__name__) is ours
        assert [base.__name__ for base in ours.__bases__] == [
            base.__name__ for base in theirs.__bases__
        ]
        assert issubclass(ours, module.FluidChannelError)
        for builtin in (ValueError, ArithmeticError, Exception):
            assert issubclass(ours, builtin) == issubclass(theirs, builtin)
        assert ours.__annotations__ == theirs.__annotations__
        # The status number of a class is its index: the ctypes layer raises ERRORS[kind].
        assert module.ERRORS.index(ours) == _errors.ERRORS.index(theirs) == kind


@pytest.mark.parametrize("status", STATUSES)
def test_each_status_maps_to_the_ctypes_class(status: int) -> None:
    """Scenario: each status maps to the ctypes class (direct status path)."""
    # Given a C status that the ctypes layer maps to an exception;
    module = native()
    # when it goes through the pyo3 module,
    with pytest.raises(module.FluidChannelError) as caught:
        module._raise_status(status, "width", "must be greater than 0")
    # then the class, the status number and every field equal those of the ctypes layer.
    same(caught.value, ctypes_error(status, "width", "must be greater than 0"))


@pytest.mark.parametrize(
    ("index", "params", "status"),
    [
        (0, [], 1),
        (0, ["depth", "width"], 513),
        (1, ["depth"], 258),
        (1, ["width"], 2),
        (2, ["width"], 3),
        (3, [], 4),
    ],
)
def test_each_rust_error_maps_to_the_ctypes_class(
    index: int, params: list[str], status: int
) -> None:
    """Scenario: each status maps to the ctypes class (core error path)."""
    # Given each core error variant and the C parameter names of a call;
    module = native()
    # when the Rust error goes through the pyo3 module,
    with pytest.raises(module.FluidChannelError) as caught:
        module._raise_sample(index, params)
    error = caught.value
    # then it has the C status and the class the ctypes layer raises for that status.
    assert error.status == status
    same(error, ctypes_error(status, error.name, error.reason))


def test_unknown_sample_is_an_index_error() -> None:
    """Given a sample index out of range, when it is raised, then IndexError comes back."""
    with pytest.raises(IndexError):
        native()._raise_sample(4, [])
