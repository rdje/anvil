# `scripts/control_task_part_pressure_probe.py`

Catalogued under **10. Live-document containment** of [`TOOLBOX.md`](../../TOOLBOX.md) Part
1, which carries this instrument's one-line summary and its invocation.

## What it pinpoints

whether that probe's floors can **fire** and — the half that matters more — whether it stays
**silent** on a near miss. **29** rows since `.16b3a`, **rung R1 throughout** (swept
parameters + in-process rebinding, so `negative_control.sh`'s `exit 9` and
`NEGATIVE-CONTROL-MODE-FIDELITY.1`'s mode-only diff cannot occur). **Rows M–U9 are the ones
to read, not B–H:** the floors only prove the probe *can* fail, while **M–Q are partition
identities three independently-computed products must satisfy** (`required + accretion +
title == aggregate`; the widest line reproduces against a raw re-scan), **R–T and U1–U3 are
sweeps a leg returning a constant cannot pass** (`--target` reaches both endpoints and moves
monotonically; `--ceiling` moves *every* part's headroom by exactly the swept delta;
`--trigger` reaches 0 and every part with a forward quantum), **U4–U7 break the DECLARATION
the rollover leg reads** rather than the probe, and **U8 deletes the subject** — make the
seal declaration invisible and the frozen part is rollover-required again, so the reported
zero is known to track the artefact instead of having gone dead, while **U9** fabricates the
post-seal write that leg reports 0 of. Discriminates the exit code (`1` fired · `0` silent ·
`2` usage · anything else **the probe is broken**) and asserts the unmutated tree silent
first. **Costs ~80 s and the reason is a deliberate trade**: the probe reuses
`update_profile` per part rather than forking a faster one-pass walk, so it pays one `git
log` per member × ~24 probe runs since `.16b3a` added nine — `feedback_full_factorization`
bought with wall-clock, stated rather than discovered

## Output

29 rows PASS/FAIL + exit status
