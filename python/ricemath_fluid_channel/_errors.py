"""Stateless exceptions decoded from each call's own C error detail."""

from ._native import LIB, Detail


class FluidChannelError(Exception):
    """Expose the full status, argument position and caller-owned detail."""

    def __init__(self, status: int, detail: Detail) -> None:
        """Copy every detail before returning control to the caller."""
        self.status = status
        self.kind = LIB.rm_fluidchannel_error_kind(status)
        self.kind_name = LIB.rm_fluidchannel_error_kind_name(status).decode()
        self.name, self.reason = detail.field.decode(), detail.reason.decode()
        self.position = (status >> 8) - 1 if status >= 256 else None
        for bit, field in enumerate(
            ("expected", "found", "index", "expected_value", "found_value")
        ):
            setattr(self, field, getattr(detail, field) if detail.set & (1 << bit) else None)
        super().__init__(f"{self.kind_name}: {self.name}: {self.reason}")


class InvalidInputError(FluidChannelError, ValueError):
    """An input violates its domain."""


class OutOfRangeError(FluidChannelError, ValueError):
    """An input is outside the method's range."""


class NoValueError(FluidChannelError, ArithmeticError):
    """No finite solution exists."""


class NoConvergenceError(FluidChannelError, ArithmeticError):
    """The solver did not converge."""


class NullPointerError(FluidChannelError, ValueError):
    """A required C pointer was null."""


class PanicError(FluidChannelError, ArithmeticError):
    """The C boundary caught a panic."""


class UnknownError(FluidChannelError):
    """The C boundary returned an unknown kind."""


ERRORS = (
    FluidChannelError,
    InvalidInputError,
    OutOfRangeError,
    NoValueError,
    NoConvergenceError,
    NullPointerError,
    PanicError,
    UnknownError,
)


def check(code: int, detail: Detail) -> None:
    """Raise an exception for a nonzero result code."""
    if code:
        raise ERRORS[min(code & 255, 7)](code, detail)
