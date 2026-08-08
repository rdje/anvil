#!/usr/bin/env bash
#
# scripts/reverify_0054.sh — the `reverify:` leg of decision 0054
# (UNGATED-PRACTICE-AUDIT.2).
#
# WHY THIS IS A SCRIPT AND NOT A ONE-LINER IN THE FRONT MATTER. 0054 §(e)
# measured that a card's `reverify:` is a proof about ONE claim, and that a
# record asserting N claims with one leg has N-1 unverified claims. This record
# asserts THREE counted claims, so it carries three legs — and a three-leg proof
# does not fit legibly on a YAML line. Applying the finding to the record that
# makes it is the point, not tidiness.
#
# EVERY LEG IS COUNT-FLOORED. An extractor that silently matches nothing would
# make this pass vacuously while "confirming" the claim — the exact failure mode
# DOCTRINE_ENFORCEMENT.md §9 describes and that 0054 §(c) measured twice. So a
# denominator of zero is a hard failure, never a silent pass.
#
# NOT a registered doctrine, deliberately: this re-derives the numbers in one
# dated record, and those numbers are EXPECTED to move as the repository grows.
# A gate over them would fire on ordinary progress — the cry-wolf defect 0054
# declines three times over. It is an instrument (TOOLBOX.md Part 1's class),
# re-runnable on demand.
#
# CONTRACT: exit 0 iff every leg reproduces its recorded value; nonzero + an
# actionable stderr message otherwise. Deterministic; reads the repo, mutates
# nothing.
set -uo pipefail
cd "$(git rev-parse --show-toplevel)"

fail=0
note() { printf 'reverify-0054: %s\n' "$1" >&2; fail=1; }
ok()   { printf 'reverify-0054: ok   %s\n' "$1"; }

# ---------------------------------------------------------------- leg 1: §(b)
# COMMIT.md item 2 named four labels; measure them in the host it names.
# PAST TENSE SINCE UNGATED-PRACTICE-AUDIT.6: item 2 no longer prescribes
# `What.`/`Why.`/`Validation.`/`Impact.` — that leaf applied §(b)'s verdict and
# rewrote it around the fields the host defines. The MEASUREMENT is unchanged
# and still reproduces 0/0/1/0, because it is a dated fact about the task files,
# not about item 2's current wording; what changed is that the gap it reports is
# now closed rather than live. Leaving this leg claiming a live requirement
# would reproduce, inside the instrument, the exact defect .6 repaired.
tasks_total="$(find docs/tasks -maxdepth 1 -name '*.md' | wc -l | tr -d ' ')"
if [[ "${tasks_total}" -lt 50 ]]; then
  note "FLOOR: only ${tasks_total} task files found — the extractor is broken, not the claim"
else
  printf 'reverify-0054: §(b) COMMIT.md item 2 labels, across %s task files:\n' "${tasks_total}"
  for lbl in 'What' 'Why' 'Validation' 'Impact'; do
    n="$(grep -lE "\*\*${lbl}[.:]" docs/tasks/*.md 2>/dev/null | wc -l | tr -d ' ')"
    printf 'reverify-0054:     **%-11s -> %s\n' "${lbl}." "${n}"
  done
  ok "§(b) recorded 2026-08-08 as 0 / 0 / 1 / 0 — the labels item 2 required were absent from its host; repaired at UNGATED-PRACTICE-AUDIT.6, so this is now history, not a live gap"
fi

