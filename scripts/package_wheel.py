#!/usr/bin/env python3
"""Build the Python wheel, the npm package and the archive with the program for one system.

They work without GDAL, PROJ and GEOS, and contain no code under the GPL or LGPL. libdeflate and
zstd are compiled in. Never uploads to any external registry.

The wheel names the oldest system that its binaries run on, as they say it themselves.
On Linux, that is the glibc of this machine, unless `--target` asks for an older one:

    pip install -r scripts/wheel-requirements.txt
    python scripts/package_wheel.py --target x86_64-unknown-linux-gnu.2.17 --output-dir dist
"""
from __future__ import annotations

import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shlex
import shutil
import struct
import subprocess
import sys
import sysconfig
import tarfile
import tempfile
import tomllib
import zipfile

import npm_packages

ROOT = Path(__file__).resolve().parents[1]

# No GDAL, with fast C decoders (`fast-codecs`) and optional GeoParquet 2.0 (`geoparquet`).
COMPILED_IN = ["libdeflate (MIT)", "zstd (BSD-3-Clause)"]


def cargo_features(geoparquet: bool = True) -> tuple[str, ...]:
    enabled = ["fast-codecs", "geoparquet"] if geoparquet else ["fast-codecs"]
    return ("--no-default-features", "--features", ",".join(enabled))

FORBIDDEN_LINK_PATTERNS = (
    "gdal",
    "proj",
    "geos",
    "deflate",
    "netcdf",
    "hdf5",
    "spatialite",
    "pq",
    "mysql",
    "poppler",
)


def sha256_file(path: Path) -> str:
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def run_capture(command: list[str], *, cwd: Path = ROOT, env: dict[str, str] | None = None) -> str:
    res = subprocess.run(command, cwd=cwd, env=env, text=True, capture_output=True, check=False)
    if res.returncode != 0:
        raise RuntimeError(
            f"Command failed ({res.returncode}): {' '.join(command)}\n{res.stderr or res.stdout}"
        )
    return res.stdout


def native_names() -> tuple[str, str]:
    """The names of the library and of the program."""
    if sys.platform == "win32":
        return "raster_engine.dll", "skarve.exe"
    if sys.platform == "darwin":
        return "libraster_engine.dylib", "skarve"
    return "libraster_engine.so", "skarve"


def pe_imports(binary: Path) -> list[str]:
    """DLL names in the import and delay-load tables of a Windows DLL or EXE."""
    data = binary.read_bytes()

    def u16(at: int) -> int:
        return struct.unpack_from("<H", data, at)[0]

    def u32(at: int) -> int:
        return struct.unpack_from("<I", data, at)[0]

    header = u32(0x3C) if data[:2] == b"MZ" else 0
    if data[header : header + 4] != b"PE\0\0":
        raise RuntimeError(f"{binary.name} is not a Windows binary")
    section_count, optional_size = u16(header + 6), u16(header + 20)
    optional = header + 24
    # The data directories come after 96 bytes in 32-bit binaries and 112 in 64-bit ones.
    directories = optional + {0x10B: 96, 0x20B: 112}[u16(optional)]
    directory_count = u32(directories - 4)

    def file_offset(address: int) -> int:
        for section in range(section_count):
            at = optional + optional_size + 40 * section
            start, size, offset = struct.unpack_from("<3I", data, at + 12)
            if start <= address < start + size:
                return offset + address - start
        raise RuntimeError(f"{binary.name} has an import table outside its sections")

    names: list[str] = []
    # Directory number, size of one entry, and where the entry holds the address of the name.
    for directory, entry_size, name_field in ((1, 20, 12), (13, 32, 4)):
        address = u32(directories + 8 * directory) if directory < directory_count else 0
        if address:
            entry = file_offset(address)
            while name := u32(entry + name_field):
                start = file_offset(name)
                names.append(data[start : data.index(b"\0", start)].decode("ascii"))
                entry += entry_size
    return names


def elf_libraries(binary: Path) -> list[str]:
    """Names of the libraries that a Linux binary needs. A static one needs none."""
    dynamic = run_capture(["readelf", "--dynamic", "--wide", str(binary)])
    return re.findall(r"\(NEEDED\).*\[(.+)\]", dynamic)


