"""Record the two v0.6.0 HTTP probes with the original public receipt writer."""
import os
from pathlib import Path
import sys

from candidate060 import SHA
import public_record
from public_review import PROBE_STUDIES, RELEASE_HTTP, ALL_PROBES
from evidence import must


def record(work, output):
    must(os.environ["ENGINE_SHA"]==SHA and os.environ["STUDY"] in RELEASE_HTTP,
         "Expected a v0.6.0 HTTP study")
    # The archived writer imports its roster by value. Supply the release extension
    # only in this process and preserve the original diagnostic and comparison sets.
    must(public_record.PROBE_STUDIES==PROBE_STUDIES, "Unexpected probe roster")
    try:
        public_record.PROBE_STUDIES = ALL_PROBES
        public_record.record(work, output, [])
    finally:
        public_record.PROBE_STUDIES = PROBE_STUDIES


if __name__=="__main__":
    work, output = map(Path,sys.argv[1:])
    record(work,output)
