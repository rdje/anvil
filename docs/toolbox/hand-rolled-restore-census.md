# `scripts/hand_rolled_restore_census.py`

Catalogued under **6. Gate quality** of [`TOOLBOX.md`](../../TOOLBOX.md) Part 1, which
carries this instrument's one-line summary and its invocation.

## What it pinpoints

**a control that mutates a LIVE tracked file and puts it back itself, instead of through
[`scripts/negative_control.sh`](negative-control.md)** — the half of a negative control that
[`0047`](../decisions/0047-negative-control-carrier-is-the-mutation.md) records as the only
one that fails silently. The shared tool already owns backup, the count assertion that
refuses a no-op, mode fidelity (`NEGATIVE-CONTROL-MODE-FIDELITY.1`) and a **verified**
restore; a control that re-implements that half inherits every defect it closed. Measured at
`.4a`: `control_pass_order_claims.sh` mutated `src/config.rs` while backing up only three
files, the `cp` failed, the row still printed `ok`, and the mutation was left in the tree.

**THE PREDICATE IS DYNAMIC, AND THAT IS THE WHOLE DESIGN.** Three predicates over script
**text** were tried first at `STRUCTURED-EMISSION-EXPANSION-2.4e`, and every one of them
misses `control_pass_order_claims.sh` — the script that demonstrably had the defect:

| Predicate | Reports | Verdict |
| --- | --- | --- |
| `cp <path>.orig` | **1** | misses it — the harness writes `cp "$(saved "$f")"` |
| a **transposed copy pair** (`cp A B` and `cp B A`), needing no suffix and no vocabulary | **2** | misses it — the save says `$f`, the restore `$file`. **Token identity is not structure** |
| the **hazard** (a mutation primitive + a literal tracked path − delegation) | **26 of 90** | finds all four, with **22 false positives** — 15 % precision |

One cause under all three: the mutation target reaches its site through a **variable and a
function parameter**, so it is decided at run time. The general test, worth carrying past
this instrument — *can the property be changed without changing what the text looks like?*
A rename does it here, so the measurement has to observe the run.

**HOW IT OBSERVES.** Every executable runs in an **isolated git worktree** detached at HEAD,
never the live tree (`TOOLBOX.md` §6: a sweep reading a tree somebody is editing reports
named failures that look exactly like findings). The worktree is reset between members so
one member's debris cannot be attributed to the next. Per member it stats every tracked file
before and after: a file whose `st_mtime_ns` moved was **written** — which catches a
mutation that was faithfully restored, the case `git status` structurally cannot see because
a restored file has HEAD's content again. `git status` then separates `restored` from
`left-dirty`. **The universe is `sweep_controls.py`'s, imported rather than restated**
([`0033`](../decisions/0033-shadow-enumeration-classification.md)).

**DELEGATION IS AN INVOCATION, NEVER A MENTION.** `grep -l negative_control.sh` returns
**42** files, and at `2026-08-30` `control_pass_order_claims.sh` was one of them — on the
strength of a **comment** describing the tool it did not use. That is `TOOLBOX.md` §11's
3.7× over-count with a live carrier, so the predicate reads the **caller**: a command
position in shell, a `subprocess` argument vector in Python, comment lines excluded.

**CORRECTED `2026-08-30` AT `.4e2`, IN PLACE BECAUSE THIS SURFACE DESCRIBES THE INSTRUMENT
AS IT IS** (the `.4c` ruling for a surface whose job is to be true today). The predicate
shipped with **the leaf's own lesson as a blind spot**: `.4e2` rewired
`control_pass_order_claims.sh` to delegate through `NC="scripts/negative_control.sh"` and
`bash "$NC" apply`, and the census still reported `delegates=False` — **an indirection
through a variable**, which is precisely what defeated the three predicates this census was
built to replace. It now resolves one hop of literal shell assignment (`$NC` / `${NC}`),
bounded on purpose: not a dataflow solver, and a call assembled at run time stays invisible.
The same pass closed a second, **inert** false positive — this file's own source contains
`subprocess…negative_control.sh` inside a regex literal, so the census classified **itself**
as a delegator. It never surfaced, because the bucket also needs a tracked-file touch and
its `--self-test` mutates only a nested worktree; it is guarded now on the resolved path so
a rename cannot re-open it. **Neither changes `.4e1`'s published population**: the other
three hand-rolled members were re-checked and name the tool only in comments and
docstrings.

