"""Build the ctypes runtime on the consumer host for source distributions."""
import os
from pathlib import Path
import platform
import shutil
import subprocess
import sys
import sysconfig
import tempfile

from setuptools import setup
from setuptools.command.build_py import build_py
from wheel.bdist_wheel import bdist_wheel


def _native_filenames():
    if sys.platform == "win32":
        return "raster_engine.dll", "raster-engine.exe", "skarve.exe"
    if sys.platform == "darwin":
        return "libraster_engine.dylib", "raster-engine", "skarve"
    return "libraster_engine.so", "raster-engine", "skarve"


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
            pure_rust = os.environ.get("SKARVE_PURE_RUST") in ("1", "true", "TRUE", "yes", "YES")
            geoparquet = os.environ.get("SKARVE_GEOPARQUET") in ("1", "true", "TRUE", "yes", "YES")
            if not pure_rust and sys.platform != "win32" and not (
                shutil.which("gdal-config")
                or os.environ.get("GDAL_INCLUDE_DIR")
                or os.environ.get("GDAL_HOME")
            ):
                raise RuntimeError(
                    "Skarve needs GDAL 3.8+ development packages (e.g., libgdal-dev on Linux, `brew install gdal` on macOS), or set SKARVE_PURE_RUST=1 for zero-C-dependency pure-Rust GeoTIFF/COG/SKV/Zarr builds"
                )
            with tempfile.TemporaryDirectory(prefix="skarve-python-native-") as temporary:
                env = os.environ.copy()
                env["CARGO_TARGET_DIR"] = temporary
                env.setdefault("CARGO_BUILD_JOBS", "2")
                if pure_rust:
                    env["SKARVE_LIBDEFLATE"] = "0"
                elif sys.platform != "win32" and "GDAL_VERSION" not in env:
                    gdal_cfg = shutil.which("gdal-config")
                    if gdal_cfg:
                        probe = subprocess.run(
                            [gdal_cfg, "--version"],
                            capture_output=True,
                            text=True,
                            check=False,
                        )
                        parts = probe.stdout.strip().split(".")
                        if (
                            probe.returncode == 0
                            and len(parts) >= 2
                            and parts[0].isdigit()
                            and parts[1].isdigit()
                            and int(parts[0]) == 3
                            and int(parts[1]) > 12
                        ):
                            env["GDAL_VERSION"] = "3.12.0"
                remap = f"--remap-path-prefix={sources[0].parent}=skarve"
                env["RUSTFLAGS"] = f"{env.get('RUSTFLAGS', '')} {remap}".strip()
                jobs = env["CARGO_BUILD_JOBS"]
                cargo_cmd = [cargo, "build", "--locked", "--release", "-j", jobs]
                if pure_rust:
                    cargo_cmd.append("--no-default-features")
                if geoparquet:
                    cargo_cmd.extend(["--features", "geoparquet"])
                subprocess.run(cargo_cmd, cwd=sources[0].parent, env=env, check=True)
                built = Path(temporary) / "release" / lib_name
                built_binary = Path(temporary) / "release" / built_bin_name
                if not built.is_file() or not built_binary.is_file():
                    raise RuntimeError("Cargo did not produce the Skarve native library and CLI")
                library.parent.mkdir(parents=True, exist_ok=True)
                shutil.copy2(built, library)
                shutil.copy2(built_binary, binary)
        super().run()


class PlatformWheel(bdist_wheel):
    def finalize_options(self):
        super().finalize_options()
        self.root_is_pure = False

    def get_tag(self):
        plat = sysconfig.get_platform().replace("-", "_").replace(".", "_")
        if plat == "linux_x86_64" or platform.system() == "Linux":
            return "py3", "none", plat
        return "py3", "none", plat


setup(cmdclass={"bdist_wheel": PlatformWheel, "build_py": BuildWithNative})
