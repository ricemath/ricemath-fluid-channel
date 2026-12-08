"""Scenarios of features/pyo3_api_parity.feature: pyo3 functions against the ctypes functions.

pytest-bdd is not installed on the gate machine, so each scenario is one plain test function
with the scenario's name; the Given, When and Then steps are the comments in its body.
The inputs are plain test arguments; every expected result comes from the ctypes layer.
"""

import array
import inspect
import math
import struct
import threading
import time
from collections.abc import Callable
from pathlib import Path

import pyrmathfluidchannel as ctypes_layer
import pytest
from pyrmathfluidchannel import _functions
from test_bdd_pyo3_errors import FIELDS, native

FEATURE = Path(__file__).parent / "features" / "pyo3_api_parity.feature"
NAMES = list(_functions.FUNCTIONS | _functions.PART2_FUNCTIONS)
PUBLIC = [name + suffix for name in NAMES for suffix in ("", "_f32")]
SCALARS = {
    "depth": 1.0,
    "discharge": 3.0,
    "n": 0.013,
    "slope": 0.001,
    "k": 1.0,
    "g": 9.81,
    "c": 50.0,
    "dx": -10.0,
    "energy": 2.0,
    "loss": 0.5,
    "headwater": 3.0,
    "outlet_depth": 0.5,
    "width": 2.0,
    "head": 0.5,
    "cd": 0.6,
    "angle": 1.0,
    "side_slope": 1.5,
    "density": 1000.0,
}


def section(kind: int = 1) -> object:
    """Make a section of each kind with all its dimensions set."""
    return ctypes_layer.Section(
        width=2.0, bottom_width=2.0, side_slope=1.5, diameter=3.0, kind=kind
    )


def culvert(barrel: int = 0) -> object:
    """Make a culvert of each barrel with all its dimensions set."""
    return ctypes_layer.Culvert(
        diameter=1.0, span=1.2, rise=1.0, length=20.0, n=0.013, entrance_loss=0.5, barrel=barrel
    )


def reach() -> object:
    """Make a reach with every field set."""
    return ctypes_layer.Reach(discharge=3.0, n=0.013, slope=0.001, k=1.0, g=9.81)


def arguments(name: str) -> dict[str, object]:
    """Return valid arguments of a public function by parameter name."""
    values: dict[str, object] = {}
    for parameter in inspect.signature(getattr(ctypes_layer, name)).parameters:
        values[parameter] = {
            "section": section(),
            "culvert": culvert(),
            "reach": reach(),
            "steps": 50,
            "depths": [0.0, 0.0, 0.0] if "profile" in name else (1.5, 1.2),
            "stations": [-10.0, -20.0, -30.0],
        }.get(parameter, SCALARS.get(parameter))
    return values


def outcome(function: Callable[..., object], values: dict[str, object]) -> tuple:
    """Return the bits of the result, or the class name, fields and message of the error."""
    values = {key: list(v) if isinstance(v, list) else v for key, v in values.items()}
    try:
        result = function(**values)
    except (ctypes_layer.FluidChannelError, native().FluidChannelError) as error:
        fields = tuple(getattr(error, field, None) for field in FIELDS)
        return ("error", type(error).__name__, fields, str(error))
    if result is None:
        result = values["depths"]
    packed = [struct.pack("<d", x) for x in (result if isinstance(result, list) else [result])]
    return ("ok", packed)


def bad_inputs(name: str) -> list[dict[str, object]]:
    """Return inputs that make the C library return error statuses.

    The inputs are each scalar negative, zero or NaN, each section kind and an unknown kind,
    each barrel and an unknown barrel, and short slices.
    """
    base = arguments(name)
    cases = [base]
    for key, value in base.items():
        if isinstance(value, float):
            cases += [base | {key: bad} for bad in (-1.0, 0.0, math.nan, math.inf)]
        if key == "section":
            cases += [base | {key: section(kind)} for kind in (0, 2, 3, 9)]
        if key == "culvert":
            cases += [base | {key: culvert(barrel)} for barrel in (1, 7)]
        if key == "stations":
            cases += [base | {key: [0.0]}, base | {key: [0.0, 5.0, -1.0]}]
    return cases


