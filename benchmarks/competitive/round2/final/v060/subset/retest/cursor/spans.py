"""Retain the original strided and layout controls, including the approved subprocess."""
import sys
from importlib.util import module_from_spec, spec_from_file_location
from pathlib import Path
from revision import RETEST

spec = spec_from_file_location("trial_spans",RETEST/"spans.py")
tests = module_from_spec(spec)
spec.loader.exec_module(tests)
tests.FILES = FILES = ("revision.py","driver.py","spans.py","../revision.py","../driver.py",
                       "../spans.py","../span_oracle.py")
# The original script uses its filename to start the other binary in isolation.
tests.__file__ = __file__
c, geometry, CASES = tests.c,tests.geometry,tests.CASES

if __name__=="__main__":
    if sys.argv[1]=="--previous":
        print(c.encode(tests.compare(Path(sys.argv[2]),True)))
    else:
        work,dest = map(Path,sys.argv[1:])
        dest.write_text(c.encode(tests.execute(work))+"\n")
