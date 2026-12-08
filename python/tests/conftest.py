"""The backend fixture: the replay tests run through the ctypes layer and the pyo3 module."""

from __future__ import annotations

import importlib.machinery
import importlib.util
import os
import sys
from types import ModuleType, SimpleNamespace

import pyrmathfluidchannel as channel
import pytest
from pyrmathfluidchannel import _errors, _functions
from test_replay import FUNCTIONS, PYO3


@pytest.fixture(params=["ctypes", "pyo3"])
def backend(request: pytest.FixtureRequest) -> SimpleNamespace:
    """Each replay test runs through the ctypes layer and through the pyo3 module.

    The pyo3 module is the one in use, else the build that RICEMATH_FLUID_CHANNEL_PYO3 names.
    """
    source: ModuleType | None = _functions
    error = _errors.FluidChannelError
    if request.param == "pyo3":
        path = os.environ.get("RICEMATH_FLUID_CHANNEL_PYO3")
        if channel.BACKEND == "pyo3" or PYO3 in sys.modules:
            source = sys.modules[PYO3]
        elif path:
            loader = importlib.machinery.ExtensionFileLoader(PYO3, path)
            spec = importlib.util.spec_from_file_location(PYO3, path, loader=loader)
            assert spec is not None
            source = importlib.util.module_from_spec(spec)
            sys.modules[PYO3] = source
            loader.exec_module(source)
        else:
            pytest.skip("the pyo3 module is not installed and RICEMATH_FLUID_CHANNEL_PYO3 is unset")
        assert source is not None
        error = source.FluidChannelError
    names = [name + suffix for name in FUNCTIONS for suffix in ("", "_f32")]
    calls = {name: getattr(source, name) for name in names}
    return SimpleNamespace(module=source, error=error, **calls)
