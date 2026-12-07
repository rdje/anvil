#!/usr/bin/env bash
#
# scripts/check_enumeration_parity.sh — the ENUMERATION-PARITY doctrine.
#
# DOCTRINE_ENFORCEMENT.md §3 (structural) / §4 (contract). Mechanizes decision
# 0033 (SHADOW-ENUMERATION-SWEEP) for the sites that have NEITHER a compiler NOR
# `cargo test`: a hand-maintained list in a doc or a script that mirrors a set
# which is already authoritative somewhere else, and therefore falls silently out
# of date when that set grows.
#
# Decision 0033 rule (a): a list L is a SHADOW iff all three hold —
#   (1) derivable      — a set S in the repo already enumerates the same
#                        membership and is reachable by ordinary script means;
#   (2) growth-coupled — S grows, and every growth REQUIRES a matching entry in L;
#   (3) silent         — the omission produces no compile error, no failing test,
#                        no runtime error.
# Rust-side pairs are held by in-crate #[test]s (already gated by `cargo test` per
# COMMIT.md + CI); a shell doctrine for them would be a second mechanism for one
# job (feedback_full_factorization). This check holds ONLY the docs/script pairs.
#
# It is deliberately NOT a shadow DETECTOR. Decision 0033 (c) records that as an
# honest limit: test (1) is a semantic relation between two sets, so a syntactic
# detector would have to already know the pairing — the exact human judgement the
# rule encodes — and its only failure modes are MISS (false confidence) and CRY
# WOLF (and a gate that cries wolf gets deleted, taking its real coverage with
# it). So this check holds CLASSIFIED PAIRS, declared in the PAIRS table below.
#
# The PAIRS table is itself AUTHORITATIVE under rule (a), not a shadow: no set in
# the repo enumerates "which lists shadow which sets" (test (1) fails), so the
# mechanism does not recurse. It lives in this script rather than in a separate
# data file for the same reason the DOCTRINES registry lives in the driver — one
# mechanism, no schema + parser + "does the data file exist" meta-check.
#
# Every extraction is COUNT-FLOORED. An extractor that silently matches nothing
# would make this gate pass vacuously, which is the exact failure mode the tree
# exists to remove (and EVIDENCE-BANK-DURABILITY.5's deriver already demonstrated
# once: a broken extractor reports something plausible rather than dying).
#
# Reads the repository, mutates nothing. Deterministic: no clocks, no network, no
# randomness. Not scope-aware — parity is a property of the tree, not of a change,
# so it is checked on every commit. POSIX/bash-3.2 compatible (no mapfile, no
# associative arrays).
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "${ROOT}"

fail=0
note() { printf '[enumeration-parity] %s\n' "$1" >&2; }
ok() { printf '[enumeration-parity] ok: %s\n' "$1"; }

# --- extractors -------------------------------------------------------------
#
# Each prints one token per line, sorted and de-duplicated. Each is paired with a
# floor in the PAIRS table; a result below the floor is a BROKEN EXTRACTOR, which
# is reported as a breach rather than silently passing.

# Authoritative: the doctrine ids in the driver's own DOCTRINES registry array.
extract_doctrine_registry_ids() {
  grep -oE '^  "[A-Z][A-Z0-9-]*\|' scripts/check_doctrines.sh | tr -d ' "|' | sort -u
}

# Shadow: the first column of DOCTRINE_ENFORCEMENT.md §10's live-instance table.
extract_doctrine_table_ids() {
  grep -oE '^\| `[A-Z][A-Z0-9-]*` \|' DOCTRINE_ENFORCEMENT.md | tr -d '|` ' | sort -u
}

