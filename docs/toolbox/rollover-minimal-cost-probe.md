# `scripts/rollover_minimal_cost_probe.py`

Catalogued under **10. Live-document containment** of [`TOOLBOX.md`](../../TOOLBOX.md) Part
1, which carries this instrument's one-line summary and its invocation.

## What it pinpoints

**what a seal actually costs in the part it seals, and what open work it would strand** —
the two questions a rollover cannot be decided without, printed side by side because either
alone is half the verdict. The mandatory write is **derived from the checks, never from the
precedent**: `SEAL_TOKEN` is imported from `task_part_pressure_probe.py` and the `-
Successor:` prefix is extracted from the pattern `gen_task_index.py` matches with, so
renaming either is a **floor failure** rather than a silently cheaper seal. That distinction
is the whole point of the instrument — `0062` pinned the cost at **1,735 B** from its own
first execution, four later readings inherited it as the operation's size, and the mandatory
write is **57 B** because `active` and `sealed` are both six characters (control row **R1**;
**R2** sweeps a status word of another length to prove the delta is computed). Narrative is
reported **priced and optional**, so a dated `- Sealed:` field is a choice rather than an
inheritance. The open-node census uses `frontier_integrity.py`'s parse, so *node* means the
same thing in both, and separates leaves from containers — a container needs no successor
id, a leaf cannot be completed once its file is closed to writes (`COMMIT.md` step 2)

## Output

per-part bytes / headroom / minimal seal / FITS verdict, the itemized write, and the open
leaves a naive seal strands. **7 control rows**, rung R1 throughout: **R4** sweeps the
inclusive boundary (cost == headroom fits, one byte less does not) and **R5** reproduces the
live 1,735 B vs 374 B reading, so a probe reporting everything as fitting FAILS rather than
reassures ([`0064`](../decisions/0064-a-rollover-adopts-the-open-work-it-cannot-rewrite.md))
