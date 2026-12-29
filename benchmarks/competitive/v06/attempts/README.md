# Retained attempts

[52418431065](https://github.com/FlorentCf/skarve/actions/runs/52418431065)
completed the untimed memory diagnostic. Its [readback](52418431065)
contains 72 checked specialist observations and 36 adapter errors. Python
`inspect.getclosurevars` visited an empty cell for the unused bundle field
list in the TIFF and disk plan adapters. These failures do not test the
engine. The corrected diagnostic inspects only the bound operator in the
adapter. It reruns all 108 slots in fresh processes. No timings are derived
from either memory job and no result is pooled across attempts.
