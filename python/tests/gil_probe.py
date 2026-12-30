"""Print the state of the GIL before and after the import of the package, in a fresh process."""

import sys
from pathlib import Path


def gil_enabled() -> bool:
    """Return True when the GIL is on (a Python without the call always has it)."""
    probe = getattr(sys, "_is_gil_enabled", None)
    return True if probe is None else bool(probe())


def same_or_free(pair: tuple[bool, bool], *, free_threaded: bool) -> bool:
    """Return True when the import left the GIL as it was; a free-threaded Python has it off."""
    before, after = pair
    if free_threaded:
        return not before and not after
    return before == after


def main() -> None:
    """Print `before after` as two words, each True or False."""
    sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
    before = gil_enabled()
    import pyrmathfluidchannel  # noqa: F401, PLC0415 (the import is the thing under test)

    print(before, gil_enabled())


if __name__ == "__main__":
    main()
