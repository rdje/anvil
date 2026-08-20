# `LIVE-DOC-CONTAINMENT`

Registered in **§10, The live ANVIL instance** of
[`DOCTRINE_ENFORCEMENT.md`](../../DOCTRINE_ENFORCEMENT.md), which carries this doctrine's
archetype, its check and a one-line summary. The check is
`scripts/check_live_doc_containment.py`.

## What it proves

the live-document size-containment control plane is **finite** and every governed surface
**obeys it** —
[`LIVE_DOCUMENT_SIZE_CONTAINMENT.md`](../../LIVE_DOCUMENT_SIZE_CONTAINMENT.md), decision
[`0052`](../decisions/0052-live-document-size-containment-adoption.md), registered at
`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.3`. **Thirteen legs in three halves, and the
ORDER between them is load-bearing rather than tidy:** `L1`–`L9` read
`docs/live-doc-registry.json` as a **document** (canonical form; a closed schema domain;
both limit tiers well-formed with every refusal carrying its measurement; the portable
fail-safe; the derived tighter limit with its entered transition debt; closed `kind` /
`lifecycle` / `limits.kind` domains; a **fail-closed** record-key set; persisted-path
validity; owner and limit presence), and only if all nine hold do `C1`–`C3` assert
**compliance** — actual against the **inclusive ceiling** dispatched on `limits.kind`
through a declared table, a surface past a target carrying a remediation owner who has **not
already finished**, and every `generation_or_retrieval_checks` id resolving in *this*
registry. **Only then does leg `D` run, added at
`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.60` ⇒
[`0089`](../decisions/0089-a-class-subtraction-must-run-the-owner-it-names.md), and its
subject is §5's own sentence:** the driver meta-checks its registry *"so a registry entry
can never be a dangling promise"*, and a check's own **class-subtraction table** is a second
registry one level down that nothing meta-checked. Four of the doctrine's eleven
minimum-fail bullets are routed out of this check into a `live_doc_inventory.py` mode —
correctly, since duplicating the predicate is what `feedback_full_factorization` forbids —
but **no `live_doc_inventory.py` mode appears anywhere in the driver's `DOCTRINES` array**,
so no gate had ever invoked one. [CORRECTED AT `-3.64`, `2026-08-19`, additively: this read
*"the driver runs registered `check_*` scripts"*, which is **false** —
`scripts/verify_changes_archive.sh` is one of the twelve and matches no such pattern, and
`knowledge-map/scripts/check_knowledge_map.sh` lives outside `scripts/`. The driver runs the
paths its array names; a naming convention was never the mechanism, and the sentence as
published invited a rule false in both directions. The conclusion is unchanged.] Measured by
re-running all six delegated modes in a `git worktree` at each of the **last 40 landed
commits**: `--authority` was RED at **12**, one unbroken run bounded by measured green
either side, with **all twelve** registered doctrines PASSING on every one of them; the
other five were green throughout. `D` executes each mode and adopts its exit code verbatim —
`0` holds, `1` is a named breach carrying the mode's own stderr **and** the doctrine bullet
the subtraction routes to it, `≥2` is an instrument fault reported as *no verdict was
reached* rather than as non-compliance — and it prints **all six exit codes**, never a
count, because a count cannot separate *ran six, all green* from *ran six, read none*.
`--update-profile` and `--census` are excluded on a criterion rather than a preference:
neither can contradict a declaration, and the first alone costs 4.4 s. **The general test
this installs: for every row of a class-subtraction table, ask WHAT RUNS THE OWNER.** Two
honest limits, stated rather than discovered — the probe reads **landed** revisions, so a
drift repaired inside one commit is invisible and **12 is a floor** (`-3.1` recorded exactly
such a `--partitions` event); and nothing asserts that `DELEGATED_MODES` matches the prose
table it implements, which is `-3.61`. Running the compliance half over a control plane
nothing validated is `DOCTRINE_ENFORCEMENT.md` §9's vacuous pass arriving through the
**input**, which is the one direction the *delete the subject* test cannot find: the subject
is present and it is the **authority over the subject** that is missing. **Three exit codes,
not two** — `0` compliant · `1` a named breach · `2` **no verdict was reached** — a named
input from `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.10d`, where `live_doc_inventory.py`
raised an unhandled `FileNotFoundError` and exited **1**, the code a real breach uses, with
a traceback: *"the repository is non-compliant"* and *"the instrument fell over"* were
indistinguishable. Every unexpected exception is converted to a named exit 2 here. **Not
scope-aware, deliberately**, like `README-GROWTH` and `BOOK-LINK-TARGETS`: containment is a
property of the **tree**, so a breach arriving by revert or merge is still a breach. **Its
debt leg holds the DECLARATION and not the measurement**, ruled at `-3.33` ⇒
[`0083`](../decisions/0083-a-debt-baseline-ratchets-the-declaration-not-the-measurement.md)
after this check and `--debt` gave **opposite verdicts on one relation**: *"its baseline
cannot increase across revisions, but an atomic content reduction may lower it so the
ceiling can ratchet down"* is about a declared value, so the pin is compared against the
previous revision on
[`0067`](../decisions/0067-a-change-scoped-gate-must-name-its-comparison-basis.md)'s basis —
**imported** from `part_change_gate.py`, because *worktree vs `HEAD`* is identically empty
at every CI checkout — while the measurement's bound is the ceiling a debt *"can never
excuse"*. The basis **prints on every run** and announces its own vacuous case as
`(absent)`. **Registering it required repairing the driver rather than shimming the check**,
and that is this doctrine's transferable half: §4(1) says a check is *"any executable"* and
§4 closes with *"any project, **any language**"*, yet the driver ran every check as `bash
"${script}"` — so the language of a check was a property of the **driver**, and the first
non-shell doctrine could not register by its own path. It is now executed directly, with a
**shebang meta-check** added beside the existing `-x` one because direct execution is what
consults a shebang; all eleven predecessors carry `#!/usr/bin/env bash`, measured, so
nothing about them changed. **Costs 0.35–0.46 s against the driver's 15.1 s**, so it is a
pre-commit leg and not a §4(7) deferral. [RE-MEASURED AT `-3.60`, `2026-08-19`: leg `D` adds
six interpreter starts and ~4 s, and the driver now totals ~28 s — so the check is ~4.5 s of
it, **still a pre-commit leg**, and it runs *after* the cheap legs so a tree they already
rejected never pays it.] **54 rung-R1 `--self-test` rows** — a total now **derived from the
rows actually emitted** rather than from a hand-maintained `len(rows) + 6` offset, which
`-3.60` found under-reporting its own coverage by five the moment rows were added — on a
**constructed** registry (`0047` — no substitution to mis-apply, so `exit 9` cannot occur),
exit-code discriminated: `E1` pins an empty `surfaces` array as a **FAULT** rather than a
silent pass, `C5`/`C5b` pin the inclusive boundary from both sides, `C10`/`C11`/`C12` give
three owner statuses opposite verdicts on one code path, `L1`/`L2` **rebind two constants in
process** and require the affected rows to flip, `F21`/`T2` sweep the prior pin one byte
either side of the standing one, and `S1`/`S2`/`S3` require the **live** registry, the
**live** tree and the **live** across-time basis to clear every floor before any constructed
row is read, and `D1`–`D4` rebind the delegated set to `python -c` programs so the runner's
floor and all three of its exit states are exercised **without touching a file at all**,
while `D5` asserts every declared mode REACHES a verdict live — never that the verdict is
green, which is the row shape that expires. **Honest limit, stated rather than discovered:**
between a debt's pin and its ceiling there is **no** mechanical bound, and the doctrine's
*"ordinary unrelated growth remains prohibited"* stays prose no gate reads — §9's last
honest limit on a fifth surface. The obvious `actual ≤ baseline + allowance` predicate was
measured and **declined on the number** (`docs/tasks/` at 14,107 of a 14,312 B allowance
would block roughly the next commit, and every commit writes a Verification Log there).
**CORRECTED AT `-3.37` on an owner challenge, additively:** the parenthesis above was
*inferred*, and executing the predicate over every debt record fires it on **0 of 15** — the
205 B of room is against `worst_bytes`, a **max over parts** held by a **`sealed`** file,
while a Verification Log lands in the *active* part, whose largest member is **153,791 B
below** the threshold. **The decline stands on the reason that run produced:** at **585,710
B** the threshold sits **18 B below the per-part ceiling**, so where it binds tightest it is
the ceiling with rounding noise, and on the other twelve it is slack of 1,514–25,613 B
