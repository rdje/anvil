# `scripts/tool_matrix_part_budget.py`

Catalogued under **10. Live-document containment** of [`TOOLBOX.md`](../../TOOLBOX.md) Part
1, which carries this instrument's one-line summary and its invocation.

## What it pinpoints

**how large a reduction of a debt-pinned part may actually LAND in one commit** — and, beside
it, what the part is made of, so the operation is picked from an anatomy rather than from the
order some candidates happened to be written in. `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.66`
recorded that its own `VERIFY` step needed a derivation with **no tracked producer**; this is
that producer, plus the reading the leaf did not know to ask for.

**The upper bound is the finding.** `live_doc_inventory._debt_row` rejects a measurement more
than one owned allowance below its pinned baseline — *"lower the baseline so the ceiling can
ratchet down"* — while
[`0084`](../decisions/0084-a-landed-reduction-moves-the-pin-and-a-warning-state-holds-the-record.md)
§(a) rules that the pin moves in a **later** commit than the reduction it measures. So a repair
bigger than `drift + allowance` is unlandable in the two-commit shape the decision prescribes.
That contradiction is `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.35`'s, deferred under the cap
([`0104`](../decisions/0104-the-containment-adoption-is-capped-and-a-red-gate-is-what-reopens-it.md)),
which is what turns it from a curiosity into a hard constraint on every part-repair leaf.

**The bound is asked of the gate, never re-derived.** The maximum is found by *calling*
`_debt_row` at candidate cuts and reading whether it fails, so this instrument cannot send a
leaf into a commit the driver then rejects. It is **negative-controlled in line**: the leg must
be observed to FIRE one byte past the reported maximum, so a removed or defanged predicate
trips a floor instead of reporting an unbounded window.

## Output

`SUBJECT` (the part as `per_part_state` measures it, its inclusive ceiling, headroom in bytes
and in transaction quanta) · `WINDOW` (minimum and maximum landable reduction, the width, and
the headroom the maximum buys) · `BULLETS` (the fenced enumeration's members, the `-gate`
subset, and how many fit now and at the maximum) · `ANATOMY` (the part's own `###` blocks split
into prose / enumerated members / readout lists).

The anatomy is **floored on its denominator**: the classes plus the reconstructed heading must
equal the byte figure the gate reports, so a class whose extractor matched nothing shows as a
floor rather than as a small share of a number nobody re-derived. An **empty** window is a fact
about the repository and prints at exit `0`; it is reachable only where a record's ceiling
quantum and its owned allowance have drifted apart, which the `SUBJECT` block names.

**21 self-test rows**, rung R1 throughout ([`0047`](../decisions/0047-negative-control-carrier-is-the-mutation.md)):
`W4` deletes the subject (a leg that never fires must floor) and `W5` is its silent half (a leg
firing only at the extreme is still a bound); `B1` proves a member is counted by what **heads**
its bullet and not by what another bullet **mentions**; `A4`/`A5` fire and stay silent on the
partition floor; `S1`/`S2` discriminate a baseline pinned on a different part from one that
agrees. `--surface` and `--fence` are flags, so every floor is reachable by sweep with no file
edited.
