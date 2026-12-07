# `NO-BOOT-VOLUME-REFS`

Registered in **§10, The live ANVIL instance** of
[`DOCTRINE_ENFORCEMENT.md`](../../DOCTRINE_ENFORCEMENT.md), which carries this doctrine's
archetype, its check and a one-line summary. The check is
`scripts/check_no_boot_volume_refs.sh`.

## What it proves

no tracked file stores on or points at the boot volume — an **absolute** `/tmp/`,
`/private/tmp`, `/var/folders`, or `~/tmp/` path — and `std::env::temp_dir()` is named in
exactly one file — `src/paths.rs`, the runtime resolver (decision `0031`). **Its allow-list
is load-bearing:** policy documents keep the strings they forbid (a doctrine cannot state
what it prohibits without naming it), and `CHANGES.md` / `DEVELOPMENT_NOTES.md` are
append-only history the owner has directed must stay raw — a check that flagged them would
pressure authors into the history rewrite the project forbids. **Its leading anchor is
equally load-bearing:** the bare substring `/tmp/` also sits inside repo-*relative* paths
that are on-volume by construction — above all `target/tmp/…`, Cargo's `CARGO_TARGET_TMPDIR`
— so a banned shape counts only where a path can start (`CARGO-TMPDIR-SWEEP-REGRESSION.1`)

The check also rejects single-line `$(mktemp)` and `$(mktemp -d)` substitutions in
indexed `.sh` files. Give the call an explicit checkout-local template. This is a
lexical check of those forms. Computed locations and multiline shell syntax need
separate review.
