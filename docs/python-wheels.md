# pyrmathfluidchannel wheels

## Platforms

The workflow [`wheels.yml`](../.github/workflows/wheels.yml) builds these wheels.

| Operating system | CPU | Wheel platform tag | Python and ABI tag | Replay test in the workflow |
|---|---|---|---|---|
| Linux (glibc) | x86_64 | `manylinux`, x86_64 | `cp311-abi3` | yes |
| Linux (musl) | x86_64 | `musllinux_1_2_x86_64` | `cp311-abi3` | no |
| Linux (glibc) | aarch64 | `manylinux`, aarch64 | `cp311-abi3` | yes |
| Linux (musl) | aarch64 | `musllinux_1_2_aarch64` | `cp311-abi3` | no |
| macOS | x86_64 | `macosx_11_0_x86_64` | `cp311-abi3` | yes |
| macOS | arm64 | `macosx_11_0_arm64` | `cp311-abi3` | yes |
| Windows | x86-64 | `win_amd64` | `cp311-abi3` | yes |

The workflow sets the macOS deployment target to 11.0.
It sets `manylinux: auto` for the glibc wheels and does not name a minimum glibc version.
The file name of each glibc wheel gives its `manylinux` version.

The C library of a musl wheel is a shared library that links the C runtime dynamically.
The musl Rust targets build a shared library only when the flag `-C target-feature=-crt-static` is set.
The before-script sets this flag in `RUSTFLAGS` for the C library build of the musl legs only.
The shared library of a musl wheel needs the system library `libgcc_s.so.1` (package `libgcc` on Alpine Linux).

The replay test installs the wheel with Python 3.12.
It compares the results with the Rust results of the test data.

## Contents of a wheel

- The compiled pyo3 module `pyrmathfluidchannel._native_pyo3`.
- The C library of the crate, in `pyrmathfluidchannel/_lib/`.
- The Python files, which include the `ctypes` layer.
- The type stub `__init__.pyi` and the marker file `py.typed`.
- The licence files `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.

## Runtime dependencies

A wheel needs no other Python package.

## Source distribution

The workflow does not build a source distribution.
For another platform, [build from source](python-install.md#build-from-source).

## How a release is made

A tag `py-v<version>` starts the workflow.
The version in the tag must match the version in `python/pyproject.toml`.
For example, the tag for version 0.1.1 is `py-v0.1.1`.
The `publish` job uploads the wheels with PyPI trusted publishing.
It uses no token and no secret.
The [release document](python-release.md) gives the steps.
