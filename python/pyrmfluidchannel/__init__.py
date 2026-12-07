"""Unit-neutral open-channel hydraulics through the compiled pyo3 module or the C library.

The functions and the error classes come from the compiled module ``_native_pyo3`` when it is
present (the wheel holds it). Else they come from the ctypes layer over the C library.
``BACKEND`` names the layer in use: ``"pyo3"`` or ``"ctypes"``.
"""

import importlib
from types import ModuleType

from . import _errors, _functions, _native
from ._functions import Barrel as Barrel
from ._functions import Reach as Reach
from ._functions import SectionKind as SectionKind


def _compiled() -> ModuleType | None:
    """Return the compiled pyo3 module, or None when it is absent or its import is blocked."""
    try:
        return importlib.import_module("._native_pyo3", __name__)
    except ImportError:
        return None


_pyo3 = _compiled()
BACKEND = "ctypes" if _pyo3 is None else "pyo3"
__version__ = _native.LIB.rm_fluidchannel_version().decode()
_functions_names = [
    name + suffix
    for name in (_functions.FUNCTIONS | _functions.PART2_FUNCTIONS)
    for suffix in ("", "_f32")
]
_error_names = [name for name in vars(_errors) if name.endswith("Error")]
_exports = [
    *_error_names,
    *["Section", "Reach", "Culvert", "SectionKind", "Barrel", "LibraryNotFoundError"],
    *_functions_names,
]
globals()["__all__"] = _exports
for _module in (_errors, _functions, _native):
    globals().update({name: getattr(_module, name) for name in _exports if hasattr(_module, name)})
if _pyo3 is not None:
    # The records stay the ctypes classes: the pyo3 functions read their fields by name.
    globals().update({name: getattr(_pyo3, name) for name in _functions_names + _error_names})
