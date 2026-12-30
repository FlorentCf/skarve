"""Regression checks for the offset-only review and the new safety evidence."""
import unittest
from unittest.mock import patch

from revision import BASE,HERE,PARENT,RETEST,SHA
import cursor_pairs as pairs
import cursor_replay as replay
import cursor_receipts as receipts
import source_cursor
from gates import rec,read_json
from paired import key


class Cursor(unittest.TestCase):
    def test_bindings(self):
        self.assertEqual((rec.PUBLIC,rec.SHA),(HERE/"public",SHA))
        self.assertEqual(receipts.p.SHA,SHA)
        self.assertEqual(pairs.paired.selection,pairs.selection)
        self.assertEqual(read_json(RETEST/"summary.json")["candidate"],PARENT)
        self.assertEqual(read_json(RETEST/"summary.json")["baseline"],BASE)
        self.assertEqual(replay.tables.CURRENT,SHA[:7])

    def test_pointer_arithmetic(self):
        source=source_cursor.review()
        self.assertEqual((source["advances_removed"],source["read_sites"]),(6,15))
        self.assertEqual(source["spans"],(37+128+384+647)*(5+7))
        self.assertEqual(source["samples"],sum(n*(n+1)//2 for n in (37,128,384,647))*12)
        self.assertEqual(source["old_offsets_beyond_one_past"],(37+128+384+647)*(4+6))
        self.assertEqual(source["status"],"resolved")

    def test_outdated_source_does_not_count(self):
        git=source_cursor.git
        def previous(*args):
            if args[0]=="show" and args[1].startswith(SHA+":"):
                return git(args[0],args[1].replace(SHA,PARENT))
            return git(*args)
        with patch.object(source_cursor,"git",previous),self.assertRaises(ValueError):
            source_cursor.review()

    def test_supplemental_rule(self):
        def row(target,ref,outcome="loss"):
            return dict(target=target,reference=ref,result=outcome)
        self.assertTrue(replay.first_failure(row("band256","rc-skv")))
        self.assertTrue(replay.first_failure(row("delta128","delta128")))
        self.assertFalse(replay.first_failure(row("delta128","delta128","inconclusive")))
        self.assertFalse(replay.first_failure(row("delta128","delta256")))
        self.assertFalse(replay.first_failure(row("delta128","rc-skv")))

    def test_release_repeats(self):
        previous=set()
        actual=set()
        for panel in ("belgium","known","unseen"):
            file=f"signals-{panel}.json"
            previous.update(key(r) for r in read_json(RETEST/file))
            current=read_json(HERE/file)
            actual.update(key(r) for r in current)
            self.assertEqual(sum(r["reference"].startswith("rc-") for r in current),48)
        self.assertEqual(len(previous),178)
        self.assertTrue(previous<=actual)
        self.assertIn(("byte","spread",1,"default","band256"),actual)
        self.assertTrue({key(r) for r in pairs.targets()}<=actual)

    def test_reader_identity(self):
        import diagnostic_receipts as diag
        folder = HERE/"stability"/"a"/"layout-unseen"
        meta = read_json(folder/"receipt.json")
        raw = read_json(folder/"probes.json")
        diag.check_binaries(meta,raw,diag.EXTRA_CLI)
        # A substituted original CLI, an incorrect reference and a changed mapping must each fail.
        with self.assertRaisesRegex(ValueError,"binary identity"):
            diag.check_binaries(meta,raw,diag.SCREEN_CLI)
        wrong = dict(meta,binaries={**meta["binaries"],"previous.so":diag.LIBRARY})
        with self.assertRaisesRegex(ValueError,"binary identity"):
            diag.check_binaries(wrong,raw,diag.EXTRA_CLI)
        raw["trials"][-1]["mapped"] = "unverified"
        with self.assertRaisesRegex(ValueError,"live reader mapping"):
            diag.check_binaries(meta,raw,diag.EXTRA_CLI)

    def test_trial_history(self):
        import reader_pairs
        points,_ = reader_pairs.study(RETEST)
        self.assertEqual(len(points),204)
        self.assertEqual([sum(p["over_5"] for p in points if p["worker"]==worker)
                          for worker in ("first","a","b","fresh")],[48,1,0,0])

    def test_cancellation_record_is_required(self):
        original=receipts.read_json
        def omit(file):
            rows=original(file)
            if file.name=="ci-attempts.json":
                return [a for a in rows if a["run_attempt"]!=1 or a["id"]!=receipts.RUNS[0]]
            return rows
        with patch.object(receipts,"read_json",omit),self.assertRaisesRegex(ValueError,"Wrong CI attempts"):
            receipts.platform()


if __name__=="__main__":
    unittest.main()
