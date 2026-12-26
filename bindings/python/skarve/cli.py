"""The command `skarve`. The library does all of its work, so that a package has only one binary."""
import ctypes
import os
import signal
import sys
import threading

from skarve.engine import EngineError, load_library


def main():
    try:
        run = load_library().re_main
    except EngineError as error:
        raise SystemExit(str(error)) from None
    except AttributeError:
        raise SystemExit("The loaded Skarve native library does not provide the CLI entrypoint `re_main`.") from None
    run.argtypes, run.restype = [ctypes.c_size_t, ctypes.POINTER(ctypes.c_char_p)], ctypes.c_int
    # Python would only notice Ctrl-C when the library is done.
    if (
        threading.current_thread() is threading.main_thread()
        and signal.getsignal(signal.SIGINT) is signal.default_int_handler
    ):
        signal.signal(signal.SIGINT, signal.SIG_DFL)
    try:
        if sys.platform == "win32":
            arguments = [argument.encode("utf-8") for argument in sys.argv[1:]]
        else:
            arguments = [os.fsencode(argument) for argument in sys.argv[1:]]
    except UnicodeEncodeError as error:
        raise SystemExit(f"Error: CLI argument is not valid UTF-8 ({error})") from None
    raise SystemExit(run(len(arguments), (ctypes.c_char_p * len(arguments))(*arguments)))
