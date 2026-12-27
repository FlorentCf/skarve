"""Recheck the public upstream pointers for the dated survey, without installing packages.

Only authoritative project endpoints already listed in the inventory are queried.
A new default-branch commit or tag is a review signal, not a benchmark result.
"""
from __future__ import annotations

import argparse
from datetime import datetime, timezone
import json
from pathlib import Path
import re
import subprocess
from urllib.request import urlopen
from urllib.parse import urlparse

ROOT=Path(__file__).resolve().parent
CATALOG=ROOT/"data/research/catalog.json"
RUST={"controlledburn-rs":"controlledburn","burnscars":"burnscars","exactcover":"exactcover"}


def identify(entry):
    source=urlparse(entry["source_url"])
    if entry["name"]=="SAGA GIS":
        source=urlparse(entry["url"])
    if source.hostname=="github.com" and entry["development"]:
        return "/".join(source.path.strip("/").split("/")[:2])
    return None


def channels(projects):
    result=set()
    for entry in projects:
        service=identify(entry)
        if service:
            result.add(("branch",service))
            result.add(("tags",service))
        if entry["name"] in RUST:
            result.add(("crates",RUST[entry["name"]]))
        if "release_url" not in entry:
            continue
        channel=urlparse(entry["release_url"])
        fields=channel.path.strip("/").split("/")
        if channel.hostname=="pypi.org" and fields[0]=="project":
            result.add(("pypi",fields[1]))
        elif channel.hostname=="github.com":
            result.add(("cran" if fields[0]=="cran" else "tags","/".join(fields[:2])))
        elif channel.hostname=="crates.io" and entry["name"] in RUST and fields[1]==RUST[entry["name"]]:
            continue
        else:
            raise ValueError(f"Unknown distribution channel for {entry['name']}")
    for kind,name in sorted(result):
        if not re.fullmatch(r"[a-zA-Z0-9._-]+(?:/[a-zA-Z0-9._-]+)?",name):
            raise ValueError("Invalid catalog project")
        yield kind,name


def github(name,endpoint,*,raw=False):
    request=f"repos/{name}/{endpoint}"
    cmd=["gh","api",request]
    if raw:
        cmd.extend(["--header","Accept: application/vnd.github.raw+json"])
    data=subprocess.check_output(cmd,timeout=45)
    return data.decode() if raw else json.loads(data)


def lookup(kind,name):
    if kind=="crates":
        with urlopen(f"https://index.crates.io/{name[:2]}/{name[2:4]}/{name}",timeout=30) as f:
            versions=[json.loads(line) for line in f]
        stable=[r for r in versions if not r["yanked"] and re.fullmatch(r"\d+\.\d+\.\d+",r["vers"])]
        latest=max(stable,key=lambda x:tuple(map(int,x["vers"].split("."))))
        return dict(version=latest["vers"],checksum=latest["cksum"],published=latest["pubtime"])
    if kind=="pypi":
        with urlopen(f"https://pypi.org/pypi/{name}/json",timeout=30) as f:
            entry=json.load(f)
        return dict(version=entry["info"]["version"],files=len(entry["urls"]),
                    yanked=entry["info"]["yanked"])
    if kind=="branch":
        item=github(name,"commits?per_page=1")[0]
        return dict(sha=item["sha"],date=item["commit"]["committer"]["date"])
    if kind=="cran":
        data=github(name,"contents/DESCRIPTION",raw=True)
        return dict(version=re.search(r"^Version:[ \t]*(\S+)",data,re.M)[1])
    if kind=="tags":
        # A release tag can sit below many historical or RC-only tag names.
        recent=github(name,"tags?per_page=100")
        releases=github(name,"releases?per_page=20")
        stable=next((x for x in releases if not x["draft"] and not x["prerelease"]),None)
        return dict(tags=[t["name"] for t in recent],latest_public=stable["tag_name"] if stable else None,
                    released_at=stable["published_at"] if stable else None)
    raise ValueError(kind)


def capture(out):
    out.mkdir(exist_ok=True,parents=True)
    for kind,name in channels(json.loads(CATALOG.read_bytes())["projects"]):
        dest=out/(kind+"-"+name.replace("/","__")+".json")
        if dest.exists():
            continue
        entry=lookup(kind,name)
        stamp=datetime.now(timezone.utc).isoformat(timespec="seconds")
        dest.write_text(json.dumps(dict(channel=kind,project=name,accessed=stamp,**entry))+"\n")
        print(kind,name,stamp,flush=True)


def combine(folder):
    expected=list(channels(json.loads(CATALOG.read_bytes())["projects"]))
    data=[json.loads(path.read_bytes()) for path in folder.glob("*.json")]
    data.sort(key=lambda r:(r["channel"],r["project"]))
    if [(r["channel"],r["project"])for r in data]!=expected:
        raise ValueError("Missing or repeated source observation")
    return data


def verify(projects,data,*,compare_builds=True):
    expected=list(channels(projects))
    if [(r["channel"],r["project"])for r in data]!=expected:
        raise ValueError("Unexpected or duplicate current upstream checks")
    for r in data:
        if datetime.fromisoformat(r["accessed"]).tzinfo is None:
            raise ValueError("Provide UTC capture times")
        kind=r["channel"]
        if kind=="branch":
            if not re.fullmatch("[a-f0-9]{40}",r["sha"]):
                raise ValueError("Unpinned default branch")
        elif kind=="tags":
            if not isinstance(r["tags"],list) or len(r["tags"])>100 or not all(
                    isinstance(t,str) and t for t in r["tags"]):
                raise ValueError("Invalid tag listing")
            if bool(r["latest_public"])!=bool(r["released_at"]):
                raise ValueError("Missing or orphaned GitHub release date")
        elif not r["version"]:
            raise ValueError("Missing version")
    if not compare_builds:
        return
    import tomllib
    lock=tomllib.loads((ROOT/"coverage_current/Cargo.lock").read_text())
    for name in RUST.values():
        record,=[r for r in data if r["channel"]=="crates" and r["project"]==name]
        package,=[r for r in lock["package"] if r["name"]==name]
        if not all(record[k]==package[k] for k in ("version","checksum")):
            raise ValueError(f"Different release selected in the newer Rust comparison for {name}")


if __name__=="__main__":
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--scratch",type=Path,required=True)
    p.add_argument("--output",type=Path,required=True)
    a=p.parse_args()
    capture(a.scratch)
    observations=combine(a.scratch)
    verify(json.loads(CATALOG.read_bytes())["projects"],observations,compare_builds=False)
    with a.output.open("x",encoding="utf-8") as f:
        json.dump(observations,f,indent=2)
        f.write("\n")
    print(len(observations),"upstream checks")
