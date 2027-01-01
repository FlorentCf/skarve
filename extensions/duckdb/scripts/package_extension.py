#!/usr/bin/env python3
"""Package a compiled skarve_duckdb shared library into a loadable `.duckdb_extension` binary.

Optionally strips local/debug symbols (preserving dynamic exports such as `skarve_init_c_api`)
and appends the official DuckDB extension metadata footer (534 bytes: 22-byte header magic +
8x 32-byte metadata fields + 256-byte unsigned signature block), matching DuckDB's
`extension-ci-tools/scripts/append_extension_metadata.py` for C_STRUCT ABI v1.5.6.
"""
from __future__ import annotations

import argparse
import platform
import shutil
import subprocess
import sys
from pathlib import Path

# Exact 22-byte WebAssembly custom section header used as footer delimiter across all DuckDB
# platforms (matches duckdb/extension-ci-tools/scripts/append_extension_metadata.py):
#   0x00 (custom section) | 0x93 0x04 (LEB128 531) | 0x10 (len 16) | "duckdb_signature" | 0x80 0x04 (LEB128 512)
START_SIGNATURE = b"\x00\x93\x04\x10duckdb_signature\x80\x04"


def detect_duckdb_platform() -> str:
    sys_name = platform.system().lower()
    machine = platform.machine().lower()
    if sys_name == "linux":
        if machine in ("x86_64", "amd64"):
            return "linux_amd64"
        if machine in ("aarch64", "arm64"):
            return "linux_arm64"
    elif sys_name == "darwin":
        if machine in ("arm64", "aarch64"):
            return "osx_arm64"
        if machine in ("x86_64", "amd64"):
            return "osx_amd64"
    elif sys_name == "windows":
        if machine in ("x86_64", "amd64"):
            return "windows_amd64"
    raise SystemExit(
        f"Unsupported host platform for auto-detection: {sys_name}/{machine}; pass --platform explicitly"
    )


def padded_field(text: str) -> bytes:
    raw = text.encode("ascii")
    if len(raw) > 32:
        raise ValueError(f"DuckDB metadata field exceeds 32 bytes: {text!r}")
    return raw.ljust(32, b"\x00")


def maybe_strip_binary(path: Path) -> bool:
    strip_bin = shutil.which("strip")
    if not strip_bin:
        return False
    sys_name = platform.system().lower()
    if sys_name == "linux":
        cmd = [strip_bin, "--strip-unneeded", str(path)]
    elif sys_name == "darwin":
        cmd = [strip_bin, "-x", str(path)]
    else:
        return False
    res = subprocess.run(cmd, capture_output=True)
    return res.returncode == 0


def package_extension(
    library_path: Path,
    output_path: Path,
    duckdb_platform: str,
    duckdb_version: str = "v1.5.6",
    extension_version: str = "v0.1.0",
    abi_type: str = "C_STRUCT",
    strip_symbols: bool = True,
) -> None:
    if not library_path.is_file():
        raise FileNotFoundError(f"Shared library not found: {library_path}")
    output_path.parent.mkdir(parents=True, exist_ok=True)
    tmp_path = output_path.with_suffix(output_path.suffix + ".tmp")
    shutil.copyfile(library_path, tmp_path)

    stripped = maybe_strip_binary(tmp_path) if strip_symbols else False

    with tmp_path.open("ab") as f:
        f.write(START_SIGNATURE)
        f.write(padded_field(""))                 # FIELD8 (unused)
        f.write(padded_field(""))                 # FIELD7 (unused)
        f.write(padded_field(""))                 # FIELD6 (unused)
        f.write(padded_field(abi_type))           # FIELD5 (abi_type)
        f.write(padded_field(extension_version))  # FIELD4 (extension_version)
        f.write(padded_field(duckdb_version))     # FIELD3 (duckdb_version)
        f.write(padded_field(duckdb_platform))    # FIELD2 (duckdb_platform)
        f.write(padded_field("4"))                # FIELD1 (header signature = 4)
        f.write(b"\x00" * 256)                    # Unsigned signature block

    shutil.move(str(tmp_path), str(output_path))
    size_mb = output_path.stat().st_size / (1024 * 1024)
    print(
        f"Packaged {output_path} ({size_mb:.2f} MiB, stripped={stripped}, "
        f"abi={abi_type}, c_api={duckdb_version}, ext={extension_version}, platform={duckdb_platform})"
    )


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--library", type=Path, required=True, help="Compiled shared library (.so/.dylib/.dll)")
    parser.add_argument("--output", type=Path, required=True, help="Output .duckdb_extension path")
    parser.add_argument("--platform", default=None, help="DuckDB platform string (e.g. linux_amd64, osx_arm64)")
    parser.add_argument("--duckdb-version", default="v1.5.6", help="Target DuckDB C API version (default: v1.5.6)")
    parser.add_argument("--extension-version", default="v0.1.0", help="Extension version string")
    parser.add_argument("--abi-type", default="C_STRUCT", help="DuckDB ABI type (default: C_STRUCT)")
    parser.add_argument("--no-strip", action="store_true", help="Do not strip local/debug symbols before packaging")
    args = parser.parse_args()

    plat = args.platform or detect_duckdb_platform()
    package_extension(
        library_path=args.library,
        output_path=args.output,
        duckdb_platform=plat,
        duckdb_version=args.duckdb_version,
        extension_version=args.extension_version,
        abi_type=args.abi_type,
        strip_symbols=not args.no_strip,
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