# Authoritative: the mdBook chapters that actually exist on disk.
extract_book_chapter_files() {
  ls book/src/*.md | xargs -n1 basename | grep -vx 'SUMMARY.md' | sort -u
}

# Shadow: the chapter targets linked from book/src/SUMMARY.md's table of contents.
extract_book_summary_links() {
  grep -oE '\]\([^)]+\.md\)' book/src/SUMMARY.md | sed -E 's/^\]\(//; s/\)$//' | sort -u
}

# Authoritative: the downstream adapter ids — every `Adapter::id()` implementation
# in src/downstream/mod.rs. The trait's own declaration ends in `;` rather than
# `{`, so only the impls match. Registry membership is held on the Rust side by
# `adapter_registry_lists_the_originals_then_new_adapters`; this is the shell-side
# read of the same ids for the docs that quote them.
extract_adapter_ids() {
  grep -A1 "fn id(&self) -> &'static str {" src/downstream/mod.rs |
    grep -oE '"[^"]+"' | tr -d '"' | sort -u
}

# How many `Adapter::id()` implementations exist at all — the denominator for
# `total_or_fail`. Deliberately independent of what the id looks like.
candidate_adapter_impls() {
  grep -c "fn id(&self) -> &'static str {" src/downstream/mod.rs
}

# The ids WITHOUT `sort -u`, for the same pre-dedup totality comparison.
extract_adapter_ids_raw() {
  grep -A1 "fn id(&self) -> &'static str {" src/downstream/mod.rs |
    grep -oE '"[^"]+"' | tr -d '"'
}

# Authoritative: the steering category names in the `knob_ids!` table in
# src/ir/knob_id.rs — the third column of each row. That table is the ONLY place
# the taxonomy is defined; every prose copy of the list is a shadow of it
# (COVERAGE-STEERED-GENERATION.4c).
#
# ── WHERE THIS HAS POINTED, AND WHY IT MOVED EACH TIME ────────────────────────
# (1) `src/ir/types.rs`, `KnobId::category`'s match arms. That a doctrine check
#     had to name `types.rs` to find a steering taxonomy was the decisive
#     evidence FOR splitting that file (IR-TYPES-DECOMPOSITION).
# (2) `src/ir/knob_id.rs`, the same match arms, at IR-TYPES-DECOMPOSITION.2.
# (3) Here: the `knob_ids!` table, at COVERAGE-STEERED-GENERATION.6, which made
#     the enum + all() + name() + category() all EXPAND FROM that table (rung R1
#     of decision 0033 — retire the duplicated list rather than gate it).
#
# Repoint (3) was LOAD-BEARING, and not for the reason first assumed. The guess
# was that an extractor left on `pub fn category` would read ZERO (its body now
# holds `$category`, not literals) and trip the floor loudly. MEASURED, it reads
# the correct 8 — and that is worse. Two accidents stack:
#
#   (a) its range terminator `/^    }$/` no longer exists where it used to. The
#       macro definition closes with `    };` (semicolon) and the invocation with
#       `}` at column 0, so the range matches NEITHER and OVER-RUNS 162 lines,
#       swallowing the whole table on its way to `category_of_name`'s brace;
#   (b) `grep -oE '"[a-z]+"'` over that over-run then skips every knob NAME only
#       because each one happens to contain `_`, and no category does.
#
# So it returns the right answer for the wrong reason, and the coincidence is one
# row deep: a knob named `"probe"` makes it emit a PHANTOM category, which fails
# at every doc site for something that does not exist — the cry-wolf failure this
# file says elsewhere gets a gate deleted. Verified by probe at `.6`.
#
# The transferable rule: **a `sed` line-range whose terminator stops existing does
# not fail — it runs on and returns something plausible.** Anchor an extraction to
# a shape that cannot silently widen, and re-measure it whenever its target moves.
#
# ── WHY THE CATEGORY CAPTURE IS `[a-z0-9_]+` (PARITY-EXTRACTOR-CHARSET-GAP.1) ──
# It was `[a-z]+` until `2026-08-01`, and note what point (b) above says: the old
# extractor worked "only because each [knob name] happens to contain `_`, and no
# category does." That sentence records an accident being relied upon — and the
# rewrite fixed the over-run (a) while KEEPING the charset (b), which turned the
# noticed accident into a live silent filter.
#
# Measured at `CAPABILITY-BREADTH-EXPANSION.4b.1`: a new steering category named
# `case_qualifier` appears in **none** of the seven fenced doc sites, and this
# check reported **ok on all seven**. Not mis-read — never read, so it never
# entered the authoritative set and every assertion about it passed vacuously.
#
# **Why the count floor cannot cover this, and the general rule.** The floor is
# *shrink-coupled, not growth-coupled* (see its own note below). A charset gap
# that hides a **renamed** id shows up as a shrink and the floor trips — which is
# exactly what the adapter extractor did when probed (5 → 4, "produced 4 entries
# (floor 5)"). A charset gap that hides a **new** id is born invisible: the other
# eight still extract, the floor is satisfied, and nothing fires. Since ids are
# added far more often than renamed, **the case a floor cannot see is the common
# one.**
#
# So the rule for any extractor here: **capture the charset the SOURCE permits,
# not the charset its current members happen to use.** The name column on this
# very row already allowed `_`; the asymmetry was accidental. The adapter capture
# below is `[a-z0-9_-]+` for the same reason — no current adapter id carries a
# separator, but `iverilog-compile` is already the tool-column spelling elsewhere
# in this codebase, so the shape is not hypothetical.
#
# Both are held by a control, per DOCTRINE_ENFORCEMENT.md §9: temporarily give a
# category an `_` (or an adapter id a `-`) and this check must go RED naming it.
# Before the widening the first probe printed `ok` seven times; after it, seven
# FAILs. That difference is the whole assertion.
#
# ── WHY THIS MATCHES A WHOLE ROW (PARITY-EXTRACTOR-ARM-SHAPE-GAP.1) ───────────
# It was once `grep -oE '=> "[a-z]+"'` over the match arms, and that silently
# read **7 of 8** categories for as long as it existed: `datapath` was invisible.
# Not because the taxonomy was wrong, but because that arm's pattern is three
# `|`-joined variants, which overflows the line width, so `rustfmt` rendered it
# as a block:
#
#     KnobId::CoefficientProb | KnobId::ConstShiftAmountProb | ... => {
#         "datapath"
#     }
#
# The `=>` and the string ended up on different lines. **The regex encoded a
# source FORMATTING assumption, not a source FACT** — and nobody wrote that
# formatting; `rustfmt` chose it because the pattern got long. So the trigger was
# "a category gains enough knobs to wrap", which biased the extractor against
# exactly the categories that grow.
#
# The floor could not catch it: a floor catches "matched nothing", not "matched
# most" (7 >= 6). And `covers_set` is per-category, so a category this never
# produces is verified at NO doc site — the gate silently exempted one eighth of
# the taxonomy. (Measured at the time of the fix: all four sites did name
# `datapath`, so the docs were fine and only the gate was blind.)
#
# The table removes the hazard at its root rather than working around it:
# `rustfmt` does not format the body of this macro invocation at all, so the row
# layout is a source fact chosen by the author. Measured, not assumed — the
# longest row is 113 characters and survives `cargo fmt` untouched, well past
# rustfmt's 100-column max_width, which is precisely what it would have wrapped
# if it owned this text.
#
# The match is therefore the WHOLE row (`Ident => "name", "category";`), not a
# loose scan for quoted lowercase words. Two consequences, both wanted: a
# reshaped row produces nothing and trips the floor loudly, and a comment or a
# doc line cannot inject a phantom category, because neither can start with an
# identifier followed by `=>` — this check must fail loud, never cry wolf.
extract_steering_categories() {
  sed -n '/^knob_ids! {$/,/^}$/p' src/ir/knob_id.rs |
    sed -nE 's/^[[:space:]]*[A-Za-z0-9_]+[[:space:]]*=>[[:space:]]*"[^"]+",[[:space:]]*"([^"]+)";[[:space:]]*$/\1/p' |
    sort -u
}

# Every row of the `knob_ids!` table that LOOKS like a row — deliberately looser
# than the extraction above (an identifier followed by `=>`, nothing about the
# quoted values). It exists to be compared against the extraction: see
# `total_or_fail`. Keeping it loose is what stops that comparison being circular.
candidate_steering_rows() {
  sed -n '/^knob_ids! {$/,/^}$/p' src/ir/knob_id.rs |
    sed -nE 's/^[[:space:]]*([A-Za-z0-9_]+)[[:space:]]*=>.*$/\1/p'
}

# The extraction WITHOUT `sort -u`, so it can be counted against the candidate
# rows. Categories legitimately repeat across rows, so the totality comparison
# has to happen before dedup.
extract_steering_categories_raw() {
  sed -n '/^knob_ids! {$/,/^}$/p' src/ir/knob_id.rs |
    sed -nE 's/^[[:space:]]*[A-Za-z0-9_]+[[:space:]]*=>[[:space:]]*"[^"]+",[[:space:]]*"([^"]+)";[[:space:]]*$/\1/p'
}

# Authoritative: the CLI flags that set a KNOB — every `cli.<field>` referenced by
# `cli_overrides` in src/main.rs, the one function projecting the clap `Cli` onto
# `config::Overrides`. clap derives a flag's spelling from its field name
# (snake -> kebab), so that projection IS the mapping and no second list is needed.
#
# ── WHY THIS FUNCTION AND NOT `anvil --help` (USER-GUIDE-CLI-TABLE-SHADOW.3) ───
# Two reasons, and the first is decisive. (1) A doctrine check reads the
# REPOSITORY (DOCTRINE_ENFORCEMENT.md §4(4)); `--help` needs a built binary, which
# a fresh clone and a pre-build CI step do not have, so the gate would be skipped
# exactly where it is the backstop. (2) `--help` output is PROSE THAT CONTAINS
# FLAGS, not a flag list: ANVIL's own `Commands:` block quotes `--diff-sim` inside
# the `hunt` subcommand's description, and an audit that scraped it counted 108
# top-level flags where 107 exist (USER-GUIDE-CLI-TABLE-SHADOW.2's Correction).
#
# ── WHY `Overrides` AND NOT "every flag" ──────────────────────────────────────
# The table's contract, recorded at `.2`, is *exhaustive over the KNOBS*: a flag
# belongs iff it sets a `Config` field — equivalently, iff its value is settable
# in `--config knobs.json`. Flags that select a MODE (`--seed`, `--out`,
# `--count`, `--artifact`, `--trace`, `--introspect`, `--help`, `--version`, …)
# are documented by their own sections and must NOT be tabled. `cli_overrides` is
# precisely the knob half of that partition, so the extractor cannot drift from
# the contract: they are the same statement.
#
# ── WHY THE WHITESPACE STRIP IS LOAD-BEARING, AND IT WAS MEASURED ─────────────
# `PARITY-EXTRACTOR-ARM-SHAPE-GAP` records the rule that an extractor must never
# encode a source FORMATTING assumption, because `rustfmt` owns the layout and
# re-wraps whatever gets long. That defect is ALREADY LIVE in this function:
#
#     hierarchy_registered_sibling_mixed_support_prob: cli
#         .hierarchy_registered_sibling_mixed_support_prob,
#
# — 95 characters of field name, so `rustfmt` split `cli` from `.field`. Measured
# at `USER-GUIDE-CLI-TABLE-SHADOW.3`: the naive line-wise scan reads **91 of 92**
# and the missing one is invisible, not wrong — a silent exemption, the failure
# mode the floor below cannot see because the other 91 still satisfy it. Stripping
# ALL whitespace first removes the hazard at its root rather than widening a regex
# to accommodate one wrap: after the strip the text has no lines to depend on.
# The control is the two numbers — delete the `tr -d` and this extractor drops to
# 91, and the fenced site then passes without ever verifying that flag.
#
# ── WHAT IS DELIBERATELY OUTSIDE THE SET ──────────────────────────────────────
# `--profile` is a table row and is NOT derived here: it applies a curated preset
# in `resolve_config` rather than setting one `Overrides` field. That is fine and
# is why `covers_fenced_set` is coverage, not exact parity — the table may carry
# documented extras; what it may not do is fall BEHIND. Stated rather than
# silently absorbed: the honest limit is that a future convenience flag added
# outside `cli_overrides` would not be required by this pair.
extract_cli_knob_flags() {
  cli_overrides_body |
    grep -oE 'cli\.[a-z0-9_]+' | sed 's/^cli\.//; s/_/-/g; s/^/--/' | sort -u
}

# The body of `cli_overrides`, whitespace-stripped. Shared by the extraction and
# by its looser candidate scan so the two differ ONLY in strictness, never in
# what text they read.
cli_overrides_body() {
  sed -n '/^fn cli_overrides/,/^}$/p' src/main.rs | tr -d '[:space:]'
}

# Every `cli.` occurrence, said as loosely as it can be said — no charset, no
# field name, just the receiver. Compared against the extraction by
# `total_or_fail`, this catches a field whose spelling falls outside
# `[a-z0-9_]+` (the PARITY-EXTRACTOR-CHARSET-GAP class) rather than assuming the
# current members' spelling is a rule. Deliberately not `sort -u`: a field
# referenced twice (`factorization_level` is read from three branches) must count
# twice on both sides or the comparison is not about totality at all.
candidate_cli_overrides_refs() {
  cli_overrides_body | grep -o 'cli\.'
}

# The extraction WITHOUT `sort -u` or the kebab rewrite, for that comparison.
extract_cli_knob_flags_raw() {
  cli_overrides_body | grep -oE 'cli\.[a-z0-9_]+'
}

# --- the clap-struct reader (shared by every "docs list vs a clap struct" pair) --
#
# ANVIL has THREE clap registries — `Cli` in src/main.rs, `HuntCommand` beside it,
# and `Cli` in src/bin/tool_matrix.rs — and two of them are mirrored by a hand-kept
# list in USER_GUIDE.md. These readers are parameterised by (file, struct) rather
# than copied per pair: `feedback_full_factorization` — the pairs differ only in
# WHICH struct they read, so that difference belongs in an argument, not in a
# second copy of the extractor. A copy would also have to be re-taught every
# lesson below, one at a time, exactly as it was learned.
#
# ── WHY THE BODY DROPS DOC COMMENTS BEFORE STRIPPING WHITESPACE ───────────────
# The whitespace strip is the PARITY-EXTRACTOR-ARM-SHAPE-GAP remedy (rustfmt owns
# the layout, so never depend on lines). But these structs' doc comments QUOTE
# FLAGS — `--iverilog-compile`, `--diff-sim` and more appear inside `///` prose —
# and stripping whitespace first would weld that prose to the code around it.
# `///` is a Rust fact, not a formatting choice, so dropping those lines is safe
# in a way that depending on indentation would not be.
clap_struct_body() {
  sed -nE "/^(pub )?struct $2 [{]\$/,/^[}]\$/p" "$1" |
    grep -v '^[[:space:]]*///' |
    sed -E 's/^([[:space:]]*)pub[[:space:]]+/\1/' |
    tr -d '[:space:]'
}

# Every `#[arg(...)]<field>:` pair in that body, said as loosely as it can be said.
# Compared against the extraction by `total_or_fail`.
clap_struct_arg_tokens() {
  clap_struct_body "$1" "$2" | grep -oE '#\[arg\([^]]*\)\][A-Za-z0-9_]+:'
}

# `<attrs>|<field>` per arg, so the two readers below differ only in their filter.
clap_struct_arg_pairs() {
  clap_struct_arg_tokens "$1" "$2" |
    sed -E 's/^#\[arg\((.*)\)\]([A-Za-z0-9_]+):$/\1|\2/'
}

# The extraction. `long` must appear as its own attribute, not merely as a
# substring: a field named `along_x` under `#[arg(short)]` must not qualify.
#
# The charset is `[A-Za-z0-9_]+` because that is what a Rust field name PERMITS,
# not what today's members happen to use (PARITY-EXTRACTOR-CHARSET-GAP). Stated
# limit: a non-snake-case field would kebab-case differently than the lowercase
# rewrite below, but `cargo clippy -D warnings` already forbids one.
clap_struct_options_raw() {
  clap_struct_arg_pairs "$1" "$2" | awk -F'|' '$1 ~ /(^|,)long(,|$)/ { print $2 }'
}

clap_struct_options() {
  clap_struct_options_raw "$1" "$2" | tr 'A-Z' 'a-z' | tr '_' '-' | sed 's/^/--/' | sort -u
}

