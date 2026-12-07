"""Build a platform wheel that holds the C library of capi/ in pyrmfluidchannel/_lib/."""

from __future__ import annotations

import os
import shutil
import sys
from pathlib import Path

from setuptools import Distribution, setup
from setuptools.command.bdist_wheel import bdist_wheel
from setuptools.command.build_py import build_py

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
CRATE = "ricemath-fluid-channel-capi"
LICENCES = ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE")


def library_name() -> str:
    """Return the file name of the C library for the platform of this build."""
    if sys.platform == "win32":
        return "ricemath_fluid_channel_capi.dll"
    if sys.platform == "darwin":
        return "libricemath_fluid_channel_capi.dylib"
    return "libricemath_fluid_channel_capi.so"


def release_folder() -> Path:
    """Return target/release/, or target/<triple>/release/ when CARGO_BUILD_TARGET is set."""
    triple = os.environ.get("CARGO_BUILD_TARGET")
    target = ROOT / "target"
    return target / triple / "release" if triple else target / "release"


def copy_licences() -> None:
    """Copy the licence files of the repository root next to pyproject.toml."""
    for name in LICENCES:
        source = ROOT / name
        if source.is_file():
            shutil.copyfile(source, HERE / name)


class BuildPy(build_py):
    """Build the C library with cargo and copy it into the build copy of the package."""

    def run(self) -> None:
        """Run cargo, then the usual build_py, then copy the library into _lib/."""
        cargo = shutil.which("cargo")
        if cargo is None:
            message = "cargo is not on PATH; install Rust to build pyrmfluidchannel"
            raise RuntimeError(message)
        manifest = str(ROOT / "Cargo.toml")
        command: list[str | os.PathLike[str] | bytes] = [
            cargo,
            "build",
            "--release",
            "--locked",
            "-p",
            CRATE,
        ]
        command += ["--manifest-path", manifest]
        # Run in the repository root, so rustup reads its rust-toolchain.toml.
        previous = Path.cwd()
        os.chdir(ROOT)
        try:
            self.spawn(command)
        finally:
            os.chdir(previous)
        super().run()
        library = release_folder() / library_name()
        if not library.is_file():
            message = f"cargo did not make {library}"
            raise RuntimeError(message)
        folder = Path(self.build_lib) / "pyrmfluidchannel" / "_lib"
        folder.mkdir(parents=True, exist_ok=True)
        shutil.copy2(library, folder / library_name())


def has_native_part(_distribution: Distribution) -> bool:
    """Report a native part: the wheel is never tagged -any."""
    return True


# A Distribution subclass with a native library, so the wheel has a platform tag.
BinaryDistribution = type(
    "BinaryDistribution", (Distribution,), {"has_ext_modules": has_native_part}
)


class BdistWheel(bdist_wheel):
    """Tag the wheel py3-none-<platform>: ctypes needs no Python ABI."""

    def get_tag(self) -> tuple[str, str, str]:
        """Keep the platform tag; use py3 and none for the Python and ABI tags."""
        _, _, platform = super().get_tag()
        return "py3", "none", platform


copy_licences()
setup(distclass=BinaryDistribution, cmdclass={"build_py": BuildPy, "bdist_wheel": BdistWheel})
