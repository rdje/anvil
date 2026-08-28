# `scripts/book_gate.sh`

Catalogued under **7. Book readability** of [`TOOLBOX.md`](../../TOOLBOX.md) Part 1, which
carries this instrument's one-line summary and its invocation.

## What it pinpoints

**A local mdBook verdict that is not CI's verdict** — the last uncovered divergence in
`ci.yml`, and the one over the two steps that were dark the longest.
[`0108`](../decisions/0108-a-gate-that-fails-closed-at-the-point-of-use-does-not-need-a-doctrine.md)
bound the local lint gate to CI's Rust toolchain and recorded exactly what it left out: *"The
mdBook steps are NOT covered at all: they need `mdbook` on `PATH`, which this gate does not
require."* That left **steps 10 and 11 the only CI steps with no local mirror at all**, and
they are the two whose repair (`CI-GATE-HEALTH.3`) went unconfirmed **four** times before `.20`
finally read a run that reached them.

**This is a class, not a fire, and the instrument says so rather than dressing one as the
other.** `.20` ran both book steps on CI's pinned mdBook *and* on the v0.5.2 installed here,
and both are green on this book — so the divergence is **currently harmless**. What this
removes is the state in which nobody could tell.

**One authority for the version.** `ci.yml`'s `CI_MDBOOK_VERSION` is the only place it is
written. Before `.23` it was pinned *inside a download URL*, as **two literals** — the release
tag and the asset name — with nothing reconciling them, so a half-edited URL would fetch a
different mdBook than the tag named. Making it a key is the same repair `.19` made for the
toolchain, for the same reason: a version that is a readable key has one authority. This script
reads it through [`workflow_env.sh`](#the-reader-is-shared-the-diagnosis-is-not) and holds no
copy — asserted by [`control_book_gate.sh`](control-book-gate.md)'s `F2`, which **caught three
on its first run**.

### Why a sibling and not `--with-book` on `hygiene.sh`

The two gates cover two different **tool dependencies**, and one exit code cannot report on
both. Folded into [`hygiene.sh`](hygiene.md), a missing `mdbook` would make the whole gate exit
`2` — could-not-run — and **suppress a `fmt`/`clippy` verdict that was perfectly obtainable**.
That is the exit-code conflation `TOOLBOX.md` §6 records the cost of and `0108` §(b) refuses,
arriving through *composition* instead of through a fallback. Two dependencies, two verdicts,
two scripts.

### The reader is shared, the diagnosis is not

The YAML-AST walk lives in `scripts/workflow_env.sh` and is called by both this script and
[`hygiene.sh`](hygiene.md). A second copy of it would be
[`0033`](../decisions/0033-shadow-enumeration-classification.md)'s shadow: derivable from the
first, growth-coupled to it, silent when the two drifted. The **messages** stay per-caller,
because *"that key is the local gate's toolchain"* and *"that key is the mdBook CI installs"*
are different sentences with different repairs. The extraction is proved faithful the cheapest
way available: `control_hygiene.sh`'s **27 rows pass across it, unchanged**.

That library carries no `TOOLBOX.md` row and no record of its own on purpose — this catalogue
lists **instruments**, things an author runs, and it is a function two of them call.

### Three outcomes, never two — and an absent `mdbook` is the third

`0` both steps ran and passed on CI's mdBook · `1` a step **ran and failed**, a real defect in
the book · `2` the gate **could not run**.

**An absent `mdbook` is `exit 2` and not a documented skip**, which was the open question the
leaf was registered with. A skip prints a **green for two steps that never ran** — `0108` §(b)'s
silent fallback in different clothes — and it would re-create, locally and on purpose, exactly
the darkness over steps 10 and 11 that `CI-GATE-HEALTH` exists to remove. The cost of refusing
was weighed rather than waved away: this gate is **opt-in at `COMMIT.md` step 11**, so a
refusal reaches an author only at the moment they were about to hand those two steps to CI,
which is precisely the moment the answer matters. `exit 2` does not say *do not push*; it says
*this gate did not run*, which is true and is actionable.

**A wrong-version `mdbook` is also `exit 2`, never silently used.** The version divergence *is*
the subject, so *"found an mdbook and ran it"* must not be reportable as *"ran the gate CI
runs"*. The version is **extracted** from `--version` output rather than string-compared
against a whole line, and a candidate that yields no version token at all is `exit 2` —
*could not determine* — never *assume it matches*.

### Where the pinned mdBook is looked for

`$ANVIL_BOOK_GATE_MDBOOK` (the control's seam, version-checked like any other candidate) →
`.cache/mdbook/<version>/bin/mdbook` (the canonical on-volume cache, exactly where the printed
repair line puts it) → `mdbook` on `PATH`, used **only** if it already reports that version.
`.cache/` is gitignored and on the repository volume, so nothing is vendored and no binary is
tracked — both forbidden by the leaf's own acceptance.

**The repair line is `cargo install`, not a release tarball, and that is measured rather than
preferred.** A per-platform tarball table would print a **dead URL on this very workstation**:
measured `2026-08-28` at v0.4.40, `x86_64-apple-darwin` and `x86_64-unknown-linux-gnu` both
return **HTTP 200** and `aarch64-apple-darwin` returns **HTTP 404**, and this host is
Darwin/arm64. A table that goes stale per host *and* per release is a worse answer than one
command that is version-exact and correct everywhere. The tarball stays named as the faster
path for whoever has a triple upstream publishes.

### `mdbook test` runs under CI's rustdoc, and that number has its own owner

`mdbook test` hands every untagged and `rust`-tagged fence to **rustdoc**, so its verdict is a
function of the toolchain as well as of the mdBook — which is the second half of the same
divergence, and the reason `.20` ran it under `rustup run` at CI's pin. The toolchain is not
re-read here: it comes from `scripts/hygiene.sh --print-toolchain`, so `ci.yml` keeps a single
authority for that number too and `CI-GATE-HEALTH.21`'s bump reaches this gate with no second
edit. An unresolvable Rust pin surfaces **the pin reader's own diagnosis**, indented — a reason
swallowed one layer down is a reason nobody acts on.

## Coverage, and what is deliberately outside it

It mirrors `ci.yml` steps 10 and 11 and nothing else. It is **not** in
`.githooks/pre-commit` and **not** in `scripts/check_doctrines.sh`: the standing CI policy is
that ordinary commits run a selected set rather than the full gate, and a book build per commit
is exactly the throughput cost that policy refuses. It is named at `COMMIT.md` **step 11**,
beside [`ci_verdict.sh`](ci-verdict.md) and [`pin_freshness.sh`](pin-freshness.md), which are
there for the same reason at the same moment.

**It is not a doctrine, for `0108` §(c)'s three grounds unchanged.** What is enforced is an
**act** — that an author ran the gate — and no check inside a clone can observe that. The
weaker proposition a doctrine could assert (*the version key is resolvable*) is already
fail-closed at the point of use: it cannot produce a false green, only a refusal by name at
`exit 2`. What is left is instrument health, which lives in a tracked control under
[`sweep_controls.py`](sweep-controls.md).

**The honest limit is the same one `0108` accepted**, and it is worth restating because this
gate is *more* skippable than the lint one: the breach is invisible to a commit that does not
run the gate, so a workflow-only edit renaming `CI_MDBOOK_VERSION` would land and the next
author to run this script would be the one to find it. The reversal trigger is the same — if
that happens and is *not* noticed before a push, register it then, from the occurrence.

## Output

A header naming the mdBook version, the binary and where it was found, and the rustdoc
toolchain; then one `PASS` / `FAIL` line per step. The last line is always
`book_gate: EXIT <n>` as **content** — same reason [`ci_verdict.sh`](ci-verdict.md) and
[`ram_guard.sh`](ram-guard.md) do it: a pipeline reports its last stage's status, so the
verdict has to survive being piped. `--print-version` and `--print-mdbook` are the exceptions
and print a **bare** value and nothing else, so a caller can capture it.
`ANVIL_HYGIENE_CI_YML=<file>` reads the version from another workflow file — the same seam
name `hygiene.sh` uses, because both readers point at one file — and
`ANVIL_BOOK_GATE_MDBOOK=<path>` replaces the binary. Both are driven by
[`control_book_gate.sh`](control-book-gate.md), which states what they do not cover.
