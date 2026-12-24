"""Build the ctypes runtime on the consumer host for source distributions."""
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import sysconfig
import tempfile

from setuptools import Distribution, setup
from setuptools.command.build_py import build_py
from wheel.bdist_wheel import bdist_wheel


def _native_filenames():
    if sys.platform == "win32":
        return "raster_engine.dll", "raster-engine.exe", "skarve.exe"
    if sys.platform == "darwin":
        return "libraster_engine.dylib", "raster-engine", "skarve"
    return "libraster_engine.so", "raster-engine", "skarve"


def _asked(name):
    """Whether an environment variable says yes or no, or None if it says nothing."""
    value = os.environ.get(name, "").lower()
    return value in ("1", "true", "yes") if value else None


def _find_gdal():
    """The version of the installed GDAL, "" if there is one of an unknown version, or None."""
    if any(os.environ.get(name) for name in ("GDAL_HOME", "GDAL_INCLUDE_DIR", "GDAL_LIB_DIR")):
        return os.environ.get("GDAL_VERSION", "")
    config = shutil.which("gdal-config")
    if not config:
        return None
    asked = subprocess.run([config, "--version"], capture_output=True, text=True, check=False)
    return asked.stdout.strip() if asked.returncode == 0 else None


def _features():
    """What to build: the options for Cargo, and the version of GDAL that its bindings know."""
    if _asked("SKARVE_PURE_RUST"):
        return ["--no-default-features"], None
    version = None if _asked("SKARVE_GDAL") is False else _find_gdal()
    numbers = version and tuple(int(n) for n in re.findall(r"\d+", version)[:2])
    if version is None or numbers and numbers < (3, 8):
        if _asked("SKARVE_GDAL"):
            found = f"found only {version}" if version else "did not find it"
            raise RuntimeError(
                f"Skarve needs GDAL 3.8 or later with its headers, and {found}. Install "
                "libgdal-dev (Linux) or gdal (Homebrew), or build without SKARVE_GDAL=1."
            )
        print("Skarve is built without GDAL.", file=sys.stderr)
        return ["--no-default-features", "--features", "fast-codecs"], None
    # The bindings for the last version they know also work with later ones.
    return [], "3.12.0" if numbers and numbers > (3, 12) else None


class BuildWithNative(build_py):
    def run(self):
        root = Path(__file__).resolve().parent
        lib_name, built_bin_name, installed_bin_name = _native_filenames()
        library = root / "skarve" / "_native" / lib_name
        binary = root / "skarve" / "_native" / installed_bin_name
        if not library.is_file() or not binary.is_file():
            sources = list((root / "native_source").glob("skarve-*/Cargo.toml"))
            if len(sources) != 1:
                raise RuntimeError("Skarve source package is incomplete: missing Rust crate")
            cargo = shutil.which("cargo") or str(Path.home() / ".cargo/bin/cargo")
            if not Path(cargo).is_file() and not shutil.which(cargo):
                raise RuntimeError("Skarve needs Rust (cargo) to build from source; install rustup first")
            features, gdal_version = _features()
            with tempfile.TemporaryDirectory(prefix="skarve-python-native-") as temporary:
                env = os.environ.copy()
                env["CARGO_TARGET_DIR"] = temporary
                env.setdefault("CARGO_BUILD_JOBS", "2")
                if gdal_version:
                    env.setdefault("GDAL_VERSION", gdal_version)
                remap = f"--remap-path-prefix={sources[0].parent}=skarve"
                env["RUSTFLAGS"] = f"{env.get('RUSTFLAGS', '')} {remap}".strip()
                jobs = env["CARGO_BUILD_JOBS"]
                cargo_cmd = [cargo, "build", "--locked", "--release", "-j", jobs, *features]
                subprocess.run(cargo_cmd, cwd=sources[0].parent, env=env, check=True)
                built = Path(temporary) / "release" / lib_name
                built_binary = Path(temporary) / "release" / built_bin_name
                if not built.is_file() or not built_binary.is_file():
                    raise RuntimeError("Cargo did not produce the Skarve native library and CLI")
                library.parent.mkdir(parents=True, exist_ok=True)
                shutil.copy2(built, library)
                shutil.copy2(built_binary, binary)
        super().run()


class WithBinaries(Distribution):
    def has_ext_modules(self):
        # The library is not an extension module, but it also only runs on one kind of system.
        return True


class PlatformWheel(bdist_wheel):
    def get_tag(self):
        # `--plat-name` names the oldest system that the binaries run on.
        plat = self.plat_name if self.plat_name_supplied else sysconfig.get_platform()
        return "py3", "none", plat.replace("-", "_").replace(".", "_")


setup(
    cmdclass={"bdist_wheel": PlatformWheel, "build_py": BuildWithNative},
    distclass=WithBinaries,
)
