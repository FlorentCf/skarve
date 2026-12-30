"""Run the original launch schedule using the pre-published selections for this candidate."""
import os
from pathlib import Path
import shutil
import sys
import tempfile

from candidate516 import HERE, OLD, SHA
import replicate060 as repeat

if __name__=="__main__":
    work,dest = map(Path,sys.argv[1:])
    tag = os.environ["STUDY"]
    extra = tag in ("fresh-stores-a","fresh-stores-b")
    folder = HERE/"stores" if extra else HERE
    if extra:
        os.environ["STUDY"] = "fresh-belgium"
    panel = os.environ["STUDY"].removeprefix("fresh-")
    if panel not in repeat.d.BANDS or os.environ["ENGINE_SHA"]!=SHA:
        raise ValueError("Unexpected follow-up")
    with tempfile.TemporaryDirectory(dir=work) as tmp:
        # The original driver hashes itself and its inputs in a single directory.
        repeat.HERE = Path(tmp)
        for directory,name in [(OLD,"replicate060.py"),(folder,"signals-"+panel+".json")]:
            shutil.copyfile(directory/name,repeat.HERE/name)
        result = repeat.execute(work)
        dest.write_text(repeat.c.encode(result)+"\n")