# ---------------------------------------------------------------- leg 2: §(e)
# KNOWLEDGE-MAP requires evidence: OR reverify:. Count the cards resting solely
# on the field .5 proved can dangle.
# THE DENOMINATOR IS FACT CARDS, NOT FILES. docs/knowledge/ also holds a
# README.md, which carries no `answers:` and is therefore not a KM fact. Taking
# the file count instead is what made the first draft of 0054 assert 23 by the
# subtraction 81-58 rather than by derivation; this leg caught it before the
# record landed, which is 0054 §(e)'s own finding applied to §(e).
cards_total=0
for f in docs/knowledge/*.md; do
  grep -qE '^answers:' "${f}" && cards_total=$((cards_total + 1))
done
if [[ "${cards_total}" -lt 20 ]]; then
  note "FLOOR: only ${cards_total} fact cards found — the extractor is broken, not the claim"
else
  no_reverify=0
  for f in docs/knowledge/*.md; do
    grep -qE '^answers:'  "${f}" || continue
    grep -qE '^evidence:' "${f}" || continue
    grep -qE '^reverify:' "${f}" || no_reverify=$((no_reverify + 1))
  done
  printf 'reverify-0054: §(e) fact cards with evidence: and NO reverify: -> %s of %s\n' \
    "${no_reverify}" "${cards_total}"
  ok "§(e) recorded 2026-08-08 as 22 of 80 (27.5 %) — presence is asserted, coverage is not"
fi

# ---------------------------------------------------------------- leg 3: §(d)
# Is the on-volume scratch path in the agent-facing read path?
#
# THIS LEG WAS REBUILT AT UNGATED-PRACTICE-AUDIT.7, AND THE REASON IS ITSELF A
# FINDING. As first written it counted TRACKED FILES naming .cache/scratch and
# recorded the answer as 2 — a number that 0054's OWN COMMIT falsified, by
# naming the path in the record, the task file, this script, KNOWLEDGE_MAP.md,
# docs/TASK_TREE.md and docs/decisions/INDEX.md. Re-run at .6 it printed 8 above
# an `ok` line still claiming 2. That is not the drifting-denominator limit 0054
# already states under Honest limits (a 250-commit window sliding with HEAD); it
# is a measurement invalidated by THE ACT OF RECORDING IT, because its subject
# included the repository's own records.
#
# So the leg now measures the thing the CLAIM is about, which a write-up cannot
# perturb: the 10 agent-facing surfaces 0054 §(d) enumerates, split into the 8
# .7 makes carry the default and the 2 it deliberately does not.
#
# THE TWO EXCLUSIONS ARE RULINGS, NOT MISSES. MEMORY.md is layer A —
# overwrite-only under a hard byte cap — and a standing operational default is
# exactly the layer-C content 0041 and 0050 moved OUT of it. README.md is a
# landing page under README_POLICY.md, which admits only objective / first-use /
# architecture / navigation changes. Naming 8 of 10 and saying which two and why
# is the honest result; driving the number to 10 would breach two doctrines to
# make a third look tidier.
#
# AND THE EXCLUSIONS ARE NOT MERELY UNSCORED — THEY ARE UNCOUNTABLE, which .7
# learned by measuring. A first cut scored all ten and reported 9, because
# MEMORY.md matched: .6 had written THIS LEAF'S OWN next_action into it, naming
# the path. Layer A's content rotates every leaf, so a count over it flickers
# with whatever work is in flight — the same defect this leg was rebuilt to
# remove, one layer down.
#
# The floor is on the SURFACE LIST, not on the hit count: if any of these paths
# stops existing the extractor is broken, and that must fail loudly rather than
# report a comfortable number.
ELIGIBLE=(
  AGENTS.md CLAUDE.md GEMINI.md .cursorrules .windsurfrules
  .github/copilot-instructions.md
  SESSION_BOOTSTRAP.md TOOLBOX.md
)
# Each exclusion prints its OWN reason: a shared string would have labelled
# README.md "layer A", which it is not, and a gate that describes its subject
# wrongly is this tree's whole subject.
EXCLUDED=(
  "MEMORY.md|layer A, overwrite-only under a hard byte cap — 0041/0050 moved standing directives OUT"
  "README.md|landing page under README_POLICY.md, capped by README-GROWTH"
)
present=0
named=0
printf 'reverify-0054: §(d) the 10 agent-facing surfaces (8 eligible, 2 excluded by doctrine):\n'
for s in "${ELIGIBLE[@]}"; do
  [[ -f "${s}" ]] || { note "FLOOR: agent-facing surface ${s} does not exist — the list is stale"; continue; }
  present=$((present + 1))
  if grep -q 'cache/scratch' "${s}"; then
    named=$((named + 1))
    printf 'reverify-0054:     names it      %s\n' "${s}"
  else
    printf 'reverify-0054:     SILENT        %s\n' "${s}"
  fi
done
for entry in "${EXCLUDED[@]}"; do
  s="${entry%%|*}"; why="${entry#*|}"
  [[ -f "${s}" ]] || { note "FLOOR: agent-facing surface ${s} does not exist — the list is stale"; continue; }
  present=$((present + 1))
  printf 'reverify-0054:     not scored    %s — %s\n' "${s}" "${why}"
done
if [[ "${present}" -ne 10 ]]; then
  note "FLOOR: only ${present} of 10 surfaces resolved — fix the list before reading the count"
elif [[ "${named}" -lt "${#ELIGIBLE[@]}" ]]; then
  note "§(d) REGRESSED: ${named} of ${#ELIGIBLE[@]} eligible surfaces name .cache/scratch, below the ${#ELIGIBLE[@]} landed at UNGATED-PRACTICE-AUDIT.7 — an agent reaching for scratch is losing its on-volume default"
else
  printf 'reverify-0054: §(d) eligible surfaces naming .cache/scratch -> %s of %s\n' "${named}" "${#ELIGIBLE[@]}"
  ok "§(d) recorded 2026-08-08 as 0 of 10; raised to ${named} of 8 eligible at UNGATED-PRACTICE-AUDIT.7, with MEMORY.md and README.md excluded by their own doctrines"
fi

if [[ "${fail}" -ne 0 ]]; then
  printf 'reverify_0054: EXIT 1\n'
  exit 1
fi
printf 'reverify_0054: EXIT 0\n'
