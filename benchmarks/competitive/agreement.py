"""Normalize units and reject malformed or inaccurate results before comparisons."""
import json
import hashlib
import math
from pathlib import Path
from numbers import Real

ROOT = Path(__file__).resolve().parent
REG = json.loads((ROOT / "registration.json").read_text())
MANIFEST = json.loads((ROOT / "holdout.json").read_text())
CASES = MANIFEST["workloads"]
FIELDS = {"sum": ["sum"], "standard5": ["sum", "count", "mean", "min", "max"],
          "range": ["count", "min", "max"], "median": ["median"]}


def fields(name):
    job = CASES[name]
    return FIELDS[job["stats"]] * MANIFEST["rasters"][job["raster"]]["bands"]


def finite_number(x):
    try:
        return not isinstance(x, bool) and isinstance(x, Real) and math.isfinite(x)
    except OverflowError:
        return False


class Check:
    """Reference rows in input order. Reorder only by a real, unique ID."""

    def __init__(self, path, columns):
        rows = json.loads(Path(path).read_text())
        self.keys = list(rows)
        self.fields = columns
        self.expects, self.empty = [], []
        for bands in rows.values():
            if not bands or len(columns) % len(bands):
                raise ValueError("Invalid reference layout")
            k = len(columns) // len(bands)
            self.expects.append([bands[i // k][op] for i, op in enumerate(columns)])
            self.empty.append([bands[i // k]["count"] == 0 for i in range(len(columns))])
        if not self.keys or not columns:
            raise ValueError("Empty reference table")
        self.memo = {}

    def check(self, table):
        if not isinstance(table, dict):
            return {"valid": False, "reason": "Not a table"}
        try:
            encoded = json.dumps(table, separators=(",", ":"), allow_nan=False).encode()
        except (ValueError, TypeError):
            return {"valid": False, "reason": "Nonfinite or non-JSON result"}
        digest = hashlib.sha256(encoded).hexdigest()
        if digest not in self.memo:
            self.memo[digest] = {**self._compare(table), "answer_sha256": digest}
        return self.memo[digest]

    def _compare(self, table):
        def error(message):
            return {"valid": False, "reason": message}

        ids = table.get("ids")
        data = table.get("columns")
        if not isinstance(ids, list) or not all(isinstance(z, str) for z in ids):
            return error("Missing or invalid zone identifiers")
        if len(ids) != len(self.keys) or set(ids) != set(self.keys):
            return error("Missing, duplicate or unrequested zones")
        if not isinstance(data, list) or len(data) != len(self.fields):
            return error("Wrong statistic or band count")
        if any(not isinstance(col, list) or len(col) != len(ids) for col in data):
            return error("Wrong number of rows in a column")
        index = {z: i for i, z in enumerate(ids)}
        maximum = scaled = mismatched = missing = tighter = 0
        worst = None
        first = None
        for ri, zone in enumerate(self.keys):
            ai = index[zone]
            for j, (field, col) in enumerate(zip(self.fields, data)):
                actual, target = col[ai], self.expects[ri][j]
                if actual is None and self.empty[ri][j] and field in {"sum","weighted_sum"}:
                    # For a zone with no support both conventions mean an empty sum.
                    actual = 0.0
                if actual is None and target is None:
                    continue
                if not finite_number(actual) or not finite_number(target):
                    bad = True
                    missing += 1
                else:
                    diff = abs(actual - target)
                    ratio = diff / max(1.0, abs(target))
                    maximum = max(maximum, diff)
                    if ratio > scaled:
                        scaled = ratio
                        worst = [zone, j, field, actual, target]
                    exact = (field in {"min","max","median","majority","minority","variety"}
                             or (field.startswith("p") and field[1:].isdigit()))
                    bad = ratio > 1e-5 or (exact and actual != target)
                    if field == "count" and ((actual <= 0) != (target <= 0) or actual < 0):
                        bad = True
                    tighter += int(ratio > 1e-9)
                if bad:
                    mismatched += 1
                    if first is None:
                        first = [zone, j, field, actual, target]
        return dict(valid=not mismatched, mismatches=mismatched, null_mismatches=missing, tighter=tighter,
                    slots=len(ids)*len(self.fields), max_abs=maximum, max_scaled=scaled, first=first, worst=worst)
