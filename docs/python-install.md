# Install pyrmathfluidchannel

## Python versions and wheels

You need CPython 3.11 or later.
The wheels use the stable ABI tag `cp311-abi3`.
One wheel for a platform serves all these Python versions.
The [wheel notes](python-wheels.md) list the platforms.

## Install in a virtual environment

On Linux and macOS:

```sh
python3 -m venv .venv
. .venv/bin/activate
pip install pyrmathfluidchannel
```

On Windows, in PowerShell:

```powershell
py -m venv .venv
.venv\Scripts\Activate.ps1
pip install pyrmathfluidchannel
```

## Check the installation

Run this program.
It calculates the uniform discharge of a rectangular channel in SI units.

```python
import pyrmathfluidchannel as channel

section = channel.Section(width=3.0, kind=channel.SectionKind.RECTANGULAR)
discharge = channel.manning_discharge(section, depth=1.0, n=0.03, slope=0.001, k=1.0)
print(f"discharge: {discharge:.4f} m^3/s")
```

The program prints `discharge: 2.2496 m^3/s`.

## Build from source

Use this procedure when no wheel matches your platform.
The release workflow makes wheels only, with no source distribution.
Thus you build from a copy of the repository.

You need these tools:

- The stable Rust toolchain, as `rust-toolchain.toml` sets it. The pyo3 crate needs Rust 1.85 or later.
- maturin, version 1.9 or later and before version 2.
- CPython 3.11 or later.

Get the repository and the Rust dependencies:

```sh
git clone https://github.com/ricemath/ricemath-fluid-channel.git
cd ricemath-fluid-channel
cargo fetch --locked
cargo fetch --locked --manifest-path python/pyo3/Cargo.toml
```

Build the C library, then build the wheel.
The `maturin build` command is the same as in `tools/gate.sh`.

```sh
cargo build --release --locked -p ricemath-fluid-channel-capi
mkdir -p python/pyrmathfluidchannel/_lib
cp target/release/libricemath_fluid_channel_capi.so python/pyrmathfluidchannel/_lib/
cp LICENSE-MIT LICENSE-APACHE NOTICE python/
cd python
maturin build --release --offline --locked --target-dir ../target/pyo3 -o ../target/wheels -i python3 --auditwheel skip --quiet
cd ..
pip install --no-index --find-links target/wheels pyrmathfluidchannel
```

These commands are for Linux.
On macOS, copy `libricemath_fluid_channel_capi.dylib` instead.
On Windows, use a bash shell and copy `ricemath_fluid_channel_capi.dll` instead.
On Windows, give `-i python` instead of `-i python3`.

## Use your own C library

The package loads the C library when you import it.
This is true for both [backends](python-notes.md#which-backend-is-in-use).
Set `RICEMATH_FLUID_CHANNEL_LIB` to the absolute path of your library before the import.
The package then loads only that file.

```sh
export RICEMATH_FLUID_CHANNEL_LIB="$PWD/target/release/libricemath_fluid_channel_capi.so"
```

Without this variable, the package looks in its `_lib/` directory first.
Then it looks in the `target/release/` directory of a repository copy.

The variable does not replace the compiled pyo3 module.
When that module is present, it does the calculations.

## When no library is found

The import raises `LibraryNotFoundError`, which is a subclass of `OSError`.
The message starts with `RICEMATH_FLUID_CHANNEL_LIB=`.
It then gives the wheel library path, the repository library path and each load error.

## Uninstall

```sh
pip uninstall pyrmathfluidchannel
```
