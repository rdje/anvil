# `TREE-FORMATTED`

Registered in **§10, The live ANVIL instance** of
[`DOCTRINE_ENFORCEMENT.md`](../../DOCTRINE_ENFORCEMENT.md), which carries this doctrine's
archetype, its check and a one-line summary. The check is
`scripts/check_tree_formatted.sh`.

## What it proves

the tracked Rust source is **formatted** under the toolchain `.github/workflows/ci.yml`
pins — read through `scripts/workflow_env.sh`, never remembered, so E3 and E4 cannot fork.
**Why it exists, measured rather than imagined:** `cargo fmt --all --check` was red at
`HEAD` for **five** commits on one hunk introduced at `d48b0ec`, and surfaced only because a
later slice ran `scripts/hygiene.sh` for a change staging no `src/` at all. E3 could not see
it — `.githooks/pre-commit` runs the driver and nothing else. E4 could, and at the owner's
**300**-commit push cadence ([`0041`](../decisions/0041-owner-standing-directives-recorded-in-layer-c.md)
§(d.5)) the class can stay unobserved that long. That is
[`0057`](../decisions/0057-the-un-bypassable-layer-is-unobserved-by-construction.md) with the
roles reversed: not a red CI nobody read, but a defect only CI can read.

**WHY [`0108`](../decisions/0108-a-gate-that-fails-closed-at-the-point-of-use-does-not-need-a-doctrine.md)
DOES NOT GOVERN, AND IT IS A DISTINCTION RATHER THAN A LOOPHOLE.** That record refused a
doctrine over an **act** no clone can observe — whether an author *ran* the gate at CI's
toolchain. This subject is a **state**: *is the tracked source formatted*. A property of the
files, deterministic and network-free, which is §3's structural archetype. Its second ground
does not transfer either — an unformatted tree produces no refusal at the point of use at
all; it produces a green local commit and a red CI later. `CI-GATE-HEALTH.25` ruled it.

**SCOPE-AWARENESS IS NOT A CONVENIENCE HERE, IT IS THE PRECONDITION.** This is the **only**
registered check that shells to a toolchain; the other thirteen are bash or python over
files. Without a scope it would make a **pure-docs** commit require `rustup`, which today it
does not. §4(5) licenses exactly this, and the predicate is **read out of**
`scripts/check_task_tree_ownership.sh` rather than copied, so the two cannot fork on what
"code" means. The instance confirms the scope rather than merely permitting it: `d48b0ec`
was a code commit, so a code-scoped check catches it where it was made.

**COST, MEASURED SEPARATELY FROM `.22`'s CLIPPY REFUSAL** as `.25`'s acceptance demanded:
**0.40 s** median over 5 runs against the driver's **22.26 s** median over 3 — **1.8 %**.
`fmt` takes no cargo build lock and writes nothing under `target/`, so the throughput
argument that refused a clippy *compile* at pre-commit does not reach it.

**THREE OUTCOMES, AND THE DRIVER SEES TWO.** `0` holds, `1` the tree is not formatted, `2`
the gate **could not run** — no pin, no parser, no cargo, or the pinned toolchain absent.
`check_doctrines.sh` maps any nonzero to FAIL, so `1` and `2` are one verdict there and
§4(2)'s message is what separates them at the point of use. That conflation is the one thing
registration costs over a hook-only gate; `PASS-ORDER-CLAIMS` is already in the same
position. **It never falls back to the default toolchain** — a silent fallback would print a
green for a lint set CI does not run, which `hygiene.sh` refuses by name.

**Negative-controlled by `scripts/control_tree_formatted.sh`** (11 rows), and the **silent**
half is the one that matters: a check that fired on an unformatted tree *and* on a docs-only
commit would have bought the class at the cost of every docs commit in every clone. Every
row discriminates the **exit code**, because collapsing `1` and `2` would erase this check's
own design. Writing it hit `negative_control.sh`'s exit-9 class immediately — `apply` slurps
with `perl -0777`, so the substitution needed `/m` — which is the instrument doing its job.

**Honest limit, stated rather than discovered later:** `cargo fmt --check` reads the
**working tree**, not the index. A partial commit (`git add -p`) can land unformatted content
this check passed, or be blocked by an unformatted change it is not committing. Reading the
index would need a scratch checkout — cost and mutation the check deliberately does not take.
`hygiene.sh` has the same property and CI checks the pushed tree, so the residue is one
commit wide.
