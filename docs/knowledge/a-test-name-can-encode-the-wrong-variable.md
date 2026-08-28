---
id: a-test-name-can-encode-the-wrong-variable
title: `recursive_hierarchy_…_at_depth_5` costs **2.31×** `…_at_depth_7` — the family's cost is `branching^(depth−1)`, and branching drops 4 → 2 at depth 6, so optimising "the deep ones" targets the cheap half
answers:
  - "why is the depth-5 hierarchy test slower than the depth-7 one"
  - "which tests make tests/pipeline.rs slow"
  - "how do I find the expensive tests in a cargo test target"
  - "is anvil's test suite dominated by one test or uniformly slow"
  - "how long does tests/pipeline.rs take locally"
  - "can I use --report-time on stable rust"
  - "how much does running tests in parallel distort a timing measurement"
  - "what knob controls how big a generated hierarchy design is"
  - "how many modules does a depth-5 branching-4 design have"
  - "why did my per-test timing script report one row"
date: 2026-08-12
status: current
tags: [testing, measurement, performance, ci, hierarchy, gotcha, instrument, gate-quality]
evidence: docs/tasks/CI-GATE-HEALTH.md (`.5a`'s baseline, per-test sweep, serial re-run and the `--introspect` verification of the module counts); scripts/measure_test_cost.sh
reverify: "scripts/measure_test_cost.sh pipeline 8; echo cost-exit=$?; ./target/release/anvil --seed 42 --min-hierarchy-depth 5 --max-hierarchy-depth 5 --min-child-instances-per-module 4 --max-child-instances-per-module 4 --introspect | python3 -c 'import json,sys;d=json.load(sys.stdin);print(d[sys.argv[1]][sys.argv[2]][sys.argv[3]])' introspection design_metrics num_internal_module_occurrences; echo introspect-exit=$?   # EVERY LEG IS BEFORE THIS COMMENT: a reverify: is ONE LINE and a shell comment runs to end of line, so leg 2 was unreachable until REVERIFY-EXECUTABILITY.6c2. It now EXTRACTS the figure instead of asking a reader to find it in the JSON, and it passes every key through argv so the field carries no double quote a YAML double-quoted scalar cannot hold. PREREQUISITE, NAMED RATHER THAN SKIPPED (0113 rule -- an absent tool is a loud failure, never a silent pass): leg 2 needs cargo build --release, and exits 127 without it. LEG 1 expects recursive_hierarchy_* to DOMINATE the cost table; it runs the suite eight times and is the slow leg. LEG 2 is the point of the card and carries NO timing at all: num_internal_module_occurrences reads 341 for this depth-5 branching-4 config against 127 for the depth-7 branching-2 one, so the test name encodes depth while the cost tracks OCCURRENCES. THE STABLE CLAIM IS THAT ORDERING AND THAT RATIO, re-derived on 2026-08-28 at 341. AMENDED 2026-08-28 by REVERIFY-EXECUTABILITY.6c2 per 0056; this card prose is UNTOUCHED."
---

> **Resolved at `CI-GATE-HEALTH.5b`, and the resolution is the more useful half of this card.** The
> shape below was measured correctly and the repair was *one level below all of it*: the crate had
> **no `[profile]` section**, so the suite compiled at `opt-level = 0`. `[profile.test]
> opt-level = 2` took `tests/pipeline.rs` from **959.18 s to 76.77 s** with **no test touched**, and
> the 79.5 % concentration is gone — `book_examples` 82.69 s, `pipeline` 76.77 s, every other target
> under 0.32 s. **A measurement that says WHERE the time goes does not say WHAT to change.** The
> family analysis below stays true, and stays the right starting point if the cost ever regrows.

**`tests/pipeline.rs` is 89.0 % of the `cargo test` step, and inside it one family is 79.5 % of the
binary.** The concentration repeats at both scales. Measured at `CI-GATE-HEALTH.5a`:

| group | tests | share |
| --- | --- | --- |
| `recursive_hierarchy_*` | 50 | **79.5 %** |
| `steering_shifts_*` | 4 | 6.9 % |
| everything else | 80 | 13.6 % |

Median **6.41 s** against a mean of **34.03 s** — so it is neither one pathological test nor a
uniformly heavy suite. It is **one family**, which means the lever is a property of that family and
not a partition of the file. Local baseline for the whole binary: **959.18 s** on 12 cores, against
CI's **2,193 s** on 4 — the cost is real, not a runner artefact.

**The trap is the naming.** Every member is called `…_at_depth_N`, and cost does **not** track `N`:

| the name says | branching | module occurrences |
| --- | --- | --- |
| `depth_3` | 4 | 21 |
| `depth_4` | 4 | 85 |
| **`depth_5`** | **4** | **341** |
| `depth_6` | 2 | 63 |
| `depth_7` | 2 | 127 |

`min/max_child_instances_per_module` is **4** below depth 6 and **2** at or above it, so the tree is
`Σ bᵏ` and the test called *depth 5* costs **2.31×** the one called *depth 7*. **An author told
"reduce the expensive hierarchy tests" would start at depth 7 and save almost nothing.**

**Verify the explanation without timing, or the argument is circular.** *The slow one is slow
because it does more* identifies no knob. Run the release binary at the family's exact config and
read `num_internal_module_occurrences` from `--introspect`: **341 / 127 / 63 / 85 / 21**, matching
the model exactly and naming **branching** as the lever. Timing ranked the tests; introspection
explained them.

**Measuring it: three things that bite.**

- **`--report-time` is nightly-only.** On stable the honest per-test measurement is one process per
  test — which is what `scripts/measure_test_cost.sh` does.
- **Parallelism buys wall-clock and costs accuracy.** A `-P 8` sweep inflated the top two rows by
  **7.1 %** and **13.5 %** without reordering them. Sweep contended to find the family; re-run
  `-P 1` on what it promotes to get a number worth quoting.
- **Nothing else may touch cargo while a timing run is live** — a concurrent `cargo build` shares
  the `target/` lock. `.5a` did this to itself; the contaminated row came out *lower* than its own
  contended figure, so it stands as an upper bound. If it happens, say which way it errs.

**And the instrument must refuse to answer when it cannot.** Its first run used `xargs -I{}`, which
could not assemble a command line that long and recorded **1 of 134** rows. The count floor caught
it. A percentage computed from one row would have looked entirely plausible — the same failure shape
as [[negative-control-must-be-able-to-fail]] and [[coverage-check-vacuity]], one layer up.
