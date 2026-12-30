"""Record the fixed-edge HTTP control separately from the original release's two probes."""
import os
from pathlib import Path
import sys
from unittest.mock import patch


def record(work, output, candidate):
    import public_record
    from public_review import PROBE_STUDIES, RELEASE_HTTP, RETEST_HTTP
    from evidence import must

    must(os.environ["ENGINE_SHA"]==candidate and os.environ["STUDY"] in RETEST_HTTP,
         "Expected the fixed-edge HTTP control")
    must(public_record.PROBE_STUDIES==PROBE_STUDIES and
         set(RETEST_HTTP).isdisjoint(RELEASE_HTTP+PROBE_STUDIES),"Unexpected probe roster")
    with patch.object(public_record,"PROBE_STUDIES",PROBE_STUDIES+RETEST_HTTP):
        public_record.record(work,output,[])


if __name__=="__main__":
    study,work,output = map(Path,sys.argv[1:])
    sys.path.insert(0,str(study))
    from revision import HERE,SHA
    if HERE!=study.resolve():
        raise ValueError("Wrong measurement driver")
    record(work,output,SHA)
