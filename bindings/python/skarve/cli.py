"""The command `skarve`. The library does all of its work, so that a package has only one binary."""
import ctypes
import os
import signal
import sys

from skarve.engine import EngineError, load_library


def main():
    try:
        run = load_library().re_main
    except EngineError as error:
        raise SystemExit(str(error)) from None
    run.argtypes, run.restype = [ctypes.c_size_t, ctypes.POINTER(ctypes.c_char_p)], ctypes.c_int
    # Python would only notice Ctrl-C when the library is done.
    signal.signal(signal.SIGINT, signal.SIG_DFL)
    arguments = [os.fsencode(argument) for argument in sys.argv[1:]]
    raise SystemExit(run(len(arguments), (ctypes.c_char_p * len(arguments))(*arguments)))
