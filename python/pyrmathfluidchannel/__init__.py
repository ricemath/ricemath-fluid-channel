"""Unit-neutral open-channel hydraulics through the compiled pyo3 module or the C library.

The functions and the error classes come from the compiled module ``_native_pyo3`` when it is
present (the wheel holds it). Else they come from the ctypes layer over the C library.
``BACKEND`` names the layer in use: ``"pyo3"`` or ``"ctypes"``.
"""

import importlib
from types import ModuleType

from . import _errors, _functions, _native, _uncertain
from ._uncertain import NearLimitWarning as NearLimitWarning
from ._functions import Barrel as Barrel
from ._functions import Reach as Reach
from ._functions import SectionKind as SectionKind

# The import of _native_pyo3 fails when the module is absent or its import is blocked.
_pyo3: ModuleType | None
try:
    _pyo3 = importlib.import_module("._native_pyo3", __name__)
except ImportError:
    _pyo3 = None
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
    "NearLimitWarning",
    *_functions_names,
]
globals()["__all__"] = _exports
for _module in (_errors, _functions, _native):
    globals().update({name: getattr(_module, name) for name in _exports if hasattr(_module, name)})
if _pyo3 is not None:
    # The records stay the ctypes classes: the pyo3 functions read their fields by name.
    globals().update({name: getattr(_pyo3, name) for name in _functions_names + _error_names})

for _name in _functions_names:
    _plain = getattr(_functions, _name)
    globals()[_name] = _uncertain.wrap(
        _name.removesuffix("_f32"),
        "_f32" if _name.endswith("_f32") else "",
        globals()[_name],
        _plain,
    )
