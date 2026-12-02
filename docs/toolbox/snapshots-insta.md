# `tests/snapshots.rs`

The six seed and configuration recipes cover a plain leaf, two recursive
hierarchies, sibling routing, parent-composed routing, and module deduplication.

`cargo test --test snapshots` builds each case twice and asserts byte equality.
For a revision comparison, run
`cargo test --test snapshots export_reproducibility_samples -- --ignored` in both
checkouts. Compare the files from `.cache/scratch/reproducibility/` with
`diff -ru` and record intended changes in the owning leaf.
