from __future__ import annotations

from copy import deepcopy
from unittest import TestCase
from unittest.mock import patch

from agreement import ROOT
from evidence import expected_order, read_json
from public_calls import COUNT, MAX_PAGES, RANGE, attach, check_rows, enrich, pages, read


class TrialEvidence(TestCase):
    def setUp(self):
        self.meta=dict(cases=["three","drive"],cpus=[4,1],engines=["skarve","exact-feature","cogzilla"],
                       boundary="warm-files",stage="secondary",pairs=COUNT-1)
        self.rows=[]
        self.cells=[]
        for case in self.meta["cases"]:
            for n in self.meta["cpus"]:
                for rep in RANGE:
                    for i,k in enumerate(expected_order(self.meta,case,n,rep)):
                        ok=k!="cogzilla"
                        record=dict(workload=case,cpus=n,engine=k,order=i,rep=rep,ok=ok,stage="secondary",
                                    planned=COUNT-1,boundary="warm-files")
                        if ok:
                            record.update(status="ok",time_ms=rep+1+1e-8,cpu_ms=2.,rss_mib=512.+rep,
                                          logical_read=17,physical_read=0,check=dict(valid=True,max_scaled=1e-15))
                        else:
                            record.update(status="unavailable" if rep else "failed",error="private detail")
                        self.rows.append(record)
                        if rep==0:
                            self.cells.append(dict(case=case,cpus=n,engine=k,eligible=ok,completed=13 if ok else 0,
                                                   max_scaled=1e-15,planned=13,ms=8.,cpu_ms=2.,rss_mib=525.))
        self.digest="a"*64
        self.source=42

    def emit(self):
        return pages(self.meta,self.rows,self.digest,self.source)

    def test_roundtrip(self):
        with patch("public_calls.LIMIT",700):
            notes=self.emit()
        self.assertTrue(1<len(notes)<=MAX_PAGES)
        self.assertNotIn("private detail",str(notes))
        records=read(list(reversed(notes)),self.source,self.digest)
        self.assertEqual(len(records),len(self.rows))
        self.assertEqual(records["three",4,"skarve",1]["physical_read"],0)
        self.assertIsNone(records["three",4,"cogzilla",1]["physical_read"])
        self.assertEqual(records["drive",1,"cogzilla",0]["status"],"failed")
        self.assertEqual(records["drive",1,"cogzilla",1]["status"],"unavailable")
        check_rows(records,dict(cells=self.cells))
        for bad in (notes[:-1],notes+notes[:1],[]):
            self.assertRaises(ValueError,read,bad,self.source,self.digest)
        self.assertRaises(ValueError,read,notes,43,self.digest)
        self.assertRaises(ValueError,read,notes,self.source,"b"*64)
        self.cells[0]["completed"]=11
        self.assertRaises(ValueError,check_rows,records,dict(cells=self.cells))

    def test_reject_bad_counter_and_wrong_attempt(self):
        old=deepcopy(self.rows)
        for change in (dict(status="mistyped"),dict(order=4),dict(rep=1),dict(logical_read=-42),
                       dict(physical_read=float("inf")),dict(cpu_ms="private"),dict(boundary="other")):
            self.rows=deepcopy(old)
            self.rows[0].update(change)
            self.assertRaises(ValueError,self.emit)
        self.rows=old[1:]
        self.assertRaises(ValueError,self.emit)

    def test_disagreeing_tables(self):
        results=read(self.emit(),self.source,self.digest)
        for field in ("ms","max_scaled","cpu_ms","rss_mib"):
            changed=deepcopy(self.cells)
            next(c for c in changed if c["eligible"])[field]=55
            self.assertRaises(ValueError,check_rows,results,dict(cells=changed))

    def test_digest_link_and_per_round_cross_check_on_two_archives(self):
        from replications import FULL, PRELIMINARY, load
        path=ROOT/"data/actions/52031812548.json"
        source=read_json(path)
        audit=read_json(ROOT/"data/actions/52052565279.json")
        reports=load(path,PRELIMINARY,FULL)
        reports.reverse()
        recovered=list(attach(source,audit,reports))
        self.assertEqual(len(recovered),2*2*9*10*14)
        self.assertEqual(sum(r["status"]=="failed" for r in recovered),4)
        self.assertEqual(sum(r["status"]=="unavailable" for r in recovered),52)
        enrich(source,audit,reports)
        self.assertTrue(any(c.get("logical_read",0)>0 for c in reports[0]["cells"]))
        self.assertRaises(ValueError,list,attach(source,dict(audit,jobs=[audit["jobs"][0]]*2),reports))
        altered=deepcopy(source)
        note=next(n for n in altered["jobs"][0]["notices"] if n["title"].startswith("Holdout replication"))
        lines=note["message"].splitlines()
        measured=next(i for i in range(1,len(lines)) if "excluded" not in lines[i])
        lines[measured]=lines[measured].rsplit(" ",1)[0]+" 299999"
        note["message"]="\n".join(lines)
        self.assertRaises(ValueError,list,attach(altered,audit,reports))
