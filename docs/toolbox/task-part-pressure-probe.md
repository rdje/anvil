# `scripts/task_part_pressure_probe.py`

Catalogued under **10. Live-document containment** of [`TOOLBOX.md`](../../TOOLBOX.md) Part
1, which carries this instrument's one-line summary and its invocation.

## What it pinpoints

**what a `docs/tasks/` part is MADE OF, how soon it reaches its ceiling, and — since
[`0102`](../decisions/0102-two-ceilings-bind-one-part-and-the-read-path-one-fires-first.md)
— whether the member a session must open IN FULL can be opened in one call at all.** The
sibling of the seal probe above, which costs a member *leaving* where this one costs a
member *growing*. Five legs since `-4.64`, never summed. **ROLLOVER:** the verdict each headroom
figure earns against the trigger `docs/live-doc-registry.json` declares
([`0062`](../decisions/0062-a-part-is-rolled-over-when-it-cannot-absorb-one-more-update.md))
— rollover-required below **one** ordinary update, warning below **two**, both read and
never typed, and the probe **floors** on a declared threshold below 1 because the rollover
is itself a write to the part it seals. Plus the SEAL legs: which parts are `sealed`, where
each seal landed, and **whether anything has written to one since** — located with `git log
-S` on the declaration rather than taken from the author, though it is 0 *by construction*
in the commit that performs a seal, which reads `uncommitted`. **ANATOMY:** bytes per
section against the 12 names `docs/TASK_TREE.md` actually requires, with a third class for
**accretion** — headings no contract names — and the widest content line attributed **to its
section**, which is the half a bare max-line figure drops and the half that caught the
registry's own misattribution (`0061` §(d)). **EVIDENCE FLOOR:** the bytes `COMMIT.md` step
2 and `DOCTRINE_ENFORCEMENT.md` §6 protect — a leaf's `Verification:` field and the tree's
`## Verification Log` — which is the floor under any per-part target, so a part whose floor
already exceeds the target **cannot meet it by any permitted operation**. **HEADROOM:** each
part's own measured quantum against the frozen ceiling, in **transactions** rather than
bytes. Nothing re-typed: selector, target and ceiling from the registry, section names from
the workflow, the quantum from `live_doc_inventory.update_profile`. **READ PATH:** the SECOND rollover
trigger, on the same operation and a different ceiling
([`0102`](../decisions/0102-two-ceilings-bind-one-part-and-the-read-path-one-fires-first.md))
— the containment ceiling above bounds a part because the collection's bytes must be
bounded, this one because `SESSION_BOOTSTRAP.md` Tier 2 item 1 names **one** member and says
*open it in full*. Its reference point is the observed single-read refusal **imported** from
`live_doc_inventory.READ_LIMIT_BYTES`, and a number written into the registry block instead
is a **hard failure**. Its subject is narrower than the collection — `docs/TASK_TREE.md`'s
live window, so the four `sealed` parts over the refusal are outside it by that table's own
contract rather than by an exemption — and the `ROLLOVER`/`warning` split turns on whether
the part carries an **eligible leaf**. That `warning` tier is the one place here whose
remedy has **no present subject** — it is `0062` §(a)'s *possible*, never its *required*
([`0103`](../decisions/0103-a-read-path-warning-authorizes-no-seal-and-names-the-act-it-constrains.md))
— so a **fifth floor** refuses to report it unless the registry declares the future act it
constrains, and that `PRECONDITION` block prints **only when the tier has a member**: a
declaration printed unconditionally is a banner. `--history` measures what each of the two
triggers *would have fired on* over the collection's whole tracked history, because an
ordering argued from arithmetic and an ordering that held are two claims

## Output

five-leg report plus a `--history` table; `0061` measured **1,185,432 B = 29.6 %** evidence,
**14 of 89** parts floored above target, and the largest part at **0.9** transactions.
`0102` measured the containment ceiling at **2.234×** the read refusal, **1** part
read-path rollover-required and **1** at warning, and **6 of 6** historical read-bound
crossings with the containment trigger reading `ok` at **10.6–23.6** transactions free;
`0103` left that warning standing and named what it constrains instead

Run `python3 scripts/control_task_part_pressure_probe.py` to check the report.
U9 supplies two sealed histories and checks the resulting notice and commit IDs.
The ordinary `--json` invocation reads the repository's actual sealed histories.
