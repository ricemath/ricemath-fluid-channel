"""Check concurrent calls against serial bits and exception identities."""

import struct
from concurrent.futures import ThreadPoolExecutor
from time import monotonic
from typing import TYPE_CHECKING, cast

if TYPE_CHECKING:
    from collections.abc import Callable

import ricemath_fluid_channel as channel
from test_replay import FUNCTIONS, Row, arguments, read_replay


def outcome(row: Row) -> tuple[object, ...]:
    """Capture scalar/profile bits or the exception class, status and field name."""
    # The replay adapter pairs each function's signature with its decoded arguments.
    function = cast("Callable[..., float | None]", FUNCTIONS[row.name][0])
    if row.precision == "f32":
        function = getattr(channel, row.name + "_f32")
    values = arguments(row)
    try:
        result = function(*values)
    except channel.FluidChannelError as error:
        return type(error), error.status, error.name
    results = cast("list[float]", values[-1]) if result is None else [result]
    return tuple(struct.pack(">d", value) for value in results)


def test_threads_equal_serial_bits() -> None:
    """Given eight threads, when all rows run four times, then serial outcomes match."""
    start = monotonic()
    rows, end = read_replay()
    assert len(rows) == end
    assert {(row.precision, row.name) for row in rows} == {
        (precision, name) for precision in ("f64", "f32") for name in FUNCTIONS
    }
    serial = [outcome(row) for row in rows]
    assert any(row.status for row in rows)
    # The C library has no state; each call makes its own detail struct.
    # ctypes.CDLL releases the interpreter lock during the native call.
    with ThreadPoolExecutor(max_workers=8) as executor:
        for actual, expected in zip(executor.map(outcome, rows * 4), serial * 4, strict=True):
            assert actual == expected
    assert monotonic() - start < 20
