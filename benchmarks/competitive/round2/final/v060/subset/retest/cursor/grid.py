"""Repeat the 24 held-out SKV settings with the same schedule."""
import runpy
from revision import RETEST

if __name__=="__main__":
    runpy.run_path(str(RETEST/"grid.py"),run_name="__main__")
