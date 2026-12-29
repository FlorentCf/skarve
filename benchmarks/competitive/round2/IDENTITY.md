# Distinct integer feature keys collide on load in Node

**HOLD 23155a0.** SKZP v2 fixes the earlier missing-ID repro in Python.
The data in the file is correct. The Node reader silently binds different
rows to the same key on a file written by the supported Python API.

[Public run](https://github.com/FlorentCf/skarve/actions/runs/52497125549) ·
[Verified readback](https://github.com/FlorentCf/skarve/actions/runs/52498210009) ·
[Raw files and rows](public/round-identity/probes.json) ·
[Python](identity.py) · [Node](identity.mjs) · [Independent integer decode](identity_review.py)

## Reproduction

The [six polygons](plan_cases.py) each fully cover one distinct pixel.
Use the same 804-byte TIFF in both bindings. In Python prepare a plan
with `include=["key"]`, save, and close. In Node v22.23.5 use
`engine.loadZonesPlan(path)`, then `p.zonalStats(tif, ["sum","count"])`
with records and columns. No key is supplied as a JavaScript input.
The Node test checks `new Set(rows.map(r => r.key)).size` and captures
`String(key)`, the runtime type and `Number.isSafeInteger(key)` in
JavaScript before the measurements are exported.

| Integer in the file and in Python | Node key as text | Sum |
|---:|---:|---:|
| 9007199254740992 | 9007199254740992 | 16 |
| 9007199254740993 | 9007199254740992 | 18 |
| 9223372036854775809 | 9223372036854776000 | 20 |
| 9223372036854775810 | 9223372036854776000 | 22 |
| −9223372036854775808 | −9223372036854776000 | 24 |
| 18446744073709551615 | 18446744073709552000 | 26 |

The six sums and counts were correct. The Node set had four keys. The first
two **signed** 64-bit values suffice to reproduce a collision. A join keyed
by the returned field can overwrite a real feature. The fourth and third
rows independently demonstrate the issue on unsigned integers. All six
decimal strings survived the same trip as strings. Treat that control as
an option for callers who still have the original IDs. Converting a rounded
Number to a string after load cannot recover a lost ID.

From the evaluation checkout, run
`python -BS benchmarks/competitive/round2/identity_review.py`.
This recomputes the SHA-256 digest of the archived file and reads each
signed or unsigned value directly from its little-endian v2 column. It
also verifies the Python outputs against the inputs and expected pixel
values. The loss is visible without relying on a serialization of a
JavaScript number by the review worker.

[The Node session](https://github.com/FlorentCf/skarve/blob/23155a0104652c80d4603c5bdca6d126e077a106/bindings/node/index.mjs#L185-L191)
parses the native response with ordinary JSON.parse.
[The loader](https://github.com/FlorentCf/skarve/blob/23155a0104652c80d4603c5bdca6d126e077a106/bindings/node/zonal.mjs#L695-L705)
uses the resulting values. Require lossless integers end to end or a clear
refusal before returning rows when the consumer cannot represent a key.
Cover records, columns, and both signed and unsigned boundaries.

## One-command witness

Run `python -BS benchmarks/competitive/round2/check_keys.py` from the
evaluation checkout to check the archived Node output. Exit 1 reproduces
the collision. To test a different binding, supply the absolute path to
its `bindings/node/index.mjs` as the sole argument, with Node dependencies
installed and `SKARVE_LIBRARY` set to the matching library. The
[driver](check_keys.py) restores the five original Python-written files
from the public record into a temporary directory, including the decimal
string control, and runs [the same Node queries](identity.mjs). No Python
Skarve install is needed. Exit 0 requires all six exact key strings, sums
and counts. An explicit refusal returns 2 for inspection.

## What passed

* On Python, all six fixtures matched fresh, RAM, function load and class
  load including ordered columns. Re-saving either loaded plan reproduced
  its original file. Changing only two keys changed the checksum. Cases
  included dates, offset-aware datetimes, signed and unsigned bounds,
  finite fractions, Unicode, nested values, booleans and nulls.
* The Node string-key cases and the Node-to-Python control passed.
  All 40 Python/native and 14 Node budget checks passed. The Python and
  native paths admitted a 3,132-byte plan at 3,132 bytes and refused it at
  3,131 bytes. A larger included column triggered the 64 KiB cap. Invalid
  options, a sparse file larger than twice the session limit, damaged
  checksums and payload, and an unsupported version were refused.
  Session counters returned to baseline and a later valid load worked.
  These tests concern the documented admission checks. They do not measure
  process peak memory.
