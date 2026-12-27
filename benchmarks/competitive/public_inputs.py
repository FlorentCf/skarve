"""Retry only network failures before generating the original holdout on a fresh VM."""
from __future__ import annotations

import http.client
from pathlib import Path
import sys
import time
import urllib.error


def download(acquire,folder):
    for attempt in range(4):
        try:
            return acquire(folder)
        except (urllib.error.URLError, ConnectionError, TimeoutError, http.client.IncompleteRead) as error:
            status=getattr(error,"code",None)
            if attempt==3 or (status is not None and status<500 and status not in (403,408,429)):
                raise
            print(f"::warning title=Input transfer::Retry {attempt+1} after {type(error).__name__} {status or ''}",
                  flush=True)
            time.sleep(3*2**attempt)


if __name__=="__main__":
    from prepare import acquire
    download(acquire,Path(sys.argv[1]))
