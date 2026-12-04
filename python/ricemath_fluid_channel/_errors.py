"""Stateless exceptions decoded from each call's own C error detail."""

from ._native import LIB, Detail


class FluidChannelError(Exception):
    """Expose the full status, argument position and caller-owned detail."""

    expected: int | None
    found: int | None
    index: int | None
    expected_value: float | None
    found_value: float | None

    def __init__(self, status: int, detail: Detail) -> None:
        """Copy every detail before returning control to the caller."""
        self.status, self.kind = status, LIB.rm_fluidchannel_error_kind(status)
        self.kind_name = LIB.rm_fluidchannel_error_kind_name(status).decode()
        self.name, self.reason = detail.field.decode(), detail.reason.decode()
        self.position = (status >> 8) - 1 if status >= 256 else None
        for bit, field in enumerate(
            ("expected", "found", "index", "expected_value", "found_value")
        ):
            setattr(self, field, getattr(detail, field) if detail.set & (1 << bit) else None)
        super().__init__(f"{self.kind_name}: {self.name}: {self.reason}")


ERRORS = [FluidChannelError]
for _kind in range(1, 8):
    _name = (
        LIB.rm_fluidchannel_error_kind_name(_kind)
        .decode()
        .removesuffix("_error")
        .title()
        .replace("_", "")
        + "Error"
    )
    _base = (
        ValueError if _kind in (1, 2, 5) else ArithmeticError if _kind in (3, 4, 6) else Exception
    )
    _class = type(_name, (FluidChannelError, _base), {"__doc__": f"C {_name} failure."})
    globals()[_name] = _class
    ERRORS.append(_class)


def check(code: int, detail: Detail) -> None:
    """Raise an exception for a nonzero result code."""
    if code:
        raise ERRORS[min(code & 255, 7)](code, detail)
