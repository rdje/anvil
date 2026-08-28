# `scripts/hygiene.sh`

Catalogued under **6. Gate quality** of [`TOOLBOX.md`](../../TOOLBOX.md) Part 1, which
carries this instrument's one-line summary and its invocation.

## What it pinpoints

**A local hygiene verdict that is not CI's verdict** — the E3/E4 divergence
[`0107`](../decisions/0107-cis-lint-toolchain-is-pinned-and-it-is-a-second-pin-not-the-msrv.md)
left open. `CI-GATE-HEALTH.19` pinned `ci.yml`'s `CI_RUST_TOOLCHAIN` after the first CI run
ever to reach the clippy step went red on **9** instances of a lint this workstation's
toolchain does not have — a red nobody caused, on a tree that had not moved. The pin makes
CI's verdict *reproducible*; it does not make anyone *use* it. `cargo clippy` on a developer's
default toolchain is a different lint set from `cargo clippy` on CI's, and a number an author
must remember to pass is discipline, not a mechanism — `DOCTRINE_ENFORCEMENT.md` §1 is
explicit that an unchecked rule is a suggestion.

So this script **is** the local hygiene command `COMMIT.md` step 1 names, and it selects its
toolchain by **reading `ci.yml`**. E3 and E4 run the same clippy with the same lints, and
`CI-GATE-HEALTH.21`'s bump reaches both with one edit.

**One authority for the number.** `ci.yml` is the only place the toolchain is written; this
script reads it and never copies it (`feedback_full_factorization` — one mechanism, never
two). A copy here would be [`0033`](../decisions/0033-shadow-enumeration-classification.md)'s
shadow on all three counts: derivable, growth-coupled, and silent when it fell behind.

**A repo-root `rust-toolchain.toml` is the other form of this binding, and it is refused
twice on two different measured grounds.** `.19`: `dtolnay/rust-toolchain` installs with
`rustup default`, rustup's *lowest*-precedence selector, and a repo-root toolchain file beats
it — so the file would silently supersede `release.yml`'s deliberate MSRV pin. `.22`: rustup
resolves a repo-root toolchain file for **every** cargo invocation under the root, so it
re-aims all **three** workflows, two of which have no oracle a clone can read
([`0057`](../decisions/0057-the-un-bypassable-layer-is-unobserved-by-construction.md)).
Reading the pin is strictly narrower and strictly stronger: it binds the **gate** rather than
the shell — a toml pins which rustc a command uses and never that the command is run — and
its blast radius on `release.yml` and `action-selftest.yml` is **zero**.

**Three outcomes, never two.** `0` every selected step ran and passed · `1` a step **ran and
failed**, a real defect in the tree · `2` the gate **could not run** — no pin, an unreadable
pin, no `rustup`, or the pinned toolchain / a component not installed. The third is the
acceptance the owning leaf was registered with: a **silent fallback** to the default toolchain
would reinstate the exact divergence the script removes, and would do it while printing a
green. `TOOLBOX.md` §6 records what exit-code conflation has already cost here.

**A missing toolchain is named and actionable, never a stack trace.** The refusal prints the
`rustup toolchain install <pin>` and `rustup component add clippy rustfmt --toolchain <pin>`
lines that fix it, and the refusal is **layered**: the toolchain test and the component test
each refuse on their own ground, which
[`control_hygiene.sh`](control-hygiene.md)'s `Z2` had to mutate both of to get past.

**The pin is read from the AST, not loaded.** `Psych.parse_stream` constructs no Ruby objects,
so the reader behaves identically on the system ruby 2.6 that ships with macOS and on a modern
ruby where `YAML.load` is `safe_load` with a different permitted-class set — the same choice,
for the same reason, as [`check_workflow_parse.sh`](../doctrines/workflow-parse.md). Only the
**first document's top-level `env:`** is read: a pin moved into a job or a matrix is a
*missing* pin here, loudly, rather than a silently different one.

## Coverage, and what is deliberately outside it

CI's toolchain-sensitive steps are `fmt`, `clippy` and `cargo test`. The first two are the
default here because their verdict is a pure function of the toolchain's lint and style set —
that is the class that actually diverged. `cargo test` is behind **`--with-tests`** because it
is the expensive one and its divergence class is a compile break rather than a lint set; run
it before a push (`COMMIT.md` step 11). The mdBook steps are **not** covered at all: they need
`mdbook` on `PATH`, which this gate does not require.

**Running both toolchains costs no rebuild, and that was measured rather than assumed.** A
toolchain-scoped `CARGO_TARGET_DIR` was drafted for this script and then **refused, because
the problem does not exist**: cargo's unit hash already includes the rustc version, so `1.95.0`
and `1.98.0` artifacts coexist in one `target/` and neither invalidates the other. Alternating
the two toolchains twice measured `0.07 s / 0.11 s / 0.09 s / 0.10 s` — no `Checking` line in
any of the four. A warm full run of this gate is **0.67 s**.

## Output

A header naming the pin and the file it came from, the resolved `rustc --version`, then one
`PASS` / `FAIL` line per step. The last line is always `hygiene: EXIT <n>` as **content** —
same reason [`ci_verdict.sh`](ci-verdict.md) and [`ram_guard.sh`](ram-guard.md) do it: a
pipeline reports its last stage's status, so the verdict has to survive being piped.
`--print-toolchain` is the exception and prints the **bare** toolchain name and nothing else,
so a caller can capture it. `ANVIL_HYGIENE_CI_YML=<file>` reads the pin from another workflow
file; it is the seam [`control_hygiene.sh`](control-hygiene.md) drives, and what it does not
cover is stated there.
