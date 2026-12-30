"""Repeat all 24 Direct settings from the held-out grid on a separate worker."""
import os
from pathlib import Path
import shutil
import sys
import tempfile

from candidate516 import HERE, OLD, SHA
import replicate060 as repeat

if __name__=="__main__":
    work,dest = map(Path,sys.argv[1:])
    if os.environ["STUDY"] not in ("fresh-direct-a","fresh-direct-b") or os.environ["ENGINE_SHA"]!=SHA:
        raise ValueError("Unexpected Direct study")
    os.environ["STUDY"] = "fresh-unseen"
    with tempfile.TemporaryDirectory(dir=work) as tmp:
        repeat.HERE = Path(tmp)
        for directory,name in [(OLD,"replicate060.py"),(HERE/"direct","signals-unseen.json")]:
            shutil.copyfile(directory/name,repeat.HERE/name)
        result = repeat.execute(work)
        dest.write_text(repeat.c.encode(result)+"\n")