def test_every_ctypes_public_name_exists_in_the_pyo3_module_with_the_same_signature() -> None:
    """Scenario: every ctypes public name exists in the pyo3 module with the same signature."""
    # Given the public function names of the ctypes layer and the pyo3 module;
    module = native()
    assert FEATURE.is_file()
    # when they are compared with inspect.signature,
    for name in PUBLIC:
        expected = inspect.signature(getattr(ctypes_layer, name)).parameters.values()
        actual = inspect.signature(getattr(module, name)).parameters.values()
        # then each name exists in both with the same parameter names, kinds and defaults.
        assert [(p.name, p.kind, p.default) for p in actual] == [
            (p.name, p.kind, p.default) for p in expected
        ], name


def test_f64_and_f32_forms_match() -> None:
    """Scenario: f64 and f32 forms match."""
    # Given each function that the ctypes layer has in f64 and f32 forms;
    module = native()
    pairs = [name for name in NAMES if hasattr(ctypes_layer, name + "_f32")]
    assert len(pairs) == len(NAMES)
    # when the pyo3 module is checked,
    for name in pairs:
        # then it has both forms with the same names.
        assert getattr(module, name).__name__ == name
        assert getattr(module, name + "_f32").__name__ == name + "_f32"


@pytest.mark.parametrize("name", PUBLIC)
def test_same_error_class_for_the_same_bad_input(name: str) -> None:
    """Scenario: same error class for the same bad input."""
    # Given inputs that make the C library return each error status;
    module = native()
    for values in bad_inputs(name):
        # when the pyo3 function with the same name is called with the same inputs,
        expected = outcome(getattr(ctypes_layer, name), values)
        actual = outcome(getattr(module, name), values)
        # then it raises the same error class with the same fields and message as the ctypes
        # layer (or both give a result with equal bits).
        assert actual == expected, (name, values)


def test_bad_inputs_reach_each_error_status() -> None:
    """Scenario: same error class for the same bad input (the inputs reach the statuses)."""
    # Given the bad inputs of every public function;
    statuses = set()
    for name in PUBLIC:
        for values in bad_inputs(name):
            # when the ctypes layer runs them,
            result = outcome(getattr(ctypes_layer, name), values)
            if result[0] == "error" and result[2][0] is not None:
                statuses.add(result[2][1])
    # then they make the invalid-input, out-of-range and no-value statuses at least.
    assert {1, 2, 3} <= statuses, statuses


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_slice_inputs_through_the_buffer_protocol(suffix: str) -> None:
    """Scenario: slice inputs through the buffer protocol."""
    # Given slice inputs as bytes, array.array and memoryview;
    code = "f" if suffix else "d"
    name = "standard_step_profile" + suffix
    candidates = [
        array.array(code, [sign * x for x in (5.0, 10.0, 20.0, 40.0)]) for sign in (1.0, -1.0)
    ]
    values = arguments(name) | {"depths": [0.0] * 4}
    results = [
        (numbers, outcome(getattr(ctypes_layer, name), values | {"stations": numbers}))
        for numbers in candidates
    ]
    numbers, expected = next((n, r) for n, r in results if r[0] == "ok")
    for stations in (numbers.tobytes(), numbers, memoryview(numbers)):
        # when they go to a pyo3 function that takes a slice,
        actual = outcome(getattr(native(), name), values | {"stations": stations})
        # then the call succeeds and the result has equal bits to the ctypes call.
        assert actual == expected, type(stations)


def test_gil_released_around_pure_math() -> None:
    """Scenario: GIL released around pure math."""
    # Given a long pure-math pyo3 call on one Python thread;
    function = native().direct_step_length
    values = arguments("direct_step_length") | {"steps": 3_000_000}
    counter = [0]
    seen: list[int] = []
    done = threading.Event()

    def worker() -> None:
        start = counter[0]
        began = time.perf_counter()
        function(**values)
        seen.extend([counter[0] - start, time.perf_counter() - began])
        done.set()

    thread = threading.Thread(target=worker)
    # when a second Python thread increments a counter during that call,
    thread.start()
    while not done.is_set():
        counter[0] += 1
    thread.join()
    # then the counter increases before the call returns.
    increments, seconds = seen
    assert seconds > 0.02, "the call is too short to measure"
    assert increments > 1000, seen
