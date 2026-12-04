"""Unit-neutral open-channel hydraulics through the Rust C library."""

from . import _errors, _functions, _native
from ._functions import Barrel as Barrel
from ._functions import Reach as Reach
from ._functions import SectionKind as SectionKind

__version__ = _native.LIB.rm_fluidchannel_version().decode()
_exports = (
    [name for name in vars(_errors) if name.endswith("Error")]
    + ["Section", "Reach", "Culvert", "SectionKind", "Barrel", "LibraryNotFoundError"]
    + [name + suffix for name in _functions.FUNCTIONS for suffix in ("", "_f32")]
)
__all__ = _exports
for _name in _exports:
    globals()[_name] = next(
        getattr(module, _name)
        for module in (_errors, _functions, _native)
        if hasattr(module, _name)
    )
