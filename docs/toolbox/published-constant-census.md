# `scripts/published_constant_census.py`

Catalogued under **11. Claim quality** of [`TOOLBOX.md`](../../TOOLBOX.md) Part 1, which
carries this instrument's one-line summary and its invocation.

## What it pinpoints

**a constant that is a function of the repository — derived, gated, or carried**
(`CLAIM_VERIFICATION.md` §5B / §7 item 2). **THE SCOPE RULING IS THE FIRST DELIVERABLE**,
since the sweep is unbounded without one. *Excluded:* dated historical measurements in
layer-B and layer-C records — a claim about a **past** tree, which `0038`/`0031` forbid
rewriting and which re-deriving would **replace rather than check**. *Excluded:* **policy
caps**, and that is a ruling —
[`0036`](../decisions/0036-readme-landing-page-restoration.md) §(c) and
[`0040`](../decisions/0040-overflow-destination-classification-and-the-unmeasured-axis.md)
§(c) both *refuse* to fit a cap to current size, so a cap is deliberately **not** a function
of the tree and §5B does not reach it. **Three legs, never summed.** REGISTRY: **464**
declared numeric constants — **56** pinned baselines under `transition_debt.baseline`
(frozen, ratchet down only) and **408** the `live_doc_inventory.py` modes re-derive and fail
on — over a floor of **1,158 strings visited**. GATING PATH: the **15-script execution
closure** of `check_doctrines.sh` carries **6** — `GRANDFATHERED_COUNT=72` digest-pinned,
which is §5B's own prescribed gate verbatim, plus five policy caps. REACH: **0 of 4** named
re-derivers is *executed* by the driver. **That last line is the whole residue: §5B says
*derived OR gated*, and this repository satisfies the first disjunct and not the second.**
**NOT a gate**

## Output

the three legs with their floors, every carried constant with its gate state, and the
per-re-deriver reach verdict. **13 rung-R1 rows**; `S4`/`S5` hold *mention vs invocation* in
both directions, `S6` covers **both** literal shapes (an env-var default hid three real caps
from a first cut), `S7` gives the same constant two verdicts with and without a digest, and
**`S1b` nests a constant two levels deep so a walk that never recurses FAILS** — the row the
incident below earned
