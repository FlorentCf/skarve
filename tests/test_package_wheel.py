"""Dependency and numerical checks for prebuilt packages."""
from pathlib import Path
import struct
import sys

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "scripts"))
import check_installed_wheel as installed  # noqa: E402
import package_wheel as package  # noqa: E402


def test_installed_package_must_return_one_complete_row_per_zone():
    rows = [{"min": 1.0, "max": 7.0}, {"min": 2.0, "max": 8.0}]
    installed.compare_rows([{"min": 1, "max": 7 + 1e-10}, rows[1]], rows)
    for wrong in ([], rows[:1], rows + rows[:1], rows[::-1], [{"min": 1}, rows[1]]):
        with pytest.raises(SystemExit):
            installed.compare_rows(wrong, rows)


@pytest.mark.parametrize("value", [True, None, "1", float("nan"), float("inf"), 1.01])
def test_installed_package_must_return_finite_numbers(value):
    with pytest.raises(SystemExit, match="min"):
        installed.compare_rows([{"min": value}], [{"min": 1}])


def windows_binary(imports, delayed=(), text=b""):
    """A minimal 64-bit DLL with an import table, a delay-load table and some text."""
    address, offset = 0x2000, 0x400  # of the only section, in memory and in the file
    names = b"\0".join(name.encode() for name in (*imports, *delayed)) + b"\0"
    body = bytearray(names + text)

    def table(entries, layout):
        start = address + len(body)
        for name in entries:
            body.extend(struct.pack(layout, address + names.index(name.encode())))
        body.extend(bytes(struct.calcsize(layout)))
        return start if entries else 0

    import_table = table(imports, "<12xI4x")
    delay_table = table(delayed, "<4xI24x")
    directories = [0] * 32
    directories[2], directories[26] = import_table, delay_table
    optional = struct.pack("<H106xI32I", 0x20B, 16, *directories)
    section = struct.pack("<8s4I16x", b".rdata", len(body), address, len(body), offset)
    header = b"PE\0\0" + struct.pack("<HH12xHH", 0x8664, 1, len(optional), 0x2022)
    return (b"MZ".ljust(0x3C, b"\0") + struct.pack("<I", 0x40) + header + optional + section).ljust(offset, b"\0") + body


@pytest.fixture
def check(tmp_path, monkeypatch):
    monkeypatch.setattr(sys, "platform", "win32")

    def run(content):
        binary = tmp_path / "raster_engine.dll"
        binary.write_bytes(content)
        return package.inspect_dynamic_links(binary)

    return run


def test_windows_imports_are_read_from_their_tables(check):
    # The name of a result field once looked like a link to libdeflate.
    text = b"libdeflate_context_bound_bytes gdal.dll"
    assert check(windows_binary(["KERNEL32.dll", "ntdll.dll"], ["ws2_32.dll"], text)) == [
        "KERNEL32.dll", "ntdll.dll", "ws2_32.dll",
    ]
    assert check(windows_binary(["KERNEL32.dll"])) == ["KERNEL32.dll"]


@pytest.mark.parametrize("name", ["gdal312.dll", "libdeflate.dll", "PROJ_9.dll", "geos_c.dll"])
def test_a_forbidden_windows_import_is_found(check, name):
    for binary in (windows_binary(["KERNEL32.dll", name]), windows_binary(["KERNEL32.dll"], [name])):
        with pytest.raises(RuntimeError, match=f"unexpectedly linked against '{name}'"):
            check(binary)


def test_an_unreadable_binary_does_not_pass(check):
    with pytest.raises(RuntimeError, match="no linked libraries"):
        check(windows_binary([]))
    for content in (b"", b"MZ", b"\x7fELF".ljust(256, b"\0")):
        with pytest.raises((RuntimeError, struct.error)):
            check(content)


def elf(machine):
    return b"\x7fELF\x02\x01\x01".ljust(18, b"\0") + struct.pack("<H", machine)


def readelf(libraries, versions):
    """What `readelf` prints about a binary."""

    def run(command, **_):
        if "--dynamic" in command:
            return "".join(f" 0x01 (NEEDED)             Shared library: [{name}]\n" for name in libraries)
        return "".join(f"  0x0010:   Name: GLIBC_{version}  Flags: none  Version: 3\n" for version in versions)

    return run