def linked_libraries(binary: Path) -> list[str]:
    """Names of the shared libraries that a binary asks its system for."""
    if sys.platform == "win32":
        return pe_imports(binary)
    if sys.platform == "darwin":
        lines = run_capture(["otool", "-L", str(binary)]).splitlines()[1:]
        names = [line.strip().split(" (", 1)[0] for line in lines]
        # A library also names itself.
        return [name for name in names if name and Path(name).name != binary.name]
    return elf_libraries(binary)


def is_everywhere(library: str) -> bool:
    """Whether each system of this kind has the library, also a fresh one."""
    if sys.platform == "win32":
        # Visual C++ has to be installed for these.
        return not library.lower().startswith(("vcruntime", "msvcp", "concrt", "vcomp"))
    if sys.platform == "darwin":
        return library.startswith(("/usr/lib/", "/System/"))
    # See https://peps.python.org/pep-0600. The last two are the names of musl.
    common = r"lib(c|m|rt)\.so\.6|lib(dl|util)\.so\.2|lib(rt|pthread|gcc_s)\.so\.[01]|ld-linux.*"
    return re.fullmatch(rf"{common}|libc\.so|libc\.musl-.*", library) is not None


def inspect_dynamic_links(binary: Path, may_be_static: bool = False) -> list[str]:
    """The names of the linked libraries. Each of them has to be on every system of this kind."""
    linked = linked_libraries(binary)
    if not linked and not may_be_static:
        raise RuntimeError(f"Found no linked libraries in {binary.name}, so the check proves nothing")
    for entry in linked:
        lower = Path(entry).name.lower()
        for forbidden in FORBIDDEN_LINK_PATTERNS:
            if forbidden in lower:
                raise RuntimeError(
                    f"{binary.name} unexpectedly linked against '{entry}' (matched '{forbidden}')"
                )
    foreign = [name for name in linked if not is_everywhere(name)]
    if foreign:
        raise RuntimeError(f"Not every system has {', '.join(foreign)}, which {binary.name} needs")
    return linked


def linux_platform(*binaries: Path) -> str:
    """The wheel platform for Linux binaries, by the newest version of glibc that they need."""
    archs = {struct.unpack_from("<H", binary.read_bytes()[:20], 18)[0] for binary in binaries}
    arch = {62: "x86_64", 183: "aarch64"}[archs.pop()]
    if archs:
        raise RuntimeError("The binaries are not for one kind of processor")
    if any(re.match(r"libc\.(so$|musl)", name) for binary in binaries for name in elf_libraries(binary)):
        return f"musllinux_1_2_{arch}"
    symbols = "".join(run_capture(["readelf", "--version-info", "--wide", str(b)]) for b in binaries)
    versions = re.findall(r"\bGLIBC_(\d+)\.(\d+)", symbols)
    # pip knows no tag for glibc before 2.17 on most processors.
    major, minor = max([(2, 17), *((int(major), int(minor)) for major, minor in versions)])
    return f"manylinux_{major}_{minor}_{arch}"


def mac_platform(*binaries: Path) -> str:
    """The wheel platform for macOS binaries, by the oldest version that they say they run on."""
    versions, archs = [], set()
    for binary in binaries:
        commands = run_capture(["otool", "-l", str(binary)])
        # `LC_BUILD_VERSION` has `minos`, and `LC_VERSION_MIN_MACOSX` of older linkers `version`.
        found = re.findall(r"^\s*minos (\d+)\.(\d+)", commands, re.MULTILINE)
        found += re.findall(r"LC_VERSION_MIN_MACOSX\s+cmdsize \d+\s+version (\d+)\.(\d+)", commands)
        versions += [(int(major), int(minor)) for major, minor in found]
        archs |= set(run_capture(["lipo", "-archs", str(binary)]).split())
    if not versions or len(archs) != 1:
        raise RuntimeError("The binaries do not say for which macOS or for which processor they are")
    major, minor = max(versions)
    # From macOS 11 on, only the first number counts.
    return f"macosx_{major}_{0 if major >= 11 else minor}_{archs.pop()}"


def find_wheel_platform(*binaries: Path) -> str:
    """The platform tag of a wheel with these binaries, for the oldest system that can load all of them."""
    if sys.platform.startswith("linux"):
        return linux_platform(*binaries)
    if sys.platform == "darwin":
        return mac_platform(*binaries)
    return sysconfig.get_platform().replace("-", "_").replace(".", "_")


