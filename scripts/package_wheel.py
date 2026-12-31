#!/usr/bin/env python3
"""Build zero-C-dependency pure-Rust Python wheels, Node prebuilts, and standalone CLI archives.

Builds Skarve with `--no-default-features` and `SKARVE_LIBDEFLATE=0`, producing
100% permissive (Apache-2.0 / MIT / BSD / Unicode-3.0) self-contained binaries
with zero `libgdal`, `libproj`, `libgeos`, `libdeflate`, or GPL/LGPL linkage.
Never uploads to any external registry.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shutil
import struct
import subprocess
import sys
import sysconfig
import tarfile
import tempfile
import tomllib
import zipfile

ROOT = Path(__file__).resolve().parents[1]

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


def native_names() -> tuple[str, str, str]:
    if sys.platform == "win32":
        return "raster_engine.dll", "raster-engine.exe", "skarve.exe"
    if sys.platform == "darwin":
        return "libraster_engine.dylib", "raster-engine", "skarve"
    return "libraster_engine.so", "raster-engine", "skarve"


def parse_pe_imports(raw: bytes) -> list[str]:
    """Parse Windows PE32/PE32+ IMAGE_DIRECTORY_ENTRY_IMPORT DLL names without dumpbin."""
    if len(raw) < 0x40 or raw[:2] != b"MZ":
        raise RuntimeError("Invalid Windows PE header (missing MZ signature)")
    pe_off = struct.unpack_from("<I", raw, 0x3C)[0]
    if pe_off + 24 > len(raw) or raw[pe_off : pe_off + 4] != b"PE\x00\x00":
        raise RuntimeError("Invalid Windows PE header (missing PE\\0\\0 signature)")
    coff_off = pe_off + 4
    _, num_sections, _, _, _, opt_size, _ = struct.unpack_from("<HHIIIHH", raw, coff_off)
    opt_off = coff_off + 20
    magic = struct.unpack_from("<H", raw, opt_off)[0]
    if magic == 0x20B:
        num_rva = struct.unpack_from("<I", raw, opt_off + 108)[0]
        dd_off = opt_off + 112
    elif magic == 0x10B:
        num_rva = struct.unpack_from("<I", raw, opt_off + 92)[0]
        dd_off = opt_off + 96
    else:
        raise RuntimeError(f"Unsupported PE optional header magic: 0x{magic:x}")

    sec_off = opt_off + opt_size
    sections: list[tuple[int, int, int, int]] = []
    for idx in range(num_sections):
        base = sec_off + idx * 40
        vsize, vrva, raw_size, raw_ptr = struct.unpack_from("<IIII", raw, base + 8)
        sections.append((vrva, max(vsize, raw_size), raw_size, raw_ptr))

    def rva_to_off(rva: int) -> int | None:
        for vrva, span, raw_size, raw_ptr in sections:
            if vrva <= rva < vrva + span:
                delta = rva - vrva
                return (raw_ptr + delta) if delta < raw_size else None
        return None

    if num_rva < 2:
        return []
    imp_rva, _ = struct.unpack_from("<II", raw, dd_off + 8)
    if imp_rva == 0:
        return []
    desc_off = rva_to_off(imp_rva)
    if desc_off is None:
        return []

    dlls: list[str] = []
    while desc_off + 20 <= len(raw):
        orig_thunk, _, _, name_rva, first_thunk = struct.unpack_from("<IIIII", raw, desc_off)
        if (orig_thunk | name_rva | first_thunk) == 0:
            break
        name_off = rva_to_off(name_rva)
        if name_off is not None and name_off < len(raw):
            end = raw.find(b"\x00", name_off)
            if end != -1:
                dlls.append(raw[name_off:end].decode("ascii", errors="replace"))
        desc_off += 20
    return dlls


def inspect_dynamic_links(binary: Path) -> list[str]:
    """Return linked shared-library names and assert zero GDAL/PROJ/GEOS/libdeflate linkage."""
    linked: list[str] = []
    if sys.platform.startswith("linux"):
        out = run_capture(["ldd", str(binary)])
        for line in out.splitlines():
            if "not found" in line:
                raise RuntimeError(f"Missing dynamic library in {binary.name}: {line.strip()}")
            m = re.search(r"^\s*(\S+)", line)
            if m:
                linked.append(m.group(1))
    elif sys.platform == "darwin":
        out = run_capture(["otool", "-L", str(binary)])
        for line in out.splitlines()[1:]:
            part = line.strip().split(" (", 1)[0].strip()
            if part and Path(part).name != binary.name:
                linked.append(part)
    elif sys.platform == "win32":
        dumpbin = shutil.which("dumpbin")
        if dumpbin:
            out = run_capture([dumpbin, "/dependents", str(binary)])
            for line in out.splitlines():
                s = line.strip()
                if s.lower().endswith(".dll"):
                    linked.append(s)
        else:
            linked.extend(parse_pe_imports(binary.read_bytes()))

    for entry in linked:
        lower = Path(entry).name.lower()
        for forbidden in FORBIDDEN_LINK_PATTERNS:
            if forbidden in lower:
                raise RuntimeError(
                    f"Pure-Rust binary {binary.name} unexpectedly linked against '{entry}' (matched '{forbidden}')"
                )
    return linked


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


def collect_verified_rust_notices(notices_dest: Path, *, geoparquet: bool = True) -> list[dict]:
    """Verify `--no-default-features` Cargo graph against third_party/DEPENDENCIES.json and copy notices."""
    notices_dest.mkdir(parents=True, exist_ok=True)
    cargo = shutil.which("cargo") or str(Path.home() / ".cargo/bin/cargo")
    meta_cmd = [cargo, "metadata", "--locked", "--no-default-features", "--format-version=1"]
    triple = host_target_triple()
    if triple:
        meta_cmd.extend(["--filter-platform", triple])
    if geoparquet:
        meta_cmd.extend(["--features", "geoparquet"])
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
            raise RuntimeError(f"Pure-Rust --no-default-features graph must not resolve {name}")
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
            copied_notices = []
            for entry in rec["notices"]:
                rel = Path(entry["path"])
                src = ROOT / rel
                if not src.is_file() or sha256_file(src) != entry["sha256"]:
                    raise RuntimeError(f"Missing or modified notice file: {rel}")
                dst = notices_dest / Path(*rel.parts[2:])
                dst.parent.mkdir(parents=True, exist_ok=True)
                shutil.copy2(src, dst)
                copied_notices.append(
                    {"file": dst.relative_to(notices_dest).as_posix(), "sha256": entry["sha256"]}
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
        else:
            # Target-specific OS crates (e.g. windows-sys on Windows, core-foundation on macOS):
            # copy license/notice files directly from the Cargo registry manifest directory.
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
        "--skip-node",
        action="store_true",
        help="Skip building the prebuilt Node.js tarball",
    )
    parser.add_argument(
        "--geoparquet",
        action=argparse.BooleanOptionalAction,
        default=True,
        help="Include GeoParquet 2.0/1.x engine (--features geoparquet; default enabled; pass --no-geoparquet for minimal core)",
    )
    args = parser.parse_args()

    output = args.output_dir.resolve()
    output.mkdir(parents=True, exist_ok=True)

    cargo_toml = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
    version = cargo_toml["package"]["version"]
    py_toml = tomllib.loads((ROOT / "bindings/python/pyproject.toml").read_text(encoding="utf-8"))
    if py_toml["project"]["version"] != version:
        raise SystemExit(
            f"Version mismatch: Cargo.toml={version} vs pyproject.toml={py_toml['project']['version']}"
        )

    cargo = shutil.which("cargo") or str(Path.home() / ".cargo/bin/cargo")
    lib_name, built_bin_name, cli_name = native_names()

    with tempfile.TemporaryDirectory(prefix="skarve-wheel-build-", ignore_cleanup_errors=True) as tmp_str:
        work = Path(tmp_str)
        cargo_target = args.target_dir.resolve() if args.target_dir else (work / "cargo-target")
        env = os.environ.copy()
        env["CARGO_TARGET_DIR"] = str(cargo_target)
        env["SKARVE_LIBDEFLATE"] = "0"
        env.setdefault("CARGO_BUILD_JOBS", "2")
        remap = f"--remap-path-prefix={ROOT}=skarve"
        env["RUSTFLAGS"] = f"{env.get('RUSTFLAGS', '')} {remap}".strip()

        build_cmd = [
            cargo,
            "build",
            "--locked",
            "--release",
            "--no-default-features",
            "-j",
            env["CARGO_BUILD_JOBS"],
        ]
        if args.geoparquet:
            build_cmd.extend(["--features", "geoparquet"])
        subprocess.run(build_cmd, cwd=ROOT, env=env, check=True)

        built_lib = cargo_target / "release" / lib_name
        built_bin = cargo_target / "release" / built_bin_name
        if not built_lib.is_file() or not built_bin.is_file():
            raise RuntimeError("Cargo build did not produce pure-Rust library and CLI binary")

        lib_links = inspect_dynamic_links(built_lib)
        bin_links = inspect_dynamic_links(built_bin)

        ver_out = run_capture([str(built_bin), "--version"]).strip()
        if not ver_out.startswith(f"skarve {version} "):
            raise RuntimeError(f"Unexpected CLI --version output: {ver_out}")

        notices_staging = work / "notices"
        rust_notices = collect_verified_rust_notices(notices_staging, geoparquet=args.geoparquet)
        notice_manifest = {
            "schema": "skarve_pure_rust_binary_notices_v1",
            "version": version,
            "features": ["geoparquet"] if args.geoparquet else [],
            "gdal_linked": False,
            "libdeflate_linked": False,
            "gpl_lgpl_dependencies": 0,
            "library_dynamic_links": lib_links,
            "cli_dynamic_links": bin_links,
            "rust_dependencies": rust_notices,
        }

        # 1. Build Python universal-ABI platform wheel (`py3-none-<platform>`)
        py_stage = work / "python"
        py_stage.mkdir()
        for fname in ("pyproject.toml", "setup.py"):
            shutil.copy2(ROOT / "bindings/python" / fname, py_stage / fname)
        shutil.copytree(
            ROOT / "bindings/python/skarve",
            py_stage / "skarve",
            ignore=shutil.ignore_patterns("__pycache__", "*.pyc", "_native"),
        )
        for fname in ("LICENSE", "NOTICE", "README.md", "THIRD_PARTY.md"):
            shutil.copy2(ROOT / fname, py_stage / fname)

        native_dir = py_stage / "skarve" / "_native"
        native_dir.mkdir(parents=True, exist_ok=True)
        shutil.copy2(built_lib, native_dir / lib_name)
        shutil.copy2(built_bin, native_dir / cli_name)
        shutil.copytree(notices_staging, native_dir / "notices")
        (native_dir / "THIRD_PARTY_NOTICES.json").write_text(
            json.dumps(notice_manifest, indent=2) + "\n", encoding="utf-8"
        )

        subprocess.run(
            [sys.executable, "setup.py", "bdist_wheel", "--dist-dir", str(output)],
            cwd=py_stage,
            check=True,
        )

        # 2. Build standalone CLI + C-ABI archive
        plat_os = {"linux": "linux", "darwin": "macos", "win32": "windows"}.get(
            sys.platform, sys.platform
        )
        machine = platform.machine().lower()
        arch = {"amd64": "x86_64", "x86_64": "x86_64", "aarch64": "arm64", "arm64": "arm64"}.get(
            machine, machine
        )
        cli_stem = f"skarve-cli-{version}-{plat_os}-{arch}"
        cli_stage = work / cli_stem
        (cli_stage / "bin").mkdir(parents=True)
        (cli_stage / "lib").mkdir(parents=True)
        shutil.copy2(built_bin, cli_stage / "bin" / cli_name)
        shutil.copy2(built_bin, cli_stage / "bin" / built_bin_name)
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
            with zipfile.ZipFile(
                cli_archive,
                "w",
                compression=zipfile.ZIP_DEFLATED,
                strict_timestamps=False,
            ) as zf:
                for item in sorted(cli_stage.rglob("*")):
                    if item.is_file():
                        zf.write(item, item.relative_to(work).as_posix())
        else:
            cli_archive = output / f"{cli_stem}.tar.gz"
            with tarfile.open(cli_archive, "w:gz") as tf:
                tf.add(cli_stage, arcname=cli_stem)

        # 3. Optional prebuilt Node.js tarball
        npm = shutil.which("npm.cmd" if sys.platform == "win32" else "npm") or shutil.which("npm")
        if not args.skip_node and npm:
            node_stage = work / "node"
            node_stage.mkdir()
            for fname in ("index.mjs", "bulk.mjs", "index.d.ts", "README.md", "install.mjs"):
                shutil.copy2(ROOT / "bindings/node" / fname, node_stage / fname)
            for fname in ("LICENSE", "NOTICE", "THIRD_PARTY.md"):
                shutil.copy2(ROOT / fname, node_stage / fname)
            node_plat = {"linux": "linux", "darwin": "darwin", "win32": "win32"}.get(
                sys.platform, sys.platform
            )
            node_arch = {"x86_64": "x64", "amd64": "x64", "arm64": "arm64", "aarch64": "arm64"}.get(
                machine, machine
            )
            node_native = node_stage / "native" / f"{node_plat}-{node_arch}"
            node_native.mkdir(parents=True)
            shutil.copy2(built_lib, node_native / lib_name)
            shutil.copytree(notices_staging, node_stage / "notices")
            (node_stage / "THIRD_PARTY_NOTICES.json").write_text(
                json.dumps(notice_manifest, indent=2) + "\n", encoding="utf-8"
            )
            node_pkg = json.loads((ROOT / "bindings/node/package.json").read_text(encoding="utf-8"))
            node_pkg["private"] = False
            node_pkg.pop("bundledDependencies", None)
            node_pkg["os"] = [node_plat]
            node_pkg["cpu"] = [node_arch]
            node_pkg["files"] = [
                "index.mjs",
                "bulk.mjs",
                "index.d.ts",
                "install.mjs",
                "native",
                "notices",
                "THIRD_PARTY_NOTICES.json",
                "README.md",
                "LICENSE",
                "NOTICE",
                "THIRD_PARTY.md",
            ]
            (node_stage / "package.json").write_text(
                json.dumps(node_pkg, indent=2) + "\n", encoding="utf-8"
            )
            pack_dir = work / "npm-pack"
            pack_dir.mkdir()
            subprocess.run(
                [npm, "pack", "--ignore-scripts", "--pack-destination", str(pack_dir)],
                cwd=node_stage,
                check=True,
            )
            packed = list(pack_dir.glob("*.tgz"))
            if len(packed) == 1:
                shutil.copy2(
                    packed[0],
                    output / f"skarve-engine-prebuilt-{version}-{node_plat}-{node_arch}.tgz",
                )

    artifacts = sorted(
        p
        for p in output.iterdir()
        if p.is_file() and p.name not in ("WHEEL_MANIFEST.json", "SHA256SUMS")
    )
    summary = {
        "schema": "skarve_prebuilt_artifacts_v1",
        "version": version,
        "platform": sysconfig.get_platform(),
        "features": ["geoparquet"] if args.geoparquet else [],
        "gdal_linked": False,
        "libdeflate_linked": False,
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
