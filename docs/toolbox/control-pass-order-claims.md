# `scripts/control_pass_order_claims.sh`

Catalogued under **6. Gate quality** of [`TOOLBOX.md`](../../TOOLBOX.md) Part 1, which
carries this instrument's one-line summary and its invocation.

## What it pinpoints

**whether `PASS-ORDER-CLAIMS` can fire — and, the half that matters more, whether it stays
silent on the near misses that separate a join from a grep.** The doctrine asserts that a
published *"runs last"* claim names the last member of the scope its sentence declares.
Two things could make that worthless: a check that never fires, and a check that fires on
the tenth surface's own correct sentences.

**THE CARRIER IS THE ORDER, NOT THE PROSE, wherever a row can be written that way.** The
defect this doctrine exists to catch arrives by **reordering a pass** in a commit that
edits no document, so rows `A1`/`A2` mutate `src/gen/mod.rs`'s call sequence and read the
verdict off sentences nobody touched. A control that only ever edited the sentence would
prove the check is a grep — which is precisely what
[`DOCTRINE_ENFORCEMENT.md`](../../DOCTRINE_ENFORCEMENT.md) §9's standing limit says a
predicate over prose is.

**Every row discriminates the EXIT CODE, never merely "nonzero".** The check has three
outcomes by design — `1` a breach, `2` the derivation could not be made — and
`control_markdown_tables.sh` is the recorded case of a control reporting **four PASSes it
had not earned** because a syntax error made bash exit `2` on every case. `A2` and `D1`
both expect `2` for *different* reasons, so a check that collapsed its outcomes would fail
one of them.

## Output

Each failure row requires its pass-order diagnostic as well as the expected
exit status. Row A2 identifies disagreement between generator lanes. Row D1
renames the constant and its references together so the crate builds and the
census reaches its missing-definition check.

Ten rows in four groups, then the restored-tree verdict:

| Group | Rows | What they establish |
| --- | --- | --- |
| **A** the order is the carrier | `A1` swap the last two projections; `A2` make the two lanes disagree | the verdict follows `src/gen/mod.rs`, and a chain that does not exist is `2`, never a clean `0` |
| **B** the sentence is the carrier | `B1` bare last-ness in a module doc; `B2` in a `fn` doc; `B3` **split across a `//!` line break** | the three attribution paths fire, and the flattener is real |
| **C** near misses | `C1` `case_qualifier` *may* say it; `C2` *"last of the ten"* about `nested`; `C3` an unrelated rewording; `C4` a prose-only subject | the check is silent on every true sentence, and the report-only scoping the doctrine declares is **asserted**, not trusted |
| **D** the check can break loudly | `D1` `VERSION_GATED_EMIT_SURFACE` renamed away | the vacuity probe: the derivation becomes impossible and the check says so rather than reporting a clean tree |

**Three floors sit in front of the rows, and two of them exist because they failed first.**

1. **The unmutated tree must be silent before any row runs** — `TOOLBOX.md` §7's saturated
   instrument. It *refuses to run* rather than printing rows nobody can interpret.
2. **Every file a row may touch is backed up before any row runs**, from one `SUBJECTS`
   array, and `probe` **refuses to mutate a file that is not in it**. This is a repair, not
   a precaution: the first draft mutated `src/config.rs` in `D1` while backing up three
   files, so `cp` failed, **the row still reported `ok`, and the mutation was left in the
   working tree**. That is decision [`0047`](../decisions/0047-negative-control-carrier-is-the-mutation.md)'s
   *"the experiment never ran"* arriving through the **restore** leg instead of the match
   leg — a class [`negative_control.sh`](negative-control.md) covers and a hand-rolled
   harness does not get for free.
3. **The mutation must land before any verdict is read**, and a run ends by re-running the
   check on the restored tree: leaving the tree as it was found is part of the control.

## What writing it found

Both defects below were in the **instrument**, not the tree, and neither was reachable by
running the census — only by trying to make it fire and fail on demand.

- **`B3` could not fire on a mutation that had landed.** `run_census` pre-filtered files on
  the **raw** text, so a file whose only claim spanned a comment break was skipped whole —
  the census's own subject, one layer above where it had been fixed.
- **`C1`/`C2` could not be written at all.** A declaration outranked a pass name standing in
  the sentence's **subject slot**, so a comment in `mux_if_emit.rs` about
  `nested_generate_loop` was attributed to `mux_if_emit` and a true sentence read as a
  defect. Adjacency now decides it.

Correcting the first moved a published figure: the swap control names **9** sites where
`-2.4` measured **6**. The re-derivation against `3f9486a^` reproduces every other number
that leaf published.