# The fields whose flag spelling is OVERRIDDEN by `long = "..."`.
#
# ── THE RENAME IS A HARD FAILURE, NOT A SILENT MISS ──────────────────────────
# clap lets an attribute override the flag spelling (`#[arg(long = "other")]`),
# and then the field name is NOT the flag name and this whole derivation is
# wrong. No field uses it today. Rather than assume that holds, the caller DIES
# on it — the alternative is deriving a confident wrong set, which is the failure
# mode every note in this file is about.
clap_struct_long_renames() {
  clap_struct_arg_pairs "$1" "$2" | awk -F'|' '$1 ~ /(^|,)long=/ { print $2 }'
}

# Shadow: the options that HEAD an item in a fenced docs list.
# doc_option_heads <file> <set-id> <item-prefix>   — `- ` for a bullet list,
# `| ` for a table row. Both are "the flag that OPENS the entry"; the prefix is
# the only difference, so it is an argument rather than a second function.
#
# ── WHY "HEADS AN ITEM" AND NOT "APPEARS IN THE FENCE" ───────────────────────
# `covers_fenced_set` asks "is this id named inside the fence?". MEASURED at
# USER-GUIDE-CLI-TABLE-SHADOW.6 and again at `.7`, that predicate is VACUOUS for
# most of both regions, because the entries legitimately cross-reference each
# other and the surrounding prose repeats them:
#
#   * the `tool_matrix` option list — vacuous for 10 of 35. `--iverilog-compile`
#     appears ELEVEN times ("(+ Icarus when `--iverilog-compile` is set)"), so
#     deleting its own entry leaves ten matches behind;
#   * the `anvil hunt` flag table — vacuous for 7 of 10, denser still, because the
#     section opens with four runnable `anvil hunt …` examples that name the flags
#     they demonstrate (`--tools` 5x, `--seeds` 5x).
#
# That is decision 0037's vacuity reproduced at FENCE scale by regions whose prose
# is GOOD — the cross-references and the examples are correct documentation. So
# the fence cannot be tightened around them; the PREDICATE has to get stricter.
# Extracting item heads makes the shadow side a derived SET rather than a
# membership question, which is strictly stronger and, measured, admits EXACT
# parity in both directions: prose and examples are never in head position, so the
# foreign tokens in these regions (`--ast-json`, `--binary`, `--language` — other
# tools' flags, quoted correctly — and `--dump-config`, an `anvil` flag shown in a
# `hunt` example) cannot cry wolf.
#
# ── WHY THE FLAG IS READ WITH A WORD BOUNDARY INSIDE THE CODE SPAN ────────────
# USER-GUIDE-CLI-TABLE-SHADOW.1 recorded this exact trap and `.6`'s first draft
# walked into it again: an entry writes `` `--out DIR` `` — flag and value share
# ONE code span — so a whole-span match reads 28 of 35 and the seven it drops are
# invisible, not wrong. The inner match takes the leading `--[a-z0-9-]+` run of
# each span, which is the boundary the source actually has. Every row of the
# `anvil hunt` table has this shape (`--seed N`, `--config <path>`, `--tools
# <list>`), so there the naive matcher would read ZERO.
#
# The leading RUN of spans is walked (` / `-separated), because two options that
# are always used together share one entry (`--skip-verilator` / `--skip-yosys`).
doc_option_heads() {
  fenced_region "$1" "$2" |
    awk -v pfx="$3" '
      index($0, pfx) == 1 && substr($0, length(pfx) + 1, 3) == "`--" {
        line = substr($0, length(pfx) + 1)
        while (match(line, /^`[^`]*`/)) {
          s = RSTART; l = RLENGTH
          span = substr(line, s + 1, l - 2)
          if (span !~ /^--[a-z0-9-]/) break
          if (match(span, /^--[a-z0-9-]+/)) print substr(span, 1, RLENGTH)
          line = substr(line, s + l)
          sub(/^ \/ /, "", line)
        }
      }' |
    sort -u
}

# --- helpers ----------------------------------------------------------------

count_of() { printf '%s\n' "$1" | grep -c . ; }

# floor_or_fail <label> <min> <list>  — a broken extractor is a breach, not a pass.
floor_or_fail() {
  local label="$1" min="$2" list="$3" n
  n="$(count_of "${list}")"
  if [ "${n}" -lt "${min}" ]; then
    note "FAIL: extractor '${label}' produced ${n} entries (floor ${min}) — the"
    note "      extractor is broken, not the enumeration. Fix the extractor in"
    note "      scripts/check_enumeration_parity.sh; do NOT lower the floor."
    fail=1
    return 1
  fi
  return 0
}

# total_or_fail <label> <candidates> <extracted> — an extractor must ACCOUNT FOR
# every item it walks. A floor only asks "did you produce enough?"; this asks
# "did you produce one per input?", which is the question that catches a SILENT
# SKIP — the defect class behind both PARITY-EXTRACTOR-ARM-SHAPE-GAP (a reshaped
# match arm) and PARITY-EXTRACTOR-CHARSET-GAP (a value outside the capture's
# charset). Neither was visible to a floor, because in both the skipped item was
# either newly added (so the count never dropped) or replaced by nothing while
# the rest still extracted.
#
# The two arguments MUST come from predicates of different strictness: the
# candidate side deliberately looser than the extraction side. If they were the
# same predicate the comparison would be circular and always pass — which is the
# vacuity this helper exists to prevent, reproduced inside the helper itself.
total_or_fail() {
  local label="$1" candidates="$2" extracted="$3" nc ne
  nc="$(count_of "${candidates}")"
  ne="$(count_of "${extracted}")"
  if [ "${nc}" -ne "${ne}" ]; then
    note "FAIL: extractor '${label}' walked ${nc} item(s) but produced ${ne} —"
    note "      it SILENTLY SKIPPED $((nc - ne)). A skipped item is invisible to"
    note "      the parity comparison, so every doc site would pass vacuously."
    note "      Fix the extractor's pattern; do NOT relax this check. Unmatched:"
    printf '%s\n' "${candidates}" | grep -c . >/dev/null
    fail=1
    return 1
  fi
  return 0
}

# equal_sets <pair> <src label> <src list> <shadow label> <shadow list>
# Exact parity in BOTH directions: a missing entry means the shadow fell behind
# the set; an extra entry means it names something that no longer exists.
equal_sets() {
  local pair="$1" src_label="$2" src="$3" shadow_label="$4" shadow="$5" missing extra
  missing="$(comm -23 <(printf '%s\n' "${src}") <(printf '%s\n' "${shadow}") | grep . || true)"
  extra="$(comm -13 <(printf '%s\n' "${src}") <(printf '%s\n' "${shadow}") | grep . || true)"
  if [ -n "${missing}" ] || [ -n "${extra}" ]; then
    note "FAIL: ${pair}"
    [ -n "${missing}" ] && note "      in ${src_label} but MISSING from ${shadow_label}: $(printf '%s' "${missing}" | tr '\n' ' ')"
    [ -n "${extra}" ] && note "      in ${shadow_label} but NOT in ${src_label}: $(printf '%s' "${extra}" | tr '\n' ' ')"
    fail=1
    return 1
  fi
  ok "${pair} ($(count_of "${src}") entries, exact parity)"
  return 0
}

# --- the fence ---------------------------------------------------------------
#
# A declared documentation site marks its enumeration with an INLINE HTML comment
# pair carrying the SET ID:
#
#     … one of the eight coarse categories — <!--enum:steer-categories-->`state`,
#     `selectors`, … `emission`<!--/enum:steer-categories--> — so one entry can …
#
# ── WHY A FENCE, AND NOT THE WHOLE FILE (decision 0037) ───────────────────────
# This check used to ask "does this file contain each id anywhere?". MEASURED at
# LIVE-DOC-REGISTRY-SHADOWS.2, that predicate was VACUOUS at 3 of its 10 sites:
# deleting the guarded enumeration outright left the check GREEN at
# book/src/api-tools.md, book/src/agent-mcp.md (both pair-3 sites — so the
# adapter pair protected NOTHING) and book/src/knobs.md, because `verilator`,
# `yosys`, `state` and `sharing` are ordinary vocabulary in the very chapters
# that list them. USER_GUIDE.md missed vacuity by one word.
#
# The transferable rule, and the reason the fix is not "declare more sites":
# **a coverage check's strength is inversely proportional to how ordinary its ids
# are as WORDS in the checked document — and they are most ordinary in exactly
# the document that documents them.** Pair 1b survived only on an accident of
# vocabulary (`MEMORY-ARCH`, `README-GROWTH` occur nowhere but their list).
#
# A proximity window (all ids within K lines) was measured and REJECTED: with the
# enumeration deleted the minimal spanning window at BOTH pair-3 sites is still
# 2 lines, and a single-id omission leaves a 6-line window at algorithm.md and 4
# at agent-mcp.md — because the explanatory prose that makes those chapters good
# sits beside the list. A heuristic whose blind spots track documentation QUALITY
# is measuring the wrong thing.
#
# ── WHY THE MARKERS ARE INLINE ────────────────────────────────────────────────
# Measured against the real sites: most enumerations live mid-paragraph, inside a
# Markdown table row, or inside a bulleted list. An HTML comment on its OWN line
# is a CommonMark HTML *block*, which interrupts a paragraph and splits a table
# or list — i.e. it would change the rendered book. Inline, it is raw inline HTML
# and renders as nothing. The fence must be invisible: a gate that forces prose
# to reflow so it stays checkable has inverted the relationship.
#
# ── WHY THE MARKER CARRIES A SET ID ───────────────────────────────────────────
# book/src/agent-mcp.md and CODEBASE_ANALYSIS.md are each declared sites for TWO
# different sets. An anonymous fence could not tell them apart.
#
# ── WHY THE FENCE IS NOT ITSELF A SHADOW (decision 0033 rule (a)) ─────────────
# It names NO members. Growing the set from 8 to 9 never requires touching a
# fence, so test (2) — growth-coupled — fails, and the repair does not introduce
# the very thing the doctrine forbids.

# fenced_region <file> <set-id> — print the text lying strictly BETWEEN the
# markers, across any number of lines. Prints nothing when the fence is absent.
# Character-scoped, not line-scoped: a marker that opens mid-line must not drag
# in the words before it, or the vacuity leaks straight back in.
fenced_region() {
  awk -v id="$2" '
    BEGIN { s = "<!--enum:" id "-->"; e = "<!--/enum:" id "-->"; inside = 0 }
    {
      line = $0
      while (length(line) > 0) {
        if (inside == 0) {
          p = index(line, s)
          if (p == 0) break
          line = substr(line, p + length(s))
          inside = 1
        } else {
          q = index(line, e)
          if (q == 0) { print line; break }
          print substr(line, 1, q - 1)
          line = substr(line, q + length(e))
          inside = 0
        }
      }
      if (inside == 1 && length(line) == 0) print ""
    }
  ' "$1"
}

# covers_fenced_set <pair> <src list> <file> <set-id> — every authoritative id
# must be named INSIDE the site's fence for that set.
#
# A missing fence is a HARD FAILURE, not a skip. That is what stops this repair
# from silently degrading back into whole-file matching the first time somebody
# reflows a chapter — and it is the same reasoning as the extractor count floors
# above: a check that matches nothing must die loudly rather than pass vacuously.
#
# ── THE PREDICATE IS A SUBSTRING MATCH, AND THAT IS AN HONEST LIMIT ──────────
# `grep -q -- "${id}"` is satisfied by any LONGER token containing the id, so a
# fence naming only `WORKFLOW-PARSER` would satisfy a registry entry
# `WORKFLOW-PARSE` while never naming it. FOUND BY A PROBE, not by reading: the
# §9 acceptance test for CI-GATE-HEALTH.7's new site coverage was first run with
# the mutation `WORKFLOW-PARSE` -> `WORKFLOW-PARSED-OUT`, and all four sites
# reported SILENT — correctly, since the id is a substring of its replacement.
# Re-running with a non-containing token made all four fire.
#
# MEASURED, so this is a statement about present risk and not permanent immunity:
# **no registered doctrine id is a substring of another** (11 ids, 0 pairs), and
# with the id genuinely deleted every declared site fires. The exposure is a doc
# that contains a SUPERSTRING of an id and not the id itself, which no site does.
#
# NOT tightened to a word-boundary match, and the reason is this file's own
# recurring lesson: several fences enclose ids inside backticks, inside prose, at
# the head of a list item and mid-sentence, so a boundary model would encode an
# assumption about SURROUNDING PUNCTUATION — the PARITY-EXTRACTOR-ARM-SHAPE-GAP
# mistake in a new place — and its failure mode would be CRY WOLF on a correct
# document, which gets a gate deleted. The looser predicate's failure mode is a
# miss that requires a superstring nobody has written. Stated rather than
# silently carried.
#
# THE TRANSFERABLE RULE, and it is why this note is here rather than in a commit
# message: **a vacuity probe must delete its subject, never rename it.** A rename
# tests the mutation you wrote; a deletion tests the predicate.
#
# Still ONE-DIRECTIONAL (coverage, not exact parity). See the dated Correction in
# decision 0037: exact parity is not uniformly available, because several fences
# must enclose list items that carry prose (`- MEMORY-ARCH — the durable memory
# invariants …`), so harvesting "the ids this region names" would also harvest
# every other backticked token in that prose and cry wolf. The reverse direction
# is in any case near-empty by policy: nothing is ever retired
# (feedback_never_retire_strategies), so "the doc names an id that no longer
# exists" is not a live failure mode in this repo. The failure that matters, and
# the one this now genuinely catches, is a doc that fell BEHIND the set.
covers_fenced_set() {
  local pair="$1" src="$2" file="$3" set_id="$4" missing="" id region
  if [ ! -f "${file}" ]; then
    note "FAIL: ${pair} — declared documentation site is missing: ${file}"
    fail=1
    return 1
  fi
  region="$(fenced_region "${file}" "${set_id}")"
  if [ -z "$(printf '%s' "${region}" | tr -d '[:space:]')" ]; then
    note "FAIL: ${pair} — ${file} has no <!--enum:${set_id}--> … <!--/enum:${set_id}--> fence"
    note "      (or the fence is empty). A declared site must mark the enumeration"
    note "      this pair checks; without it the check would silently fall back to"
    note "      matching the whole file, which decision 0037 measured as vacuous."
    fail=1
    return 1
  fi
  for id in ${src}; do
    printf '%s\n' "${region}" | grep -q -- "${id}" || missing="${missing} ${id}"
  done
  if [ -n "${missing}" ]; then
    note "FAIL: ${pair} — ${file}'s <!--enum:${set_id}--> fence does not name:${missing}"
    note "      it documents the registry, so its enumeration must name every entry."
    fail=1
    return 1
  fi
  ok "${pair} — ${file} (fenced: ${set_id}) names every entry"
  return 0
}

# clap_struct_pair <n> <src-file> <struct> <floor> <doc-file> <set-id> <prefix> <label>
# The whole "a fenced docs list mirrors a clap struct" pair, once. Pairs 6 and 7
# differ only in their arguments — `feedback_full_factorization`, and it is also
# what stops the two drifting into inconsistent strictness.
clap_struct_pair() {
  local n="$1" src="$2" strct="$3" min="$4" doc="$5" set_id="$6" pfx="$7" label="$8"
  local opts renames region

  renames="$(clap_struct_long_renames "${src}" "${strct}")"
  if [ -n "${renames}" ]; then
    note "FAIL: pair ${n} — ${src} overrides a flag spelling with"
    note "      \`long = \"...\"\` on: $(printf '%s' "${renames}" | tr '\n' ' ')"
    note "      The field name is then NOT the flag name, so this pair's derivation"
    note "      does not hold. Teach clap_struct_options_raw the override; do NOT"
    note "      drop the field."
    fail=1
    return 1
  fi

  # `total_or_fail` here holds the TOKENIZER, not the `long` filter, and the
  # distinction is what keeps it from crying wolf. Excluding a `#[arg(short)]`-only
  # or positional field is CORRECT behaviour, so comparing "args seen" against
  # "options extracted" would fire on a legitimate future field. What must never
  # differ is `#[arg(` occurrences vs `#[arg(…)]<field>:` tokens matched — a gap
  # there means the token regex silently dropped an attribute it walked past (an
  # attr value containing `]` would do it), which is the invisible-skip class.
  total_or_fail "${label} #[arg] tokenizer" \
    "$(clap_struct_body "${src}" "${strct}" | grep -o '#\[arg(')" \
    "$(clap_struct_arg_tokens "${src}" "${strct}")"

  opts="$(clap_struct_options "${src}" "${strct}")"
  # The floor is measured, tight, and NOT a shadow, by the same asymmetry the
  # pair-4 and pair-5 floors record: a floor is shrink-coupled, so one more option
  # never requires touching this number. Only *losing* options would.
  floor_or_fail "${label} declared options" "${min}" "${opts}" || return 1

  # The fence-presence check is EXPLICIT and a hard failure, exactly as in
  # `covers_fenced_set`. `equal_sets` alone would survive a deleted fence by
  # reporting every option as missing — loud, but it would blame the docs for an
  # instrument failure and send the next author to rewrite a correct list.
  region="$(fenced_region "${doc}" "${set_id}")"
  if [ -z "$(printf '%s' "${region}" | tr -d '[:space:]')" ]; then
    note "FAIL: pair ${n} — ${doc} has no <!--enum:${set_id}--> …"
    note "      <!--/enum:${set_id}--> fence (or it is empty). Without it this pair"
    note "      would degrade to matching the whole file, which decision 0037"
    note "      measured as vacuous."
    fail=1
    return 1
  fi

  equal_sets "${doc} ${label} options <-> the ${strct} struct" \
    "the ${strct} struct in ${src}" "${opts}" \
    "${doc} (fenced: ${set_id})" "$(doc_option_heads "${doc}" "${set_id}" "${pfx}")"
}

# --- PAIRS: the declared (shadow site, authoritative source, extractor) table ---
#
# Each pair below is a classified instance of decision 0033 rule (a). To add one:
# write the two extractors, give the extraction a floor, and add a block here.

# Pair 1 — DOCTRINE_ENFORCEMENT.md §10's table (shadow) mirrors the driver's
# DOCTRINES registry (authoritative). A documented-but-unregistered doctrine is
# the §11 "trust me" anti-pattern; a registered-but-undocumented one is invisible
# to the reader the standard is written for.
registry_ids="$(extract_doctrine_registry_ids)"
table_ids="$(extract_doctrine_table_ids)"
if floor_or_fail 'DOCTRINES registry ids' 5 "${registry_ids}" &&
  floor_or_fail 'DOCTRINE_ENFORCEMENT.md §10 table ids' 5 "${table_ids}"; then
  equal_sets 'DOCTRINE_ENFORCEMENT.md §10 table <-> the DOCTRINES registry' \
    'the DOCTRINES registry' "${registry_ids}" \
    'DOCTRINE_ENFORCEMENT.md §10' "${table_ids}"
fi

# Pair 1b — the four live-doc sites that publish the SAME registry as a "live
# registry" list (shadow). Found by this doctrine's own first run, and THREE OF
# THEM WERE ALREADY STALE: book/src/architecture.md, the
# docs/knowledge/doctrine-enforcement.md fact card, and CODEBASE_ANALYSIS.md all
# advertised a FOUR-doctrine registry while six were enforced. The book is the
# owner's only window into the project, a Knowledge Map card is what a future
# agent reads INSTEAD of re-deriving, and CODEBASE_ANALYSIS.md is required by
# COMMIT.md to reflect the code as it now is — so a stale one does not merely
# omit, it misinforms. Sites are named here (not discovered) for the same reason
# as pair 3.
if floor_or_fail 'DOCTRINES registry ids (live-registry sites)' 5 "${registry_ids}"; then
  covers_fenced_set 'live-registry list <-> the DOCTRINES registry' \
    "${registry_ids}" 'README.md' 'doctrine-ids'
  covers_fenced_set 'live-registry list <-> the DOCTRINES registry' \
    "${registry_ids}" 'book/src/architecture.md' 'doctrine-ids'
  covers_fenced_set 'live-registry list <-> the DOCTRINES registry' \
    "${registry_ids}" 'docs/knowledge/doctrine-enforcement.md' 'doctrine-ids'
  covers_fenced_set 'live-registry list <-> the DOCTRINES registry' \
    "${registry_ids}" 'CODEBASE_ANALYSIS.md' 'doctrine-ids'
fi

# Pair 2 — book/src/SUMMARY.md (shadow) mirrors book/src/*.md (authoritative).
# mdBook renders only what SUMMARY.md links, so an unlinked chapter is written and
# NEVER RENDERED — and the book is the owner's only window into the project.
chapter_files="$(extract_book_chapter_files)"
summary_links="$(extract_book_summary_links)"
if floor_or_fail 'book/src/*.md chapters' 20 "${chapter_files}" &&
  floor_or_fail 'book/src/SUMMARY.md links' 20 "${summary_links}"; then
  equal_sets 'book/src/SUMMARY.md <-> book/src/*.md' \
    'book/src/*.md' "${chapter_files}" \
    'book/src/SUMMARY.md' "${summary_links}"
fi

# Pair 3 — the two book chapters that document the downstream-tool allow-list
# (shadow) mirror the adapter registry (authoritative). Added by
# SHADOW-ENUMERATION-SWEEP.6, which derived every Rust-side copy of this list from
# the registry and left these two as the only copies outside it. The sites are
# NAMED here rather than discovered, because "any chapter mentioning two adapter
# ids" also matches an ordinary `--tools verilator,yosys` example — and a gate
# that cries wolf gets deleted.
#
# MEASURED at LIVE-DOC-REGISTRY-SHADOWS.2: under the old whole-file predicate
# BOTH of these sites passed with the allow-list DELETED — this pair protected
# nothing for its entire life, because `verilator` (12 further occurrences in
# api-tools.md) and `yosys` (18) are the ordinary vocabulary of a chapter about
# running those tools. The fence is what makes the pair real. See decision 0037.
adapter_ids="$(extract_adapter_ids)"
adapter_impl_count="$(candidate_adapter_impls)"
adapter_ids_raw="$(extract_adapter_ids_raw)"
total_or_fail 'downstream adapter ids' \
  "$(seq 1 "${adapter_impl_count}" 2>/dev/null)" "${adapter_ids_raw}"
if floor_or_fail 'downstream adapter ids' 5 "${adapter_ids}"; then
  covers_fenced_set 'adapter allow-list <-> the adapter registry' \
    "${adapter_ids}" 'book/src/api-tools.md' 'adapter-ids'
  covers_fenced_set 'adapter allow-list <-> the adapter registry' \
    "${adapter_ids}" 'book/src/agent-mcp.md' 'adapter-ids'
fi

# Pair 4 — the live docs that enumerate the `--steer` category taxonomy (shadow)
# mirror the `knob_ids!` table's category column (authoritative). Added by
# COVERAGE-STEERED-GENERATION.4c, which added two categories (`motifs`,
# `emission`) and found the six-name list copied into five live docs plus the
# book. A stale copy here is worse than an omission: `--steer` *errors* on an
# unknown key, so a user reading a short list simply never learns the category
# exists — the feature is delivered and invisible. The sites are NAMED rather
# than discovered, because a grep for "any file mentioning two category words"
# also matches ordinary prose about state and sharing.
#
# README.md was a fifth site until README-POLICY-ADOPTION.2 (decision 0036)
# deleted the `--steer` bullet along with the rest of `## Current CLI truth`.
# It is dropped from this pair rather than re-added to the README: under
# README_POLICY.md the landing page does not enumerate a knob taxonomy, and a
# list kept alive solely to satisfy a doctrine site would grow by one line per
# future category — the exact growth-coupling that made that file 1771 lines.
# This is decision 0033's own preferred rung: repair a shadow by DELETING it
# (R1), not by gating it forever. The four surviving sites are the canonical
# homes the policy routes this content to.
steering_categories="$(extract_steering_categories)"
# Floor re-derived from the measured count at PARITY-EXTRACTOR-ARM-SHAPE-GAP.1
# (8: state, selectors, datapath, terminals, sharing, hierarchy, motifs,
# emission). Raised from 6, which was loose enough to sit under the broken
# extractor's 7 and so never fired.
#
# A floor is NOT a shadow of the taxonomy, by decision 0033 rule (a): it is
# **shrink-coupled, not growth-coupled**. Adding a 9th category never requires
# touching this number — test (2) fails, so the three-part test fails. Only
# *removing* a category would, and that is exactly the event worth stopping to
# look at. That asymmetry is why a floor can be tightened to the real count
# without becoming the hand-maintained list the doctrine forbids.
# The site list grew from four to SEVEN at LIVE-DOC-REGISTRY-SHADOWS.3, and the
# PROCEDURE matters more than the three names: decision 0037 measured that this
# list CANNOT be derived (a threshold selector over tracked *.md fails in both
# directions at once — loose, it selects append-only history whose OLD six-name
# list is correct and may never be retro-edited under decision 0031; tight, it
# drops algorithm.md and knobs.md because their lists wrap across two lines), so
# the list is AUTHORITATIVE under decision 0033 rule (a) test (2), exactly like
# check_no_boot_volume_refs.sh's allow-list and for the same underlying reason.
# What replaced derivation is a written procedure: run the discovery selector
# over the WHOLE TREE from the authoritative set and classify EVERY candidate as
# live doc (declare) or history / incidental prose (do not). These three were
# added that way — agent-mcp.md and api-introspection.md from the repair at .1,
# CODEBASE_ANALYSIS.md:2349 from the sweep itself, which no bug report had
# surfaced. Never add a site because it turned up in a bug report.
total_or_fail 'KnobId steering categories' \
  "$(candidate_steering_rows)" "$(extract_steering_categories_raw)"
if floor_or_fail 'KnobId steering categories' 8 "${steering_categories}"; then
  covers_fenced_set 'steer categories <-> the knob_ids! table' \
    "${steering_categories}" 'book/src/algorithm.md' 'steer-categories'
  covers_fenced_set 'steer categories <-> the knob_ids! table' \
    "${steering_categories}" 'book/src/knobs.md' 'steer-categories'
  covers_fenced_set 'steer categories <-> the knob_ids! table' \
    "${steering_categories}" 'USER_GUIDE.md' 'steer-categories'
  covers_fenced_set 'steer categories <-> the knob_ids! table' \
    "${steering_categories}" 'docs/AGENT_INTROSPECTION_SCHEMA.md' 'steer-categories'
  covers_fenced_set 'steer categories <-> the knob_ids! table' \
    "${steering_categories}" 'book/src/agent-mcp.md' 'steer-categories'
  covers_fenced_set 'steer categories <-> the knob_ids! table' \
    "${steering_categories}" 'book/src/api-introspection.md' 'steer-categories'
  covers_fenced_set 'steer categories <-> the knob_ids! table' \
    "${steering_categories}" 'CODEBASE_ANALYSIS.md' 'steer-categories'
fi

# Pair 5 — USER_GUIDE.md's CLI flag table (shadow) mirrors the knob flags that
# `cli_overrides` projects onto `config::Overrides` (authoritative). Added by
# USER-GUIDE-CLI-TABLE-SHADOW.3.
#
# ── WHY IT IS A SHADOW, TEST BY TEST (decision 0033 rule (a)) ─────────────────
# (1) derivable — `cli_overrides` in src/main.rs enumerates exactly the flags that
#     set a knob, and clap derives each flag's spelling from its field name;
# (2) growth-coupled — the table's contract, recorded above it at `.2`, is
#     *exhaustive over the knobs*, so every new knob flag REQUIRES a row;
# (3) silent — measured at `1df0071`: **13** flags were absent from the whole
#     document and every gate in the repo was green.
#
# ── WHY A PAIR HERE AND NOT AN ELEVENTH DOCTRINE ──────────────────────────────
# `feedback_full_factorization` — one mechanism, never two. ENUMERATION-PARITY
# already owns "a hand-maintained docs list mirroring an authoritative set", and
# this is one. The `feedback_full_factorization` test was applied rather than
# waved through, exactly as TABLE-RENDER-FIDELITY applied it and reached the
# opposite answer: that doctrine registered separately because NO existing
# doctrine owned markdown well-formedness. This subject is already owned.
#
# ── WHY THE SET IS NOT `anvil --help` ─────────────────────────────────────────
# See the extractor's own note: a doctrine check must read the repository, not a
# built binary, and `--help` is prose that quotes other commands' flags. The two
# wrong numbers in `.1`'s audit both came from scraping it.
#
# ── ONE SITE, NOT SEVERAL, AND THE MODE FLAGS ARE NOT CHECKED ────────────────
# `README.md` no longer enumerates any knob taxonomy (decision 0036), and
# `book/src/knobs.md` is a teaching chapter documenting knobs by their `Config`
# field name, not a flag reference. Its `## CLI coverage` section WAS a second
# copy of this set; `USER-GUIDE-CLI-TABLE-SHADOW.4` DELETED it (2026-08-01) by
# decision 0033's preferred rung R1 — delete the copy, point at the reference —
# rather than declaring it a second site here, because gating a copy freezes it
# in place, which is the outcome R1 exists to avoid. So this pair still has ONE
# site by design, and now by fact: there is no second copy left to fall behind.
#
# The MODE half of the partition is deliberately ungated. It is authoritative
# under test (2), not a shadow: those flags are documented in dedicated prose
# sections, and no list of them exists anywhere — writing one so a gate could
# check it would create the shadow this doctrine removes.
cli_knob_flags="$(extract_cli_knob_flags)"
total_or_fail 'CLI knob flags' \
  "$(candidate_cli_overrides_refs)" "$(extract_cli_knob_flags_raw)"
# Floor at the count measured at `USER-GUIDE-CLI-TABLE-SHADOW.3` (92). Tight on
# purpose and NOT a shadow, by the same asymmetry the pair-4 floor records: a
# floor is shrink-coupled, so a 93rd knob never requires touching this number.
# Only *losing* knobs would — and that is the event worth stopping to look at.
if floor_or_fail 'CLI knob flags' 92 "${cli_knob_flags}"; then
  covers_fenced_set 'USER_GUIDE.md CLI flag table <-> cli_overrides' \
    "${cli_knob_flags}" 'USER_GUIDE.md' 'knob-flags'
fi

# Pair 6 — USER_GUIDE.md's `tool_matrix` option list (shadow) mirrors the options
# that binary's clap `Cli` DECLARES (authoritative). Added by
# USER-GUIDE-CLI-TABLE-SHADOW.6.
#
# ── WHY IT IS A SHADOW, TEST BY TEST (decision 0033 rule (a)) ─────────────────
# (1) derivable — the `Cli` struct in src/matrix_plan.rs enumerates exactly
#     the options that binary declares, and clap derives each spelling from the
#     field name;
# (2) growth-coupled — the list's contract, recorded above it at `.5`, is
#     *exhaustive over the declared options*, so every new option REQUIRES a bullet;
# (3) silent — measured at `9b73e80`: the book's copy of this same set was 16
#     options behind with every gate in the repo green.
#
# ── WHY A SECOND PAIR RATHER THAN WIDENING PAIR 5 ────────────────────────────
# Pair 5 holds a DIFFERENT set from a DIFFERENT registry: `cli_overrides`'s
# projection of `anvil`'s knob flags onto `config::Overrides`. This binary has no
# `Overrides` projection at all — that is precisely what `.5` measured, and why
# the knob chapter owed it zero rows. One pair per (authority, site) is what makes
# a failure message name the right file; merging them would report a
# `tool_matrix` omission against `src/main.rs`.
#
# ── WHY EXACT PARITY HERE AND COVERAGE THERE ─────────────────────────────────
# `covers_fenced_set` is one-directional because several fences must enclose list
# items carrying prose, so harvesting "the ids this region names" would also
# harvest every other backticked token. This site is the exception, MEASURED: its
# shadow side is a bullet list, so the heads extract losslessly and the prose that
# would cry wolf is not in head position. Exact parity also catches the direction
# coverage cannot — a bullet naming an option that no longer exists, which is what
# `.1` wrongly believed it had found twice.
clap_struct_pair 6 'src/matrix_plan.rs' 'Cli' 35 \
  'USER_GUIDE.md' 'tool-matrix-options' '- ' 'tool_matrix'


# Pair 7 — USER_GUIDE.md's `anvil hunt` flag table (shadow) mirrors `HuntCommand`
# in src/main.rs (authoritative). Added by USER-GUIDE-CLI-TABLE-SHADOW.7.
#
# ── WHY THIS ONLY BECAME POSSIBLE AT `.6` ────────────────────────────────────
# `.3` considered this table and declined, for a reason that was TRUE of pair 5's
# extractor: `HuntCommand` has no `Overrides` projection to derive from — its
# flags map to a `HuntRequest` assembled by `build_hunt_request`, which mixes CLI
# fields with defaults and derived values. Pair 6's reader does not need a
# projection: it reads `#[arg(…)]<field>` pairs straight off the clap struct, and
# `HuntCommand` is exactly that shape. So `.6` removed `.3`'s stated reason as a
# side effect, one commit after writing it — a recorded "we can't because X" goes
# stale the moment something removes X, and nothing re-examines it on its own.
#
# ── WHAT THIS PAIR IS AND IS NOT REPAIRING ───────────────────────────────────
# Measured at `.7`: the table is 10/10 against the struct, so nothing was behind.
# The gap was MECHANIZATION, not drift, and the honest framing matters — a leaf
# that manufactured a repair here would be inventing work. What the pair buys is
# that the NEXT `HuntCommand` option cannot ship undocumented, which is precisely
# how the other two lists fell behind while every gate stayed green.
#
# The clap built-ins are outside the set on the same derivable rule as pair 6 —
# `anvil hunt --help` is generated by the framework, not declared by the struct.
clap_struct_pair 7 'src/main.rs' 'HuntCommand' 10 \
  'USER_GUIDE.md' 'hunt-flags' '| ' 'anvil hunt'

# Pairs 8 and 9 — docs/TASK_TREE_INDEX.md (shadow) mirrors docs/tasks/
# (authoritative), on two sets: the per-member IDENTITY TUPLE and the NODE ID
# DOMAIN. Added by LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.16b1.
#
# ── WHY THE INDEX EXISTS AT ALL ──────────────────────────────────────────────
# LIVE_DOCUMENT_SIZE_CONTAINMENT.md requires a collection front door to state
# what completeness means, and offers three proofs; the middle one is "a
# generated index names its reproducible source". Since `.10b` sealed
# docs/TASK_TREE.md to one row per OPEN tree, that surface names 18 of 88
# members and states no contract for the other 70, which is the doctrine's
# "incomplete direct navigation" fail item. docs/TASK_TREE_INDEX.md is that
# index; scripts/gen_task_index.py is the reproducible source it names.
#
# ── WHY IT IS A SHADOW, TEST BY TEST (decision 0033 rule (a)) ─────────────────
# (1) derivable — `git ls-files docs/tasks` enumerates the membership and every
#     tree file declares its own status, lane and node ids;
# (2) growth-coupled — a new tree REQUIRES a new row and its ids, and a status
#     change REQUIRES a changed cell, or the index states something false;
# (3) silent — a generated file that nobody regenerates drifts with no compile
#     error, no failing test and no runtime error. Being GENERATED is not the
#     same as being FRESH: the generator is what makes the repair one command,
#     not what makes the drift visible.
#
# ── WHY GATED AND NOT DELETED (decision 0033's preferred rung R1) ─────────────
# R1 retires a copy rather than gating it. It does not apply here, and the
# reason is the whole point of the artefact: this copy has to OUTLIVE its
# source. Every commit subject carries a work-unit id that must resolve
# (MEMORY_ARCHITECTURE.md §8), and 222 of 479 governed-era commit-touch events
# resolve only in a terminal tree's file — measured at `.16b` by
# scripts/task_collection_seal_probe.py. Delete the copy and the collection can
# never seal a member; keep it ungated and it is a completeness claim nothing
# re-derives, which is the self-tick DOCTRINE_ENFORCEMENT.md §6.1 disqualifies.
#
# ── WHY A PAIR HERE AND NOT A TWELFTH DOCTRINE ───────────────────────────────
# `feedback_full_factorization` — one mechanism, never two. The test was applied
# rather than waved through, the same way TABLE-RENDER-FIDELITY applied it and
# reached the OPPOSITE answer: that doctrine registered separately because no
# doctrine owned markdown well-formedness. This subject — a docs list mirroring
# an already-authoritative set — is exactly what ENUMERATION-PARITY owns, and
# pairs 5, 6 and 7 are the same shape over three other registries.
#
# ── EXACT PARITY, IN BOTH DIRECTIONS, ON BOTH SETS ───────────────────────────
# Not coverage. Both shadow sides are machine-generated regions whose rows and
# `- ID: ` lines extract losslessly, so the prose problem that forces
# `covers_fenced_set` elsewhere does not arise — and the reverse direction is
# the one that matters most here: an index naming a member the collection no
# longer holds is precisely the stale front door this artefact exists to
# prevent.
#
# ── THE ONE DUPLICATED FACT, AND WHY IT IS SELF-DETECTING ────────────────────
# `TEMPLATE.md` is excluded here, in the generator (which reads the exclusion
# from docs/live-doc-registry.json's part selector) and in
# scripts/task_collection_seal_probe.py. Three copies of one contract fact —
# but a divergence CANNOT be silent: change the registry and the generated file
# changes, so these two extractors disagree and this pair FAILS by name. The
# reason the exclusion exists is in the registry: TEMPLATE.md IS the per-part
# contract in executable form, so holding it to the per-part budget is circular.
#
# ── AFTER AN ARCHIVE TRANSITION, THIS PAIR MUST BE TAUGHT THE ARCHIVE ────────
# The authoritative side reads live files only. When `.16b2` seals a member out
# of the collection, the index must keep its row and its ids while the file is
# gone, so this extractor stops being total and the pair FAILS — loudly, in the
# commit that performs the seal, which is exactly the fail-closed behaviour a
# transition needs. Widen it to `live ∪ sealed` there; do not weaken it here.

# Authoritative: one identity tuple per member of docs/tasks/, in the order the
# index publishes — TREE|status|lane|nodes|state|continuation. Node count is UNIQUE
# declared ids, matching the generator's own de-duplication rather than a line count.
#
# THE CONTINUATION FIELD IS THE ROLLOVER LINK, IN BOTH DIRECTIONS
# (LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.16b3a, decision 0062). A sealed tree's
# Metadata names its `- Successor:` and its successor's names `- Continues:`; both
# land in this ONE cell. Only the first backticked token is taken: both fields carry
# prose after the id, and a link that lives in prose is a link nothing re-derives.
#
# A ONE-DIRECTIONAL LINK DOES NOT FAIL THIS PAIR, and the sentence that said it did
# stood here and in scripts/gen_task_index.py until REVERIFY-EXECUTABILITY.6c2. The
# two sides ARE read by two independent implementations — this sed and that file's
# regex — which is a real cross-check and not a self-comparison. What defeated it is
# that both implementations carried the SAME narrow pattern, so a member neither can
# read is absent from both and they agree. Two independent readers of one wrong
# predicate agree exactly as loudly as two correct ones. The row that actually caught
# it is scripts/control_task_index.py M1, which requires the two directions to name
# EACH OTHER; that control is not registered, and it had been red unobserved because
# the only reverify: that runs it was written after its field's comment.
#
# THE OPTIONAL `[` therefore admits the MARKDOWN-LINK form a member may legitimately
# write — `- Continues: [`X`](X.md) — …`, which navigates for a human reader and is
# what LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5 has written since 421d101.
extract_task_collection_identity() {
  local f tree status lane nodes cont back fwd
  for f in $(git ls-files docs/tasks | grep '\.md$' | grep -vx 'docs/tasks/TEMPLATE.md'); do
    tree="$(basename "${f}" .md)"
    status="$(sed -nE 's/^- Status: `([a-z_]+)`.*/\1/p' "${f}" | head -1)"
    # The lane is unwrapped exactly as task_tree_digest._unwrap does it: 48 of the
    # 88 tree files write the value inside backticks and 40 write it bare, both
    # legal under the template, and layer-B records are never retro-edited to
    # agree. Reading one shape only would report 48 phantom mismatches.
    lane="$(sed -nE 's/^- Roadmap lane: (.*)$/\1/p' "${f}" | head -1 \
      | sed -E 's/^`(.*)`$/\1/')"
    nodes="$(sed -nE 's/^- ID: `([A-Z][A-Z0-9-]+(\.[0-9A-Za-z-]+)*)`.*/\1/p' "${f}" \
      | sort -u | grep -c .)"
    back="$(sed -nE 's/^- Continues: \[?`([A-Z][A-Z0-9-]*)`.*/continues `\1`/p' "${f}" | head -1)"
    fwd="$(sed -nE 's/^- Successor: \[?`([A-Z][A-Z0-9-]*)`.*/successor `\1`/p' "${f}" | head -1)"
    if [ -n "${back}" ] && [ -n "${fwd}" ]; then cont="${back}; ${fwd}"
    elif [ -n "${back}${fwd}" ]; then cont="${back}${fwd}"
    else cont='—'
    fi
    printf '%s|%s|%s|%s|live|%s\n' "${tree}" "${status:-?}" "${lane:-?}" "${nodes}" "${cont}"
  done | sort -u
}

# Shadow: the same tuple, rebuilt from the index's fenced identity table. The
# header and delimiter rows carry no backticked first cell, so they drop out.
# Lane and continuation are matched as `[^|]*` rather than `.*`: a cell cannot
# contain an unescaped pipe without breaking the table (TABLE-RENDER-FIDELITY owns
# that), and two greedy groups in one row pattern is a shape that silently
# mis-splits the day a seventh column is added.
extract_task_index_identity() {
  fenced_region docs/TASK_TREE_INDEX.md 'task-tree-identity' \
    | sed -nE 's/^\| `([^`]+)` \| `([^`]+)` \| ([^|]*) \| ([0-9]+) \| \[([a-z]+)\]\([^)]*\) \| ([^|]*) \|$/\1|\2|\3|\4|\5|\6/p' \
    | sort -u
}

# Authoritative: every node id docs/tasks/ declares — the domain in which a
# commit subject's work-unit id and four registry checks' owner ids resolve.
# The pattern is live_doc_inventory.LEAF_ID_RE said in `sed`.
extract_task_collection_node_ids() {
  git ls-files docs/tasks | grep '\.md$' | grep -vx 'docs/tasks/TEMPLATE.md' \
    | xargs sed -nE 's/^- ID: `([A-Z][A-Z0-9-]+(\.[0-9A-Za-z-]+)*)`.*/\1/p' | sort -u
}

# Shadow: the same domain, from the index's fenced id section — WHEREVER THE
# GENERATOR CURRENTLY PUTS IT. It is emitted in the declaring files' own
# `- ID: ` syntax, so ONE pattern reads both sides.
#
# THE SET IS NOW A UNION OVER THE EMITTED SET, and reading it as one set is a
# requirement rather than a convenience: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.24`'s
# acceptance forbids sharding by anything these pairs cannot still read as ONE
# set, "or the completeness proof degrades to a per-shard claim nobody joins."
# Decision `0080` moved the domain into a trie of bounded shards under
# `docs/TASK_TREE_INDEX-shards/`; the ROOT still carries the fence inline when a
# repository's whole domain fits one file, so BOTH shapes are read — the same
# choice `km_shard_boundary_probe.rows_of` makes for the map, and for the same
# reason: a generator that emits two shapes must not be read by an extractor
# that knows only the current one.
#
# `git ls-files` rather than a glob over the directory, because an untracked
# stray is not part of the committed set (`0074`'s universe rule). The extractor
# needs no floor of its own: the existing `floor_or_fail` below already refuses
# an empty read, and the pair's own `equal_sets` catches a shard whose fence went
# missing — its ids stop appearing on this side while the collection still
# declares them, which is a NAMED difference rather than a silent zero.
extract_task_index_node_ids() {
  local f
  for f in docs/TASK_TREE_INDEX.md \
    docs/TASK_TREE_INDEX-shards/*.md; do
    [ -f "${f}" ] && fenced_region "${f}" 'task-node-ids'
  done | sed -nE 's/^- ID: `([A-Z][A-Z0-9-]+(\.[0-9A-Za-z-]+)*)`.*/\1/p' | sort -u
}

# Both floors are DERIVED and shrink-coupled, so neither is itself a shadow (the
# asymmetry pairs 4 and 5 record): a new tree never requires touching them, only
# LOSING trees would. 2 is the collection's size on 2026-05-14, its first day;
# every tree declares at least its own root except the one investigation record
# that declares none, so the id floor is the member floor and not a count.
task_identity="$(extract_task_collection_identity)"
task_index_identity="$(extract_task_index_identity)"
if floor_or_fail 'docs/tasks/ member identity tuples' 2 "${task_identity}" &&
  floor_or_fail 'docs/TASK_TREE_INDEX.md identity rows' 2 "${task_index_identity}"; then
  equal_sets 'docs/TASK_TREE_INDEX.md member rows <-> docs/tasks/' \
    'docs/tasks/ (git ls-files + each tree file)' "${task_identity}" \
    'docs/TASK_TREE_INDEX.md (fenced: task-tree-identity)' "${task_index_identity}"
fi

task_ids="$(extract_task_collection_node_ids)"
task_index_ids="$(extract_task_index_node_ids)"
if floor_or_fail 'docs/tasks/ declared node ids' 2 "${task_ids}" &&
  floor_or_fail 'docs/TASK_TREE_INDEX.md node id domain' 2 "${task_index_ids}"; then
  equal_sets 'docs/TASK_TREE_INDEX.md node id domain <-> docs/tasks/' \
    'docs/tasks/ (declared `- ID:` nodes)' "${task_ids}" \
    'docs/TASK_TREE_INDEX.md (fenced: task-node-ids)' "${task_index_ids}"
fi

# Pair 10 — DEVELOPMENT_NOTES_INDEX.md + its shards (shadow) mirror
# DEVELOPMENT_NOTES.md's own top-level sections (authoritative). Added by
# LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.4c2.
#
# ── WHY THE INDEX EXISTS AT ALL ──────────────────────────────────────────────
# LIVE_DOCUMENT_SIZE_CONTAINMENT.md's rolling_ledger row requires a "bounded
# index", and its front-door clause says what one must PROVE: a literal table of
# contents, a generated index naming its reproducible source, or an explicit
# query contract. DEVELOPMENT_NOTES.md had NONE of the three — its only declared
# reader route was SESSION_BOOTSTRAP.md's Tier-3 `grep by topic`, which is a
# route and not a contract. DEVELOPMENT_NOTES_INDEX.md is that index;
# scripts/gen_dev_notes_index.py is the reproducible source it names.
#
# ── WHY IT IS A SHADOW, TEST BY TEST (decision 0033 rule (a)) ─────────────────
# (1) derivable — the section set is `^## ` over the ledger, fence-masked, which
#     is the registry's own part selector executed;
# (2) growth-coupled — COMMIT.md step 4 mandates a new entry on five named
#     triggers, and every one adds a member the index must name;
# (3) silent — a generated file nobody regenerates drifts with no compile error,
#     no failing test and no runtime error. Being GENERATED is not being FRESH.
#
# ── WHY GATED AND NOT DELETED (decision 0033's preferred rung R1) ─────────────
# R1 retires a copy rather than gating it, and it does not apply: the copy is
# the completeness CONTRACT itself. Delete it and the doctrine clause is unmet
# again; keep it ungated and it is a completeness claim nothing re-derives,
# which is the self-tick DOCTRINE_ENFORCEMENT.md §6.1 disqualifies.
#
# ── WHY A PAIR HERE AND NOT A THIRTEENTH DOCTRINE ────────────────────────────
# `feedback_full_factorization` — one mechanism, never two. This subject — a
# generated docs list mirroring an already-authoritative set — is exactly what
# ENUMERATION-PARITY owns, and pairs 8 and 9 are the same shape over the task
# collection.
#
# ── FENCE-MASKED ON THE AUTHORITATIVE SIDE, AND THAT IS NOT DECORATION ───────
# live_doc_inventory._parts strips fenced blocks before splitting on headings,
# so a `##` inside a code fence is an EXAMPLE and not a member. An extractor
# that counted one would disagree with the authority it mirrors and would cry
# wolf on the first fenced example anyone pastes into the ledger. FENCE_RE is
# `^\s*(```|~~~)`, said here in awk.
#
# ── AFTER -3.4b RE-DEPTHS THE SELECTOR, THIS EXTRACTOR MUST BE TAUGHT IT ─────
# 0091 rules that -3.4b descends to level 3 inside NON-DATED sections only,
# taking parts 300 → 462. The generator absorbs that by reading the selector;
# this side re-derives independently and must be widened in the SAME commit —
# loudly, because until it is, the two sides disagree and the commit FAILS.
# That is the same named cost pairs 8 and 9 carry for an archive transition,
# and the same fail-closed direction.
#
# ── EXACT PARITY, IN BOTH DIRECTIONS ─────────────────────────────────────────
# Both sides are machine-extractable in full: a heading line and a `- Section: `
# line each yield their name losslessly, so the prose problem that forces
# `covers_fenced_set` elsewhere does not arise. The reverse direction matters
# most: an index naming a section the ledger no longer holds is precisely the
# stale front door this artefact exists to prevent.

# Authoritative: every top-level section DEVELOPMENT_NOTES.md declares, masked
# exactly as _parts masks, with the heading text stripped exactly as _parts
# strips it.
extract_dev_notes_sections() {
  awk '
    /^[ \t]*(```|~~~)/ { fenced = !fenced; next }
    fenced { next }
    /^## / { s = substr($0, 4); gsub(/^[ \t]+|[ \t]+$/, "", s); print s }
  ' DEVELOPMENT_NOTES.md | sort -u
}

# Shadow: the same set, from the UNION of every fenced region the generator
# emits — the root plus its materialized shards. Combining them checks the
# entire set of sections regardless of shard boundaries. The index is generated
# locally and is ignored by Git. Index entries inside a
# fence carry no `- Section: ` prefix, so an internal trie node contributes
# nothing here — which is correct: it names no member.
extract_dev_notes_index_sections() {
  local f
  for f in DEVELOPMENT_NOTES_INDEX.md \
    DEVELOPMENT_NOTES_INDEX-shards/*.md; do
    [ -f "${f}" ] && fenced_region "${f}" 'dev-notes-sections'
  done | sed -nE 's/^- Section: (.*)$/\1/p' | sort -u
}

# The floor is DERIVED and shrink-coupled, so it is not itself a shadow: a new
# entry never requires touching it, only LOSING entries would. 6 is the minimum
# top-level section count this file has ever had, measured fence-masked over all
# 460 revisions that touched it — its first revision, 5f6022f46.
dn_sections="$(extract_dev_notes_sections)"
dn_index_sections="$(extract_dev_notes_index_sections)"
if floor_or_fail 'DEVELOPMENT_NOTES.md top-level sections' 6 "${dn_sections}" &&
  floor_or_fail 'DEVELOPMENT_NOTES_INDEX.md named sections' 6 "${dn_index_sections}"; then
  equal_sets 'DEVELOPMENT_NOTES_INDEX.md sections <-> DEVELOPMENT_NOTES.md' \
    'DEVELOPMENT_NOTES.md (fence-masked `## ` headings)' "${dn_sections}" \
    'DEVELOPMENT_NOTES_INDEX.md + shards (fenced: dev-notes-sections)' "${dn_index_sections}"
fi

# Pair 11 — TOOLBOX.md's instrument catalogue (shadow) mirrors docs/toolbox/
# (authoritative). Added by LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.63b, which
# moved the catalogue's member records out of the front door under decisions 0098
# and 0099.
#
# ── WHY IT IS A SHADOW, TEST BY TEST (decision 0033 rule (a)) ─────────────────
# (1) derivable — `git ls-files docs/toolbox` enumerates the membership;
# (2) growth-coupled — a new instrument REQUIRES a member record AND a catalogue
#     row, and a retired one requires both to go, or the front door states
#     something false;
# (3) silent — a member with no row is invisible to every other check: it is a
#     well-formed markdown file that nothing links, and a row naming a departed
#     member renders as a dead link that `BOOK-LINK-TARGETS` does not reach
#     (that doctrine's subject is book/src, stated in its own row of §10).
#
# ── WHY GATED AND NOT DELETED (decision 0033's preferred rung R1) ─────────────
# R1 retires a copy rather than gating it, and it does not apply: this "copy" is
# the collection's front door, and the containment doctrine requires one — "a
# collection front door must state what completeness means", of which a LITERAL
# TABLE OF CONTENTS is the first of the three proofs it names. Deleting the rows
# would leave the members reachable only by listing a directory, which is the
# doctrine's own "incomplete direct navigation" fail item. So the rows stay and
# the parity is what makes the completeness claim checkable rather than asserted
# — docs/live-doc-registry.json's `toolbox-members` record names this pair.
#
# ── WHY A PAIR HERE AND NOT A THIRTEENTH DOCTRINE ────────────────────────────
# `feedback_full_factorization` — one mechanism, never two. The subject is a docs
# list mirroring an already-authoritative set, which is exactly what
# ENUMERATION-PARITY owns; pairs 8/9 and 10 are the same shape over two other
# collections.

# Authoritative: one file per catalogued instrument.
extract_toolbox_members() {
  git ls-files docs/toolbox | grep '\.md$' | xargs -n1 basename | sort -u
}

# Shadow: the member each catalogue row LINKS. A row's first cell is the whole
# instrument label wrapped in ONE link, so a single pattern reads every row —
# and a row that names an instrument WITHOUT linking it extracts nothing and
# therefore fails parity rather than passing quietly.
extract_toolbox_catalogue_rows() {
  sed -nE 's@^\| \[[^]]*\]\(docs/toolbox/([^)]+)\).*@\1@p' TOOLBOX.md | sort -u
}

# The floor is DERIVED and shrink-coupled, so it is not itself a shadow: a new
# instrument never requires touching it, only losing 42 of them would. 40 is
# half the member count this collection was created with.
tb_members="$(extract_toolbox_members)"
tb_rows="$(extract_toolbox_catalogue_rows)"
if floor_or_fail 'docs/toolbox/ member records' 40 "${tb_members}" &&
  floor_or_fail "TOOLBOX.md catalogue rows" 40 "${tb_rows}"; then
  equal_sets 'TOOLBOX.md catalogue <-> docs/toolbox/' \
    'docs/toolbox/ (git ls-files)' "${tb_members}" \
    'TOOLBOX.md (linked catalogue rows)' "${tb_rows}"
fi

# Pair 12 — DOCTRINE_ENFORCEMENT.md §10's registry table (shadow) mirrors
# docs/doctrines/ (authoritative). Added by
# LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.65, which moved §10's member records
# out of the portable standard under decisions 0098, 0099 §(g) and 0100.
#
# ── WHY IT IS A SECOND PAIR AND NOT A WIDENING OF PAIR 1 ─────────────────────
# Pair 1 holds the same table against the DOCTRINES registry array on the
# DOCTRINE ID. This holds it against the member FILES on the record link. The
# two sets are different objects with different authorities — the driver decides
# which doctrines exist, the filesystem decides which records exist — and a
# single pair could satisfy neither: an id with a row but no record passes pair
# 1, and a record for an unregistered id passes nothing at all today.
#
# ── WHY IT IS A SHADOW, TEST BY TEST (decision 0033 rule (a)) ─────────────────
# (1) derivable — `git ls-files docs/doctrines` enumerates the membership;
# (2) growth-coupled — registering a doctrine REQUIRES a record and a row;
# (3) silent — a record nothing links is a well-formed file no reader reaches,
#     and a row naming a departed record renders as a dead link that
#     BOOK-LINK-TARGETS does not reach (its subject is book/src).
#
# ── THE FIRST CELL IS DELIBERATELY NOT THE LINK ──────────────────────────────
# `extract_doctrine_table_ids` above reads the id out of the row's FIRST cell as
# a bare `­`ID`­` token, so wrapping it in a link would break pair 1 silently —
# the extractor would match nothing and the FLOOR would fire, which is the loud
# failure, but the repair would then be two extractors instead of one. The link
# therefore lives at the END of the `Proves` cell, and this extractor reads it
# there.

# Authoritative: one file per registered doctrine.
extract_doctrine_records() {
  git ls-files docs/doctrines | grep '\.md$' | xargs -n1 basename | sort -u
}

# Shadow: the record each §10 row links.
extract_doctrine_table_records() {
  sed -nE 's@^\| `[A-Z][A-Z0-9-]*` \|.*\]\(docs/doctrines/([^)]+)\).*@\1@p' \
    DOCTRINE_ENFORCEMENT.md | sort -u
}

# The floor is the same DERIVED, shrink-coupled 5 pair 1 uses: this repository has
# never had fewer than five registered doctrines, and a new one never requires
# touching the number.
dr_records="$(extract_doctrine_records)"
dr_rows="$(extract_doctrine_table_records)"
if floor_or_fail 'docs/doctrines/ records' 5 "${dr_records}" &&
  floor_or_fail 'DOCTRINE_ENFORCEMENT.md §10 record links' 5 "${dr_rows}"; then
  equal_sets 'DOCTRINE_ENFORCEMENT.md §10 <-> docs/doctrines/' \
    'docs/doctrines/ (git ls-files)' "${dr_records}" \
    'DOCTRINE_ENFORCEMENT.md §10 (linked rows)' "${dr_rows}"
fi

# Pair 13 — the archive catalogue gives each tracked descriptor one link.
archive_members="$(git ls-files -- ':(glob)docs/archive/*.md' |
  sed -e '/^docs\/archive\/README\.md$/d' -e 's@^docs/archive/@@' | sort -u)"
archive_rows="$(fenced_region docs/archive/README.md archive-descriptors |
  sed -nE '/^[[:space:]]*\|[[:space:]]*(Descriptor|:?-+:?)[[:space:]]*\|/d; /^[[:space:]]*\|/p')"
archive_links="$(printf '%s\n' "${archive_rows}" |
  sed -nE 's@^[[:space:]]*\|[[:space:]]*\[[^]]+\]\(([^)]+)\)[[:space:]]*\|.*@\1@p' | sort)"
if floor_or_fail 'docs/archive/ descriptors' 1 "${archive_members}" &&
  total_or_fail 'docs/archive/README.md catalogue links' "${archive_rows}" "${archive_links}"; then
  archive_duplicates="$(printf '%s\n' "${archive_links}" | uniq -d)"
  if [ -n "${archive_duplicates}" ]; then
    note "FAIL: docs/archive/README.md catalogue repeats links to: $(printf '%s' "${archive_duplicates}" | tr '\n' ' ')"
    fail=1
  else
    equal_sets 'docs/archive/README.md catalogue <-> docs/archive/ descriptors' \
      'tracked archive descriptors' "${archive_members}" \
      'docs/archive/README.md catalogue' "${archive_links}"
  fi
fi

# --- verdict ----------------------------------------------------------------
if [ "${fail}" -ne 0 ]; then
  note "one or more declared enumeration pairs are out of parity — commit blocked."
  note "See decision 0033 (docs/decisions/0033-shadow-enumeration-classification.md)"
  note "and docs/tasks/SHADOW-ENUMERATION-SWEEP.md. Fix the SHADOW to match the"
  note "authoritative set; never fix the set to match the shadow."
  exit 1
fi

ok "all declared enumeration pairs are in parity"
exit 0
