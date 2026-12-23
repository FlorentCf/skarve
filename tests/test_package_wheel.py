"""The check that a prebuilt binary links no GDAL, PROJ, GEOS or libdeflate."""
import importlib.util
from pathlib import Path
import struct
import sys

import pytest

SCRIPT = Path(__file__).resolve().parents[1] / "scripts/package_wheel.py"
spec = importlib.util.spec_from_file_location("package_wheel_under_test", SCRIPT)
package = importlib.util.module_from_spec(spec)
spec.loader.exec_module(package)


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
