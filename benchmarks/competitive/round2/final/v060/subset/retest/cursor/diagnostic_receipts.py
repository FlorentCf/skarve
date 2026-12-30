"""Replay both supplementary runs, preserving the failed CLI identity check."""
from hashlib import sha256
from unittest.mock import patch

from revision import HERE, SHA, BASE
import cursor_receipts as archive
from gates import must, read_json, rec
from receipts import git, PREFIX, WORKFLOW
import stability_retest as parent
from paired import layout
import diagnostic060


# The two CLI hashes were both present before the first timing dispatch.
FIRST = (52810908784, 52813402105)
EXTRA = {"a": (52813637140, 52815865419), "b": (52813648151, 52815544511)}
LIBRARY = "30b936bceb849b9bf081b7ac4d2579798b296f59058c167e5c2ab3f54c23f936"
PREVIOUS = "82106c4db3d661e5976d4e97fc181a730e388a65da7cb6604d1a4509baff2618"
SCREEN_CLI = "33128d0150abc1ccf064400ef778505ee3e2771b4abc800034fc91fc9b005296"
EXTRA_CLI = "5c738aa5040d5be9201e9948520dead51a2d7e284cf1ada77969e9e4abc7f743"


def check_binaries(meta, raw, expected_cli):
    must(meta["candidate"]==raw["sha"]==SHA and raw["base"]==BASE and
         raw["binaries"]=={SHA:LIBRARY, BASE:PREVIOUS} and
         meta["binaries"]=={"libraster_engine.so":LIBRARY, "previous.so":PREVIOUS, "skarve":expected_cli},
         "Unrecognized binary identity")
    must(len(raw["trials"])==11904 and
         all(r["mapped"]==(BASE if r["engine"].startswith("rc-") else SHA) for r in raw["trials"]),
         "Wrong live reader mapping")


def validate(variant, panel, original):
    """Report the actual CLI on each worker without substituting the initial receipt."""
    tag = "layout-"+panel
    folder = HERE/"stability"/variant/tag
    must(panel=="unseen" and (original["source"],original["review"])==FIRST and
         (original["library"],original["previous"],original["cli"])==(LIBRARY,PREVIOUS,SCREEN_CLI),
         "Unexpected initial record")
    must({p.name for p in folder.iterdir()}=={"source.json","review.json","receipt.json","probes.json"} and
         all(p.is_file() and not p.is_symlink() for p in folder.iterdir()),"Missing study files")
    main, review = [read_json(folder/(k+".json")) for k in ("source","review")]
    must((main["id"],review["id"])==EXTRA[variant],"Different diagnostic worker")
    first = HERE/"public"/tag
    baseline, raw = [read_json(p/"probes.json") for p in (first,folder)]
    primary = read_json(first/"receipt.json")
    check_binaries(primary,baseline,SCREEN_CLI)
    with patch.object(rec,"PUBLIC",folder.parent):
        meta = rec.validated(tag)
        check_binaries(meta,raw,EXTRA_CLI)
        data = layout.panel_score(panel)
        readers,_ = diagnostic060.describe(panel,data["builds"])
    must(all(baseline[k]==raw[k] for k in ("panel","seed","files","release_files","dimensions")) and
         all(primary[k]==meta[k] for k in ("python","rust","registration","holdout","cpu_ids","study")),
         "Inconsistent readers or schedule")
    driver = meta["driver"]
    must(git("show",archive.CHECKS+":"+archive.PATH+"STABILITY.md")== (HERE/"STABILITY.md").read_bytes(),
         "Registration changed")
    for item in (main,review):
        head = item["head_sha"]
        git("merge-base","--is-ancestor",archive.CHECKS,head)
        git("merge-base","--is-ancestor",head,"HEAD")
        must(item["head_branch"]=="codex/competitive-evaluation" and item["conclusion"]=="success" and
             item["path"]==WORKFLOW and item["run_attempt"]==1 and
             git("show",head+":"+WORKFLOW)==git("show",archive.PROTOCOL+":"+WORKFLOW),"Unexpected workflow")
    for name in ("public_study.sh","public_review.py","v06/pairs.py","run.py","band_probe.py","band_worker.py"):
        current = git("show",driver+":"+PREFIX+name)
        must(current==git("show",archive.PROTOCOL+":"+PREFIX+name),"Different reader driver")
        if name.endswith(".py") and name!="public_review.py":
            key = "pairs.py" if name.startswith("v06/") else "../"+name
            must(sha256(current).hexdigest()==raw["files"][key],"Incorrect reader source")
    must(main["head_sha"]==driver and data["source"]==main["id"] and
         original["checked"]<main["created_at"] and main["updated_at"]<=review["created_at"],
         "Wrong study or order")
    job = dict(study=tag,variant=variant,folder=str(folder.relative_to(HERE)),source=main["id"],
               review=review["id"],driver=driver,reader=review["head_sha"],cpu=meta["cpu_model"],
               library=LIBRARY,previous=PREVIOUS,cli=meta["binaries"]["skarve"],initial_cli=SCREEN_CLI,
               same_cli=False,same_libraries=True,
               start=main["created_at"],end=main["updated_at"],checked=review["updated_at"],
               artifact=main["artifacts"][0]["digest"],receipt=sha256((folder/"receipt.json").read_bytes()).hexdigest())
    return job,data,readers


def score(jobs, cells, direct, readers):
    """Keep the original validation failure and rebuild the descriptive rows separately."""
    earlier = {r["cli"] for r in jobs if r["study"] in ("probes","partitions")}
    must(earlier=={SCREEN_CLI,EXTRA_CLI},"CLI missing from pre-timing studies")
    original, = [r for r in jobs if r["study"]=="layout-unseen"]
    with patch.multiple(parent,PLAN=archive.CHECKS,PROTOCOL=archive.PROTOCOL,PATH=archive.PATH):
        for variant in EXTRA:
            try:
                parent.validate(variant,"unseen",original)
            except ValueError as exc:
                if str(exc)!="Wrong binary, study or order":
                    raise
            else:
                raise ValueError("The archived CLI mismatch was lost")
    with patch.object(parent,"validate",validate):
        summary,extra,observations = parent.score(jobs,cells,direct,readers)
    must(len(extra)==2 and all(r["same_libraries"] and not r["same_cli"] for r in extra),
         "Unreported companion binary difference")
    summary.update(cli_mismatches=len(extra), identical_reader_libraries=True)
    return summary,extra,observations