def copy_verified_notices(entries: list[dict], notices_dest: Path) -> list[dict]:
    """Copy the notices of a component in third_party/DEPENDENCIES.json, if they are the reviewed ones."""
    copied = []
    for entry in entries:
        rel = Path(entry["path"])
        src = ROOT / rel
        if not src.is_file() or sha256_file(src) != entry["sha256"]:
            raise RuntimeError(f"Missing or modified notice file: {rel}")
        dst = notices_dest / Path(*rel.parts[2:])
        dst.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(src, dst)
        copied.append({"file": dst.relative_to(notices_dest).as_posix(), "sha256": entry["sha256"]})
    return copied


def collect_data_notices(notices_dest: Path) -> list[dict]:
    """The data that is compiled in, such as the tables of coordinate systems, with its notices."""
    reviewed = json.loads((ROOT / "third_party/DEPENDENCIES.json").read_text(encoding="utf-8"))
    return [
        {**item, "notices": copy_verified_notices(item["notices"], notices_dest)}
        for item in reviewed["data"]
    ]


def host_target_triple() -> str | None:
    rustc = shutil.which("rustc") or str(Path.home() / ".cargo/bin/rustc")
    try:
        out = run_capture([rustc, "-vV"])
    except Exception:
        return None
    for line in out.splitlines():
        if line.startswith("host:"):
            return line.split(":", 1)[1].strip()
    return None


