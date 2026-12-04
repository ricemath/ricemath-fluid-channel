"""Unit-neutral open-channel hydraulics through the Rust C library."""

from . import _errors, _functions, _native

__version__ = _native.LIB.rm_fluidchannel_version().decode()
__all__ = (
    [name for name in vars(_errors) if name.endswith("Error")]
    + ["Section", "Reach", "Culvert", "SectionKind", "Barrel", "LibraryNotFoundError"]
    + [name + suffix for name in _functions.FUNCTIONS for suffix in ("", "_f32")]
)
for _name in __all__:
    globals()[_name] = next(
        getattr(module, _name)
        for module in (_errors, _functions, _native)
        if hasattr(module, _name)
    )
