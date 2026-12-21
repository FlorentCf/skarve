"""Installed entry point; all CLI computation executes the packaged Rust binary."""
import os
from pathlib import Path
import subprocess
import sys
from skarve.engine import EngineError, load_library


def main():
    name = "skarve.exe" if sys.platform == "win32" else "skarve"
    binary = Path(__file__).resolve().parent / "_native" / name
    if not binary.is_file():
        print("Skarve CLI is missing. Reinstall the complete package with native build enabled.", file=sys.stderr)
        raise SystemExit(1)
    try:
        load_library()
    except EngineError as error:
        print(error, file=sys.stderr)
        raise SystemExit(1)
    if sys.platform == "win32":
        raise SystemExit(subprocess.call([str(binary), *sys.argv[1:]]))
    os.execv(str(binary), [str(binary), *sys.argv[1:]])