**MEASURED `2026-08-30` at `STRUCTURED-EMISSION-EXPANSION-2.4e1`** — 90 executables
(30 control / 22 probe / 38 selftest), 1,121 tracked files watched per run:
**4 hand-rolled · 4 delegating · 0 could-not-run · 82 touch nothing tracked.** So both
figures `.4e` recorded were wrong in **opposite** directions — the narrow predicate
under-counted at 1, the loose one over-counted at ~8 — and the class is small enough to
close. **`1` left the tree dirty**: `control_book_link_targets.sh` backs up into `.cache/`
without `mkdir -p`, so on a clone that has none the `cp` fails, it mutates `book/src/faq.md`
anyway, **six of its ten rows fail**, and it exits `1` leaving the file modified. **A fresh
clone has no `.cache/`, so that is the ordinary condition** — and `sweep_controls.py` does
not see it. *Corrected `2026-08-30` at `.4e1a`:* the reason is **not** that the sweep runs in
a live tree that "always" has `.cache/` (a fresh clone has none, and nothing in the sweep's
construction hides this). It is the sweep's **own ordering over a shared mutable directory** —
members 4, 5 and 6 in sort order all write under `.cache/scratch`, so it exists by the time
member 7 runs, *even from a fresh clone*. The sweep would see this class if it reset `.cache/`
between members, which is what makes it `CONTROL-SURFACE-HEALTH.5`'s question rather than a
fact to live with.

**THAT NUMBER READ `0` UNTIL THIS INSTRUMENT'S OWN RESET WAS FIXED, and it is the sharpest
thing the leaf produced.** The first draft's `reset()` preserved `.cache/` between members
(`git clean -e .cache`), so by the time the seventh member ran, an earlier one had created
the directory and the defect could not fire. The census was **order-dependent** and reported
the comfortable number. It now resets `-fdqx`, which is fresh-clone shaped; `--self-test`
row `R9` constructs the defect and requires it to be caught, paired against `R6` so a
*correct* sandbox writer still stays silent. **A convenient number produced by the harness's
own precondition is the one to re-derive** — the same family as an empty comparison
reporting *identical*.

**FLOORS at exit 2**, because a comfortable zero is the plausible answer here and
`TOOLBOX.md` §11 records what an unfloored walk published (`0 of 464`, from a recursion
never called): an empty universe or class (inherited); **no tracked file watched**; and
**no executable touching anything**, since at least one demonstrably does — a
repository-wide zero is a broken harness, not a repository whose controls all sandbox.

**NOT A GATE**, and absent from `scripts/check_doctrines.sh`. Its exit code is **instrument
health**: a run finding ten hand-rollers exits `0` while a tripped floor exits `2`. The
population moves as controls are added, and `DOCTRINE_ENFORCEMENT.md` §4(3) forbids a gate
whose verdict is a wall-clock-bounded execution of 90 subprocesses. **Cost: three runs on `2026-08-30`
measured 781 / 453 / 860 s**, and the spread is the point rather than noise — its heaviest
member, `control_pass_order_claims.sh`, measured **351.2 s** on the first run and **34.9 s**
on the next, a **10×** swing decided entirely by whether the shared cargo cache had been
built for the *worktree's* path. Quoting either figure alone is the `.4d`/`.4f` error again,
so the report prints its own total and labels it nondeterministic. That member is also the
widest blast radius in the class, touching `src/gen/mod.rs`, `src/config.rs`,
`src/ir/mux_if_emit.rs` and `book/src/knobs.md`.

**Honest limit:** it observes the run it got. A control whose mutation sits behind a branch
this run did not take is invisible here — the same class `sweep_controls.py` declares when
it says it proves each control *runs and reports*, never that its rows exercise their
subject.

## Output

per-bucket listings — every touched tracked file by name, any left dirty, and the
**delegation evidence line** beside each verdict so a reader checks the classification
rather than trusting it — then the four counts and the denominators.

**25 rung-R1 `--self-test` rows** over constructed fixtures. `R3`/`R4` are the load-bearing
pair: a mutation that is **restored byte-for-byte** is still detected, and is reported as
restored rather than as left-dirty. `R6` requires a **sandbox** writer to stay silent, which
is what disqualified the hazard-keyed predicate — mutating a copied tree is `0047` rung R1,
the shape being *recommended*. `D7` and `D10` hold the mention/invocation line, `D10` on the
**live carrier**, asserting the durable property (comments cannot change the verdict) rather
than today's answer. `D11` guards a defect this instrument shipped and its own run found:
the separator alternation is followed by `\s*`, which crosses newlines, so a call on its own
line matched from the **end of the line before it** and the evidence cited a blank line
beside a correct verdict — on **3 of the 4** delegating controls. **An empty citation is
worse than no citation, because it looks checked.**