def collect_verified_rust_notices(
    notices_dest: Path, *, geoparquet: bool = True, target_triple: str | None = None
) -> list[dict]:
    """Verify the Cargo graph of the build against third_party/DEPENDENCIES.json and copy notices."""
    notices_dest.mkdir(parents=True, exist_ok=True)
    cargo = shutil.which("cargo") or str(Path.home() / ".cargo/bin/cargo")
    meta_cmd = [cargo, "metadata", "--locked", *cargo_features(geoparquet), "--format-version=1"]
    triple = re.sub(r"\.\d+\.\d+$", "", target_triple) if target_triple else host_target_triple()
    if triple:
        meta_cmd.extend(["--filter-platform", triple])
    meta = json.loads(run_capture(meta_cmd))
    reviewed = json.loads((ROOT / "third_party/DEPENDENCIES.json").read_text(encoding="utf-8"))
    approved = {
        (p["ecosystem"], p["name"], p["version"]): p for p in reviewed["packages"]
    }

    # Compute reachable runtime package IDs from root node in resolve graph
    nodes_by_id = {n["id"]: n for n in meta["resolve"]["nodes"]}
    root_id = meta["resolve"]["root"]
    reachable: set[str] = set()
    stack = [root_id]
    while stack:
        cur = stack.pop()
        if cur in reachable:
            continue
        reachable.add(cur)
        node = nodes_by_id.get(cur)
        if not node:
            continue
        for dep in node.get("deps", []):
            # Exclude dev-only dependencies from runtime binary notice inventory
            kinds = [dk.get("kind") for dk in dep.get("dep_kinds", [{"kind": None}])]
            if any(k in (None, "build") for k in kinds):
                stack.append(dep["pkg"])

    records: list[dict] = []
    for pkg in sorted(meta["packages"], key=lambda p: (p["name"], p["version"])):
        if pkg["id"] == root_id or pkg["id"] not in reachable:
            continue
        name, version, lic = pkg["name"], pkg["version"], pkg.get("license") or ""
        if name in ("gdal", "gdal-sys"):
            raise RuntimeError(f"A build without GDAL must not resolve {name}")
        or_branches = [b.strip() for b in re.split(r"\s+OR\s+", lic) if b.strip()]
        has_permissive_branch = bool(or_branches) and any(
            not any(copyleft in branch.upper() for copyleft in ("GPL", "LGPL", "AGPL"))
            for branch in or_branches
        )
        if not has_permissive_branch:
            raise RuntimeError(f"Mandatory copyleft license '{lic}' found in {name} {version}")
        rec = approved.get(("Rust", name, version))
        if rec is not None:
            if rec["license_expression"] != lic:
                raise RuntimeError(f"License mismatch for {name} {version}: {lic} != {rec['license_expression']}")
            copied_notices = copy_verified_notices(rec["notices"], notices_dest)
            records.append(
                {
                    "ecosystem": "Rust",
                    "name": name,
                    "version": version,
                    "license_expression": lic,
                    "notices": copied_notices,
                }
            )
        else:
            # Target-specific OS crates on macOS/Windows (not in Linux x86_64 DEPENDENCIES.json)
            # Copy license/notice files directly from the Cargo vendor/registry manifest directory.
            manifest_dir = Path(pkg["manifest_path"]).parent
            copied_notices = []
            candidates = (
                sorted(manifest_dir.glob("LICENSE*"))
                + sorted(manifest_dir.glob("COPYING*"))
                + sorted(manifest_dir.glob("NOTICE*"))
            )
            if name == "zstd-sys" and (manifest_dir / "zstd" / "LICENSE").is_file():
                candidates.append(manifest_dir / "zstd" / "LICENSE")
            for candidate in candidates:
                if candidate.is_file():
                    rel_name = candidate.relative_to(manifest_dir).as_posix().replace("/", "_")
                    dst = notices_dest / "rust" / f"{name}-{version}" / rel_name
                    dst.parent.mkdir(parents=True, exist_ok=True)
                    shutil.copy2(candidate, dst)
                    copied_notices.append(
                        {"file": dst.relative_to(notices_dest).as_posix(), "sha256": sha256_file(dst)}
                    )
            records.append(
                {
                    "ecosystem": "Rust",
                    "name": name,
                    "version": version,
                    "license_expression": lic,
                    "notices": copied_notices,
                }
            )
    return records


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output-dir", type=Path, required=True)
    parser.add_argument(
        "--target-dir",
        type=Path,
        default=None,
        help="Optional Cargo target directory for caching incremental release builds",
    )
    parser.add_argument(
        "--target",
        default=None,
        metavar="TRIPLE",
        help="Linux to build for with cargo-zigbuild, such as x86_64-unknown-linux-gnu.2.17 for "
        "glibc 2.17 or later, or x86_64-unknown-linux-musl (default: this machine)",
    )
    parser.add_argument(
        "--skip-node",
        action="store_true",
        help="Do not make the npm package, which needs npm",
    )
    parser.add_argument(
        "--geoparquet",
        action=argparse.BooleanOptionalAction,
        default=True,
        help="Include GeoParquet 2.0/1.x engine (--features geoparquet; default enabled; pass --no-geoparquet to omit)",
    )
    args = parser.parse_args()
    machine = platform.machine().lower()
    musl = False
    if args.target:
        parts = re.fullmatch(r"(x86_64|aarch64)-unknown-linux-(gnu|musl)(\.\d+\.\d+)?", args.target)
        if not parts or not sys.platform.startswith("linux"):
            parser.error("--target names a Linux to build for on Linux")
        machine, musl = parts[1], parts[2] == "musl"
    elif sys.platform.startswith("linux"):
        rustc = shutil.which("rustc")
        if rustc:
            host_info = run_capture([rustc, "-vV"])
            musl = any(
                line.startswith("host:") and line.strip().endswith("-musl")
                for line in host_info.splitlines()
            )
        else:
            musl = platform.libc_ver()[0] != "glibc"

    if not args.skip_node:
        npm_packages.find_npm()

    output = args.output_dir.resolve()
    output.mkdir(parents=True, exist_ok=True)

    cargo_toml = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
    version = cargo_toml["package"]["version"]
    pep_version = re.sub(
        r"-(alpha|beta|rc)\.(\d+)$",
        lambda m: {"alpha": "a", "beta": "b", "rc": "rc"}[m[1]] + m[2],
        version,
    )
    py_toml = tomllib.loads((ROOT / "bindings/python/pyproject.toml").read_text(encoding="utf-8"))
    if py_toml["project"]["version"] != pep_version:
        raise SystemExit(
            f"Version mismatch: Cargo.toml={version} (PEP 440 {pep_version}) vs pyproject.toml={py_toml['project']['version']}"
        )
    init_text = (ROOT / "bindings/python/skarve/__init__.py").read_text(encoding="utf-8")
    init_match = re.search(r'^__version__\s*=\s*"([^"]+)"', init_text, re.MULTILINE)
    if not init_match or init_match.group(1) != pep_version:
        raise SystemExit(
            f"Version mismatch: Cargo.toml={version} vs skarve/__init__.py={init_match.group(1) if init_match else None}"
        )
    if npm_packages.description()["version"] != version:
        raise SystemExit(
            f"Version mismatch: Cargo.toml={version} vs bindings/node/package.json={npm_packages.description()['version']}"
        )

    cargo_name = "cargo.exe" if sys.platform == "win32" else "cargo"
    cargo = shutil.which("cargo") or str(Path.home() / ".cargo" / "bin" / cargo_name)
    lib_name, bin_name = native_names()

    with tempfile.TemporaryDirectory(prefix="skarve-wheel-build-", ignore_cleanup_errors=True) as tmp_str:
        work = Path(tmp_str)
        cargo_target = args.target_dir.resolve() if args.target_dir else (work / "cargo-target")
        env = os.environ.copy()
        env["CARGO_TARGET_DIR"] = str(cargo_target)
        env.setdefault("CARGO_BUILD_JOBS", "2")
        if "CARGO_ENCODED_RUSTFLAGS" in env:
            flags = [flag for flag in env["CARGO_ENCODED_RUSTFLAGS"].split("\x1f") if flag]
        else:
            flags = shlex.split(env.get("RUSTFLAGS", ""))
        flags.append(f"--remap-path-prefix={ROOT}=skarve")
        if sys.platform == "win32":
            # Windows itself does not have the runtime library of Visual C++.
            flags.append("-Ctarget-feature=+crt-static")
        elif musl:
            # Without this, Rust makes no shared libraries for musl.
            flags.append("-Ctarget-feature=-crt-static")
        env["CARGO_ENCODED_RUSTFLAGS"] = "\x1f".join(flags)
        env.pop("RUSTFLAGS", None)

        features_args = cargo_features(args.geoparquet)
        enabled_features = ["fast-codecs", "geoparquet"] if args.geoparquet else ["fast-codecs"]
        build = ["build"] if args.target is None else ["zigbuild", "--target", args.target]
        subprocess.run(
            [
                cargo,
                *build,
                "--locked",
                "--release",
                "--lib",
                "--bin",
                "skarve",
                *features_args,
                "-j",
                env["CARGO_BUILD_JOBS"],
            ],
            cwd=ROOT,
            env=env,
            check=True,
        )

        folder = "" if args.target is None else re.sub(r"\.\d+\.\d+$", "", args.target)
        built_lib = cargo_target / folder / "release" / lib_name
        built_bin = cargo_target / folder / "release" / bin_name
        if not built_lib.is_file() or not built_bin.is_file():
            raise RuntimeError("Cargo build did not produce the library and CLI binary")

        lib_links = inspect_dynamic_links(built_lib)
        # Programs for musl contain it.
        bin_links = inspect_dynamic_links(built_bin, may_be_static=musl)
        wheel_platform = find_wheel_platform(built_lib, built_bin)

        if not musl and machine == platform.machine().lower():
            ver_out = run_capture([str(built_bin), "--version"]).strip()
            if not ver_out.startswith(f"skarve {version} "):
                raise RuntimeError(f"Unexpected CLI --version output: {ver_out}")

        notices_staging = work / "notices"
        rust_notices = collect_verified_rust_notices(
            notices_staging, geoparquet=args.geoparquet, target_triple=args.target
        )
        notice_manifest = {
            "schema": "skarve_binary_notices_v1",
            "version": version,
            "features": enabled_features,
            "gdal_linked": False,
            "compiled_in": COMPILED_IN,
            "gpl_lgpl_dependencies": 0,
            "library_dynamic_links": lib_links,
            "cli_dynamic_links": bin_links,
            "rust_dependencies": rust_notices,
            "data": collect_data_notices(notices_staging),
        }

        # 1. Build Python universal-ABI platform wheel (`py3-none-<platform>`)
        py_stage = work / "python"
        py_stage.mkdir()
        for fname in ("pyproject.toml", "setup.py", "README.md"):
            shutil.copy2(ROOT / "bindings/python" / fname, py_stage / fname)
        shutil.copytree(
            ROOT / "bindings/python/skarve",
            py_stage / "skarve",
            ignore=shutil.ignore_patterns("__pycache__", "*.pyc", "_native"),
        )
        for fname in ("LICENSE", "NOTICE", "THIRD_PARTY.md"):
            shutil.copy2(ROOT / fname, py_stage / fname)

        native_dir = py_stage / "skarve" / "_native"
        native_dir.mkdir(parents=True, exist_ok=True)
        # The command `skarve` is a part of it.
        shutil.copy2(built_lib, native_dir / lib_name)
        shutil.copytree(notices_staging, native_dir / "notices")
        (native_dir / "THIRD_PARTY_NOTICES.json").write_text(
            json.dumps(notice_manifest, indent=2) + "\n", encoding="utf-8"
        )

        subprocess.run(
            [
                sys.executable,
                "setup.py",
                "bdist_wheel",
                "--dist-dir",
                str(output),
                "--plat-name",
                wheel_platform,
            ],
            cwd=py_stage,
            check=True,
        )

        # 2. Build standalone CLI + C-ABI archive
        plat_os = {"linux": "linux", "darwin": "macos", "win32": "windows"}.get(
            sys.platform, sys.platform
        ) + ("-musl" if musl else "")
        arch = {"amd64": "x86_64", "x86_64": "x86_64", "aarch64": "arm64", "arm64": "arm64"}.get(
            machine, machine
        )
        cli_stem = f"skarve-cli-{version}-{plat_os}-{arch}"
        cli_stage = work / cli_stem
        (cli_stage / "bin").mkdir(parents=True)
        (cli_stage / "lib").mkdir(parents=True)
        shutil.copy2(built_bin, cli_stage / "bin" / bin_name)
        shutil.copy2(built_lib, cli_stage / "lib" / lib_name)
        shutil.copytree(ROOT / "include", cli_stage / "include")
        for fname in ("LICENSE", "NOTICE", "README.md", "THIRD_PARTY.md"):
            shutil.copy2(ROOT / fname, cli_stage / fname)
        shutil.copytree(notices_staging, cli_stage / "notices")
        (cli_stage / "THIRD_PARTY_NOTICES.json").write_text(
            json.dumps(notice_manifest, indent=2) + "\n", encoding="utf-8"
        )

        if sys.platform == "win32":
            cli_archive = output / f"{cli_stem}.zip"
            # Files from Cargo packages can be dated before 1980, which ZIP cannot store.
            with zipfile.ZipFile(
                cli_archive, "w", compression=zipfile.ZIP_DEFLATED, strict_timestamps=False
            ) as zf:
                for item in sorted(cli_stage.rglob("*")):
                    if item.is_file():
                        zf.write(item, item.relative_to(work).as_posix())
        else:
            cli_archive = output / f"{cli_stem}.tar.gz"
            with tarfile.open(cli_archive, "w:gz") as tf:
                tf.add(cli_stage, arcname=cli_stem)

        # 3. Build the npm package with the library, which `@skarve/engine` depends on
        if not args.skip_node:
            processor = {"x86_64": "x64", "amd64": "x64", "aarch64": "arm64"}.get(machine, machine)
            system = f"{sys.platform}-{processor}{'-musl' if musl else ''}"
            node_stage = work / "node"
            node_stage.mkdir()
            npm_packages.write_finished(node_stage, system, built_lib, notices_staging, notice_manifest)
            npm_packages.pack(node_stage, output)

    artifacts = sorted(
        p
        for p in output.iterdir()
        if p.is_file() and p.name not in ("WHEEL_MANIFEST.json", "SHA256SUMS")
    )
    summary = {
        "schema": "skarve_prebuilt_artifacts_v1",
        "version": version,
        "platform": sysconfig.get_platform(),
        "wheel_platform": wheel_platform,
        "features": enabled_features,
        "gdal_linked": False,
        "compiled_in": COMPILED_IN,
        "gpl_lgpl_dependencies": 0,
        "library_dynamic_links": lib_links,
        "artifacts": [
            {"name": p.name, "bytes": p.stat().st_size, "sha256": sha256_file(p)}
            for p in artifacts
        ],
    }
    (output / "WHEEL_MANIFEST.json").write_text(json.dumps(summary, indent=2) + "\n", encoding="utf-8")
    (output / "SHA256SUMS").write_text(
        "".join(f"{a['sha256']}  {a['name']}\n" for a in summary["artifacts"]),
        encoding="utf-8",
    )
    print(json.dumps(summary, indent=2))


if __name__ == "__main__":
    main()
