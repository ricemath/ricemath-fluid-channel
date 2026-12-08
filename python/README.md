# pyrmathfluidchannel

Open-channel hydraulics for Python: Manning and Chezy discharge and normal depth, critical depth,
specific energy, hydraulic jumps, gradually varied flow, weirs and culverts.

The wheel holds a compiled pyo3 module (`pyrmathfluidchannel._native_pyo3`, abi3, CPython 3.11+)
over the Rust crate
[ricemath-fluid-channel](https://github.com/ricemath/ricemath-fluid-channel-rust), and the C
library of that crate with a ctypes layer as the fallback. It has no runtime dependency.

```sh
pip install pyrmathfluidchannel
```

```python
import pyrmathfluidchannel
```

The API, the error classes and a checked example are in `docs/python.md` of the repository.
Licence: MIT OR Apache-2.0.
