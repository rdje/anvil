# `ENUMERATION-PARITY`

Registered in **§10, The live ANVIL instance** of
[`DOCTRINE_ENFORCEMENT.md`](../../DOCTRINE_ENFORCEMENT.md), which carries this doctrine's
archetype, its check and a one-line summary. The check is
`scripts/check_enumeration_parity.sh`.

## What it proves

every **declared** docs/script enumeration pair is in parity with the set it mirrors —
decision `0033` (`SHADOW-ENUMERATION-SWEEP.7`). A *shadow enumeration* is a hand-maintained
list that mirrors an already-authoritative set and so falls silently out of date when that
set grows; rule (a) classifies one as **derivable ∧ growth-coupled ∧ silent**. Rust-side
pairs are held by in-crate `#[test]`s (already gated by `cargo test` + CI) — a shell
doctrine for them would be a second mechanism for one job — so this check holds **only** the
docs/script pairs, which have neither a compiler nor `cargo test`. The declared pairs: §10's
own table ↔ the `DOCTRINES` registry; `book/src/SUMMARY.md` ↔ `book/src/*.md` (mdBook
renders only what `SUMMARY.md` links, so an unlinked chapter is written and **never
rendered**); the two book chapters documenting the downstream-tool allow-list ↔ the adapter
registry; the live docs that enumerate the `--steer` category taxonomy ↔
`KnobId::category`'s match arms (`COVERAGE-STEERED-GENERATION.4c` — a stale copy there is
worse than an omission, because `--steer` *errors* on an unknown key, so a user reading a
short list simply never learns the category exists and the feature ships invisible;
`README.md` left that pair at `README-POLICY-ADOPTION.2` when the landing page stopped
enumerating knob taxonomies — decision `0033`'s R1 repair-by-deletion, not a weakening,
since the copy it guarded no longer exists); and `USER_GUIDE.md`'s CLI flag table ↔ the knob
flags `cli_overrides` projects onto `config::Overrides` (`USER-GUIDE-CLI-TABLE-SHADOW.3` —
the table's contract, recorded above it, is *exhaustive over the knobs*, so a new knob
without a row is a defect; **the set comes from the source, never from `anvil --help`**,
because a doctrine check reads the repository rather than a built binary, and because
`--help` is prose that quotes *other* commands' flags — scraping it is what made `.1` count
108 top-level flags where 107 exist and report two live `anvil hunt` options as deleted. The
extractor **strips all whitespace before matching**, and that is load-bearing rather than
tidy: `rustfmt` had already split `cli` from
`.hierarchy_registered_sibling_mixed_support_prob` across two lines, so the naive line-wise
scan reads **91 of 92** — the `PARITY-EXTRACTOR-ARM-SHAPE-GAP` defect, live, caught by a
control before it shipped); and `USER_GUIDE.md`'s **`tool_matrix` option list** ↔ the
options that binary's clap `Cli` **declares** (`USER-GUIDE-CLI-TABLE-SHADOW.6` — a *second*
binary's registry, needing its own extractor because `tool_matrix` has no `Overrides`
projection at all. **The only pair held at EXACT parity rather than coverage, and the reason
is measured, not stylistic:** `covers_fenced_set` asks *"is this id named inside the
fence?"*, and over this region that predicate is **vacuous for 10 of the 35 options** — the
gate bullets legitimately cross-reference each other, `--iverilog-compile` **eleven** times,
so deleting its own entry leaves ten matches behind and the check stays green while the
reader loses the definition. Probed both ways on the same mutated file: the coverage
predicate **passes** with the entry deleted, the bullet-head predicate **fails**. Extracting
*bullet heads* turns the shadow side into a derived set, which admits exact parity because
prose cross-references are not heads — so the three foreign tokens in the region
(`--ast-json`, `--binary`, `--language`, other tools' flags quoted correctly) cannot cry
wolf. A `long = "…"` spelling override is a **hard failure**, not a silent miss: the field
name would no longer be the flag name and the derivation would publish a confident wrong
set); `docs/TASK_TREE_INDEX.md`'s two fenced sets ↔ `docs/tasks/`
(`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.16b1`, decision `0059` — the per-member **identity
tuple** and the **node-id domain**, both at exact parity in both directions. This pair is
the one place decision `0033`'s preferred rung **R1** does not apply: the copy has to
**outlive** the set it mirrors, because a commit subject's work-unit id goes on resolving in
a closed tree's ids forever, so deleting it would make the collection unsealable. Generated
rather than hand-kept — and gated, because *being generated is not being fresh*: a file
nobody regenerates drifts with no compile error, no failing test and no runtime error, which
is rule (a) test (3) verbatim. **A twelfth doctrine was rejected here on
`feedback_full_factorization`**, the test applied rather than waved through: this subject is
already owned, unlike `TABLE-RENDER-FIDELITY`'s); and `USER_GUIDE.md`'s **`anvil hunt` flag
table** ↔ `HuntCommand` in `src/main.rs` (`USER-GUIDE-CLI-TABLE-SHADOW.7` — the **third and
last** clap registry, and the census that establishes "last" was **run**, not assumed:
`src/` holds exactly three `#[derive(Parser)]` structs, all now gated, while `anvil-mcp`
hand-parses a single `--http` with no registry to derive from and is stated out of scope
rather than left silent. `.3` had declined this table for a reason true of *pair 5's*
extractor — `HuntCommand` has no `Overrides` projection — which **pair 6 removed** one
commit earlier by reading a clap struct directly; a recorded *"we can't because X"* goes
stale the moment something removes X, and nothing re-examines it on its own. Vacuity here is
**denser** than pair 6's — **7 of 10**, because the section opens with four runnable `anvil
hunt …` examples that name the flags they demonstrate, a second and independent source of
the same failure. **Nothing was behind:** the table measured 10/10, so this pair mechanizes
rather than repairs, and says so. Pairs 6 and 7 are **two argument lists over one
`clap_struct_pair` helper**, not two copies — a fork would have to be re-taught each lesson
above one at a time); and `TOOLBOX.md`'s **instrument catalogue** ↔ `docs/toolbox/`
(`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.63b`, decisions `0098` and `0099` — exact parity
in both directions between the front door's linked rows and the member records, which is
what makes the collection's **literal table of contents** a checkable completeness proof
rather than an asserted one. R1 does not apply for the reason it did not apply to
`docs/TASK_TREE_INDEX.md`, arriving from the other side: the containment doctrine *requires*
a collection front door, so deleting the rows would trade a gated shadow for the
**incomplete direct navigation** the same doctrine fails on). **A negative control must
prove its sabotage landed.** Recorded at `.7` because it nearly cost a control: a mutation
whose `perl` substitution silently failed to match left the tree unchanged, so the check
passed — **indistinguishable from a control that failed to fire.** A control proves the
check *can* fire; the §9 vacuity probe proves it fires on the *right* input; asserting the
mutation applied proves *the experiment ran at all*. All three are needed, and only the
third is routinely skipped. *(No count is given, deliberately: a number beside a list is one
more copy of it, and decision `0033` repairs that by **deletion** rather than by gating the
count too — the script's `PAIRS` table is the authority. This cell said "the **five** live
docs" until `README-POLICY-ADOPTION.2` made it four: the anti-pattern this sentence warns
about had reappeared **inside the sentence that warns about it**.)* **Deliberately not a
shadow DETECTOR** (§9): rule (a)'s first test is a *semantic* relation between two sets, so
a syntactic detector would have to already know the pairing — and its only failure modes are
*miss* (false confidence) and *cry wolf* (and a gate that cries wolf gets deleted, taking
its real coverage with it). It therefore holds **classified pairs**, declared in the
script's `PAIRS` table. **That table is authoritative, not a shadow** — no set in the repo
enumerates "which lists shadow which sets", so test (1) fails and the mechanism does not
recurse. Every extraction is **count-floored**, because an extractor that silently matches
nothing would make the gate pass vacuously — the exact failure mode the doctrine exists to
remove.

The catalogue in `docs/archive/README.md` links each tracked archive descriptor
exactly once. The check compares the link targets with the tracked filenames
and reports missing, extra or repeated rows.