@pytest.fixture
def linux(tmp_path, monkeypatch):
    monkeypatch.setattr(sys, "platform", "linux")

    def run(libraries, versions=(), machines=(62,)):
        monkeypatch.setattr(package, "run_capture", readelf(libraries, versions))
        binaries = [tmp_path / f"binary{number}" for number in range(len(machines))]
        for binary, machine in zip(binaries, machines):
            binary.write_bytes(elf(machine))
            package.inspect_dynamic_links(binary)
        return package.find_wheel_platform(*binaries)

    return run


def test_only_a_program_for_musl_may_be_static(tmp_path, monkeypatch):
    monkeypatch.setattr(package.sys, "platform", "linux")
    monkeypatch.setattr(package, "run_capture", lambda command: "There is no dynamic section in this file.")
    assert package.inspect_dynamic_links(tmp_path / "raster-engine", may_be_static=True) == []
    with pytest.raises(RuntimeError, match="no linked libraries"):
        package.inspect_dynamic_links(tmp_path / "libraster_engine.so")


def test_a_linux_wheel_names_the_glibc_that_its_binaries_need(linux):
    common = ["libgcc_s.so.1", "libm.so.6", "libc.so.6", "ld-linux-x86-64.so.2"]
    assert linux(common, ["2.2.5", "2.34", "2.4"]) == "manylinux_2_34_x86_64"
    assert linux(["libc.so.6", "ld-linux-aarch64.so.1"], ["2.17", "2.28"], [183, 183]) == "manylinux_2_28_aarch64"
    # pip looks for no older version than this.
    assert linux(["libc.so.6", "libpthread.so.0", "libdl.so.2"], ["2.2.5"]) == "manylinux_2_17_x86_64"
    assert linux(["libc.so"]) == linux(["libc.musl-x86_64.so.1"]) == "musllinux_1_2_x86_64"
    with pytest.raises(RuntimeError, match="one kind of processor"):
        linux(["libc.so.6"], ["2.17"], [62, 183])


def test_a_linux_wheel_needs_nothing_that_some_systems_lack(linux):
    with pytest.raises(RuntimeError, match="Not every system has libstdc"):
        linux(["libc.so.6", "libstdc++.so.6"], ["2.17"])
    with pytest.raises(RuntimeError, match="linked against 'libgdal.so.34'"):
        linux(["libc.so.6", "libgdal.so.34"], ["2.17"])


def test_a_windows_wheel_does_not_need_visual_cpp(check):
    for name in ("VCRUNTIME140.dll", "MSVCP140.dll"):
        with pytest.raises(RuntimeError, match=f"Not every system has {name}"):
            check(windows_binary(["KERNEL32.dll", name]))


def test_a_mac_wheel_names_the_oldest_version_of_macos(tmp_path, monkeypatch):
    new = "Load command 9\n      cmd LC_BUILD_VERSION\n  cmdsize 32\n platform 1\n    minos {}\n      sdk 15.2\n"
    old = "Load command 9\n      cmd LC_VERSION_MIN_MACOSX\n  cmdsize 16\n  version {}\n      sdk 15.2\n"
    monkeypatch.setattr(sys, "platform", "darwin")

    def platform(commands, archs="arm64"):
        monkeypatch.setattr(package, "run_capture", lambda command: archs if command[0] == "lipo" else commands)
        return package.find_wheel_platform(tmp_path / "library", tmp_path / "command")

    assert platform(new.format("11.0")) == "macosx_11_0_arm64"
    assert platform(new.format("13.3")) == "macosx_13_0_arm64"
    assert platform(old.format("10.12"), "x86_64\n") == "macosx_10_12_x86_64"
    for commands, archs in [("", "arm64"), (new.format("11.0"), "x86_64 arm64")]:
        with pytest.raises(RuntimeError, match="do not say"):
            platform(commands, archs)


def test_a_mac_wheel_needs_nothing_from_homebrew(monkeypatch, tmp_path):
    monkeypatch.setattr(sys, "platform", "darwin")
    lines = "libraster_engine.dylib:\n\t/build/libraster_engine.dylib (compatibility version 0.0.0)\n"
    lines += "\t/usr/lib/libSystem.B.dylib (compatibility version 1.0.0)\n"
    monkeypatch.setattr(package, "run_capture", lambda command: lines)
    binary = tmp_path / "libraster_engine.dylib"
    assert package.inspect_dynamic_links(binary) == ["/usr/lib/libSystem.B.dylib"]
    lines += "\t/opt/homebrew/opt/llvm/lib/libunwind.1.dylib (compatibility version 1.0.0)\n"
    with pytest.raises(RuntimeError, match="Not every system has /opt/homebrew"):
        package.inspect_dynamic_links(binary)
