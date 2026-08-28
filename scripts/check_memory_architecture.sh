#!/usr/bin/env bash
#
# Single source of truth for ANVIL's memory-architecture invariants.
# Called by .githooks/pre-commit and by CI.
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "${ROOT_DIR}"

# The line axis. RAISED 50 -> 256 AT DECISION 0070, and the reason is consistency
# rather than generosity: once the byte cap became 32,768 B (one-call readability),
# a 50-line cap would have bound at ~12 KB — making the LINE axis the tight limit by
# accident, which is the very thing 0070 removes. A read tool truncates on bytes and
# tokens, never on lines, so the line axis cannot be derived from the same property;
# it is set at 32,768 / 128 B-per-line = 256, using a density deliberately BELOW this
# file's demonstrated ~224 B/line so the BYTE axis is the one that binds.
# EXPECT THIS AXIS TO READ VESTIGIAL — that is 0040 §(i)'s standing position for
# every pair this method mints, stated here in advance rather than discovered later.
MEMORY_POINTER_LINE_CAP="${MEMORY_POINTER_LINE_CAP:-256}"

# --- the byte cap (decision 0040 §(c), OVERFLOW-DESTINATION-INSTRUMENTATION.3) ---
#
# WHY A SECOND AXIS. A line cap bounds a PROJECTION of a file, not the file, and
# content flows into the axis nobody measures. Measured here: after this line cap
# landed at 2d01e8e (2026-06-05) — truncating MEMORY.md from 2,399 lines /
# 306,099 B to 19 / 1,227 / 64 bytes-per-line — the line count went 19 -> 50 and
# STOPPED while bytes went 1,227 -> 20,311 (x16.6) and density 64 -> 406 B/line
# (x6.3), against 65 B/line for README.md. The cap bound perfectly on the axis it
# measured for two months while the file grew to 1.65x the byte cap its sibling
# landing page is held to. Nobody evaded anything; they wrote what they had to say
# on the one line the cap left. This is decision 0036 §(c)'s "prose density is the
# hidden variable" arriving in the file every session reads first.
#
# NOT A NEW DOCTRINE, deliberately. MEMORY-ARCH already owns this file's size, so
# the byte cap is a second assertion here rather than a registered check of its
# own; a second mechanism for one job is what feedback_full_factorization forbids.
#
# THE CAP IS DERIVED, NOT FITTED. Contract: "roughly one screen" at <= 50 lines
# (MEMORY_ARCHITECTURE.md §6). Demonstrated-achievable density for THIS file is
# 64 B/line (5043547, the first commit after the architecture landed, when the
# content was correctly layered); README.md — a LARGER contract — runs 65 B/line;
# decision 0036 measured 118 B/line as the highest legitimate prose density.
# Budgeting generously at ~120 B/line x 50 lines => 6,144 bytes, deliberately HALF
# README.md's 12,288, a resume pointer being a strictly smaller contract than a
# landing page.
#
# RAISING THE CAP IS NOT A FIX. If MEMORY.md exceeds it, information is in the
# wrong layer (MEMORY_ARCHITECTURE.md §6: "move it down to B or C"). Raising this
# number requires a new decision record stating that the resume-pointer contract
# itself expanded — not an edit to this line. See decision 0040 non-license 3.
#
# ── SUPERSEDED 2026-08-14 BY DECISION 0070 — OWNER-DIRECTED, AND THE PARAGRAPHS
#    ABOVE ARE KEPT AS THE RECORD OF WHAT WAS BELIEVED (0033, 0038: supersede,
#    never silently rewrite). Two things changed, and the second is what makes
#    raising the number legitimate rather than the fix 0040 refuses. ──────────
#
# (1) THE FILE CAN NO LONGER ACCRETE, so a cap is no longer what bounds it. The
#     section set is CLOSED (assertion 5 below): MEMORY.md is the four
#     overwrite-only fields and a static preamble, and a fifth `## ` section is a
#     hard failure. Measured before that landed: of 6,135 B, the four fields were
#     2,056 B (33.5 %) and the other 66.5 % sat in four sections that each OPENED
#     BY DECLARING THEMSELVES NOT THE RECORD. THAT was what kept reaching the cap
#     — an overwrite-only file has no growth law, so the recurring "MEMORY.md size
#     problem" was never a size problem at all. It was 66.5 % of the file not
#     being layer A.
#
# (2) THE CAP'S JOB IS ONE-CALL READABILITY, NOT ECONOMY. Layer A is what a cold
#     session reads first, so the only property its size must guarantee is that it
#     can be read IN FULL IN ONE CALL — the fifth census axis (TOOLBOX.md §10) is
#     exactly that join. The binding read ceiling is the TOKEN one, measured at
#     25,000 tokens — the read tool reports that cap when it truncates — which at
#     this repository's measured prose density of 2.85 B/token is ~71,227 B. (The
#     262,144 B byte ceiling refuses loudly and is NOT the one that binds.) The
#     density is measured over TWO observed truncations (2.73 and 2.96 B/token),
#     refining TOOLBOX.md §10's figure, which says of itself that it was
#     extrapolated from ONE. A tool's ceiling is still an environment fact that
#     moves (0040), so it takes a safety factor of ~2:
#
#         32,768 B  =  46 % of the measured single-read ceiling
#
#     NOT FITTED TO CURRENT SIZE, which is the trap 0036 §(c) and 0040 §(c) name:
#     the file is ~3.1 KB, so this is ~10x it. The generosity is deliberate and is
#     only safe BECAUSE of (1) — a 32 KiB cap on the pre-0070 file would have let
#     those four pointer sections grow for years.
#
# WHAT BINDS FIRST IS NOW THE PER-FIELD BUDGET, not this cap, and that is the
# point: a file-level cap can only say "too big, trim something", which pressures
# an author into deleting recorded facts. A per-field budget says WHICH sentence
# is carrying more than one value, and its repair is local.
MEMORY_POINTER_BYTE_CAP="${MEMORY_POINTER_BYTE_CAP:-32768}"
#
# THE PER-FIELD BUDGET IS REUSED, NOT MINTED. docs/TASK_TREE.md's row contract
# already budgets exactly this shape — one identifier plus AT MOST ONE CLAUSE
# saying why — at 384 B per row, derived at LIVE-DOCUMENT-SIZE-CONTAINMENT-
# ADOPTION.4b1 and restored at .10c2. A resume field is the same shape, so it
# takes the same number; minting a second one for one job is what
# feedback_full_factorization forbids.
MEMORY_POINTER_FIELD_BUDGET="${MEMORY_POINTER_FIELD_BUDGET:-384}"
#
# THE PREAMBLE BUDGET IS DERIVED FROM THE SAME 384 B, NOT MINTED (decision 0092,
# LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.43; owner directive 2026-08-19).
#
# WHAT 0070 LEFT UNBOUNDED. Closing the section set stops a FIFTH section; it says
# nothing about the size of the two it permits. Measured 2026-08-19, partition-floored:
# of 2,984 B, the four overwrite-only fields' section was 1,050 B (35.2 %) and the
# static preamble was 1,934 B (64.8 %) — and the preamble went 764 -> 1,934 B (x2.53)
# in 921dc99, the very commit that closed the set, because the four deleted pointer
# sections' routing content was folded into the surviving section instead of being
# routed out. 0070 measured 66.5 % of the pre-repair file as not-layer-A; the ratio
# was still 64.8 % five days later. A CLOSED SET BOUNDS THE COUNT OF PARTS, NEVER THE
# SIZE OF ONE.
#
# AND IT WAS A DECLARED INPUT THAT NOTHING ASSERTED. docs/live-doc-registry.json
# derives this file's 4,096 B health target as "static preamble (2,030 B measured) +
# 4 x 384", so the preamble is load-bearing arithmetic — yet no assertion held it
# there. It stayed byte-constant across all 82 post-0070 revisions, which is
# discipline and not a mechanism.
#
# THE DERIVATION. MEMORY_ARCHITECTURE.md §6's resume-pointer template declares the
# `## How to resume` section as exactly THREE pointer bullets. A pointer line is the
# same shape as a resume field — one destination plus at most one clause saying why —
# so it takes the SAME budget, which .4b1 derived from docs/TASK_TREE.md's row
# contract and 0070 already reused once here:
#
#     (1 title + 3 contract-declared bullets) x 384 B  =  1,536 B
#
# Minting a second constant for one job is what feedback_full_factorization forbids.
# NOT FITTED: it FIRED on the tree that introduced it (1,934 B = 1.26x), which is why
# the reduction lands in the same commit as the assertion — a check registered on a
# red tree is the shape -3.4 refuses.
#
# THE SUBJECT IS ORDER-INDEPENDENT BY CONSTRUCTION: preamble = the file's bytes MINUS
# the `## Current state` section's bytes, i.e. everything in layer A's file that is
# not layer A, whichever order the two permitted sections appear in.
#
# ── SUPERSEDED 2026-08-19 BY DECISION 0094, OWNER-DIRECTED AND REPEATED — THE
#    PARAGRAPHS ABOVE ARE KEPT AS THE RECORD OF WHAT WAS BELIEVED (0033, 0038,
#    0056: supersede, never silently rewrite). ─────────────────────────────────
#
# THE DERIVATION'S METHOD SURVIVES; ITS MULTIPLICAND DOES NOT. `(1 title + N
# contract-declared bullets) x 384` is unchanged. What changed is N: `## How to
# resume` is DELETED, not shrunk, so N = 0 and the budget is one title line.
#
#     (1 title + 0 bullets) x 384 B  =  384 B
#
# WHY THE BULLETS WENT, PROVED BEFORE THEY MOVED (rule 5). All SIX harness
# bootstrap files carry a BYTE-IDENTICAL body and every one is read BEFORE this
# file by construction — that is MEMORY_ARCHITECTURE.md section 7's entire
# design. Of the destinations those bullets named, README.md,
# MEMORY_ARCHITECTURE.md, docs/tasks/, COMMIT.md, docs/decisions/ and
# scripts/check_doctrines.sh appear in 6 of 6; SESSION_BOOTSTRAP.md and
# docs/TASK_TREE.md appear in README.md, which all six name first. Every route
# survives and none had this file as sole custodian, so the section was a
# SEVENTH copy read after the other six.
#
# THE OWNER'S SECOND SENTENCE IS THE MECHANISM, NOT A RESTATEMENT: "if it ever
# grow it means you are storing and appending to it stuff that are different
# from just a pointer". Growth is the DETECTOR, which is why 0094 adds a
# high-water ratchet below rather than a smaller budget here — -4.43 already
# tried a smaller budget and named its own gap: 1,536 B of the wrong thing
# passes.
MEMORY_POINTER_PREAMBLE_BUDGET="${MEMORY_POINTER_PREAMBLE_BUDGET:-384}"
#
# WHICH of the two permitted sections IS layer A — a fact MEMORY_POINTER_SECTIONS does not
# carry, because a SET has no roles. The subtraction above needs it, so it is declared here
# and, like the section list, it is a SWEPT PARAMETER: that is what lets the extractor floor
# be proved at rung R1 (0047), with no `perl -i` substitution that can silently fail to match
# and no `negative_control.sh` exit 9 to hit.
MEMORY_POINTER_STATE_SECTION="${MEMORY_POINTER_STATE_SECTION:-Current state}"
#
# The high-water pin assertion 10 enforces — derived at 0094 as the post-reduction size
# (279 B) plus ONE per-field budget (384 B) of headroom, and swept so the control can reach
# both sides of it without touching a file.
MEMORY_POINTER_HIGH_WATER="${MEMORY_POINTER_HIGH_WATER:-663}"
#
# Assertion 9's predicate, SWEPT for the reason `-4.45` registers: a floor whose subject is
# a hardcoded literal cannot be deleted at rung R1, so its control is unreachable without
# editing a tracked file. Parameterised at the moment it was written rather than at the
# moment its control failed — which is the same repair `MEMORY_POINTER_STATE_SECTION` above
# received one leaf earlier, applied here before it was needed.
# ASSIGNED IN TWO STEPS RATHER THAN WITH `:-`, and that is not style: a `${VAR:-default}`
# default terminates at the first unescaped `}`, so an ERE containing `{3}` would silently
# truncate to `0[0-9]{3` and match nothing — a swept parameter that reads as installed and
# is inert. Found by sweeping it and getting 0 breaches where 2 were expected, which is why
# the control rows below sweep it to a token that IS present rather than only to one that
# is not.
if [[ -z "${MEMORY_POINTER_FIELD_FORBIDDEN:-}" ]]; then
  MEMORY_POINTER_FIELD_FORBIDDEN='\]\(|docs/decisions/|(^|[^0-9])0[0-9][0-9][0-9]([^0-9]|$)'
fi
TASKS_DIR="docs/tasks"
DECISIONS_DIR="docs/decisions"
BOOTSTRAP_FILES=(
  "AGENTS.md"
  "CLAUDE.md"
  ".cursorrules"
  ".github/copilot-instructions.md"
  "GEMINI.md"
  ".windsurfrules"
)
# SWEPT, like MEMORY_POINTER_SECTIONS above and for the same reason: assertion 12 is a
# claim about a SET, so its control has to be able to hand it a set whose bodies really
# differ — and doing that by editing six tracked files would be rung R2 with a match step
# that can silently no-op. This is also the one per-project knob DOCTRINE_ENFORCEMENT.md
# §8 Group C names ("ship whichever harnesses your team uses").
#
# THE OVERRIDE IS APPLIED AFTER THE LITERAL, NEVER INSTEAD OF IT, AND THAT SHAPE IS
# LOAD-BEARING: this array is READ AS TEXT by scripts/live_doc_inventory.py, whose
# BOOTSTRAP_ARRAY_RE anchors `^BOOTSTRAP_FILES=(` at column 0 — the derivation that lets the
# live-document universe see `.cursorrules` and `.windsurfrules`, which a `*.md` sweep cannot.
# Wrapping the literal in an `if` indents it out of that pattern and the inventory parses ZERO
# pointers. Found by its own count floor, which reported the extractor broken rather than the
# repository clean — write the sweep beside the literal, not around it.
if [[ -n "${MEMORY_BOOTSTRAP_FILES:-}" ]]; then
  read -r -a BOOTSTRAP_FILES <<<"${MEMORY_BOOTSTRAP_FILES}"
fi
#
# ── ASSERTIONS 11 AND 12, leaf BOOTSTRAP-READ-CONTRACT.2 ────────────────────────
#
# WHAT .2 WAS ASKED AND WHAT IT COULD ANSWER. Its question is whether bootstrap
# compliance should be watched. The READ half cannot be: the only trace a session
# leaves of what it read is its own claim, which DOCTRINE_ENFORCEMENT.md §6.1
# disqualifies before the question is asked, so that half is RECORDED ACCEPTANCE and
# no check here pretends otherwise. What IS observable — and what .3 handed this leaf
# — is the CONTRACT's own singularity: whether the six surfaces a session reads FIRST
# still route to the one contract, or have grown a second.
#
# WHY A CHECK AND NOT A CARD, decided on measurement rather than taste. The by-product
# route (UNGATED-PRACTICE-AUDIT.1: a practice survives where its output falls out of
# work the author must do anyway) FAILS here and was tested rather than assumed: two
# separate leaves — UNGATED-PRACTICE-AUDIT.6 and BOOTSTRAP-READ-CONTRACT.3 — each had
# to prove body parity with a THROWAWAY script, so the proof is a by-product of
# nothing and survives only while an author remembers. Cry-wolf was measured too, by
# replaying every commit that ever touched one of the six: 6 revisions, parity held in
# 6, so this fires on nothing the repository has ever done. That is the opposite of
# the 11.6 %-false-fail candidate UNGATED-PRACTICE-AUDIT.2 declined.
#
# WHY LEGS HERE RATHER THAN A THIRTEENTH DOCTRINE (feedback_full_factorization, and
# the ruling -2.16b1 already made): this script ALREADY owns these six files and
# already loops over them for the README.md/MEMORY_ARCHITECTURE.md route. A second
# check would fork the loop, the file list and the exit-code discrimination.
#
# THE CEILING IS STATED RATHER THAN GLOSSED. Nothing here asserts the pointer carries
# no READING LIST, and that is deliberate on two grounds: it is a lexical predicate
# over prose, the one class DOCTRINE_ENFORCEMENT.md §9 says this registry structurally
# cannot see; and an author who re-adds a list can leave the disclaimer sentence
# standing beside it, so the assertion would be a self-tick. What assertion 11 buys is
# narrower and real — the read contract cannot be silently ORPHANED, which is the
# state .3 found and repaired.
#
# BOTH ARE SWEPT PARAMETERS so their control is rung R1 (0047): every row rebinds a
# variable in-process, with no perl substitution that can fail to match and no exit 9.
BOOTSTRAP_READ_CONTRACT="${BOOTSTRAP_READ_CONTRACT:-SESSION_BOOTSTRAP.md}"
#
# The floor under assertion 12. An empty extraction compares equal to another empty
# extraction and reports "identical" — the failure this repository has hit before — so
# a body shorter than this is an EXTRACTOR failure, reported as one.
BOOTSTRAP_BODY_MIN_BYTES="${BOOTSTRAP_BODY_MIN_BYTES:-200}"

# The BODY as Group C defines it: the file minus an optional leading title line, which
# is the one part the six are allowed to differ in, and the blank line(s) after it.
pointer_body() {
  awk 'NR==1 && /^# / {next} !seen && /^[[:space:]]*$/ {next} {seen=1; print}' "$1"
}

fail=0
note() {
  printf '[memory-arch] FAIL: %s\n' "$1" >&2
  fail=1
}
ok() {
  printf '[memory-arch] ok:   %s\n' "$1"
}

if [[ -f MEMORY_ARCHITECTURE.md ]]; then
  ok "MEMORY_ARCHITECTURE.md present"
else
  note "MEMORY_ARCHITECTURE.md is missing"
fi

if [[ -f MEMORY.md ]]; then
  lines="$(wc -l < MEMORY.md | tr -d ' ')"
  if [[ "${lines}" -le "${MEMORY_POINTER_LINE_CAP}" ]]; then
    ok "MEMORY.md is ${lines} lines (<= cap ${MEMORY_POINTER_LINE_CAP})"
  else
    note "MEMORY.md is ${lines} lines (> cap ${MEMORY_POINTER_LINE_CAP})"
  fi

  bytes="$(wc -c < MEMORY.md | tr -d ' ')"
  if [[ "${bytes}" -le "${MEMORY_POINTER_BYTE_CAP}" ]]; then
    ok "MEMORY.md is ${bytes} bytes (<= cap ${MEMORY_POINTER_BYTE_CAP})"
  else
    note "MEMORY.md is ${bytes} bytes (> cap ${MEMORY_POINTER_BYTE_CAP})"
    # THE DIAGNOSIS IS PER FIELD, BECAUSE AFTER 0070 THERE IS NOTHING ELSE IT COULD BE.
    # The section set is closed, so this file cannot accrete: it is the four overwrite-only
    # fields and a static preamble. Over-cap therefore has exactly ONE cause — a field is
    # carrying more than one value — and the old hint ("move content down") described a
    # repair that no longer applies, because there is no longer any content here to move.
    # So print the four field sizes and let the author see which sentence to shorten.
    printf '[memory-arch]   This file is OVERWRITE-ONLY and its section set is closed (0070), so it\n' >&2
    printf '[memory-arch]   cannot have grown. A field is carrying more than one value. Sizes:\n' >&2
    for needle in "active_work_unit" "next_action" "in_flight_uncommitted" "blockers"; do
      field_bytes="$(grep -E "^[-*[:space:]]*\`?${needle}\`?[[:space:]]*:" MEMORY.md | wc -c | tr -d ' ')"
      printf '[memory-arch]     %-22s %6s B\n' "${needle}" "${field_bytes}" >&2
    done
    printf '[memory-arch]   Shorten the field, do not delete a section — the detail belongs to the\n' >&2
    printf '[memory-arch]   owning leaf in docs/tasks/ (layer B) or a record in docs/decisions/ (layer C),\n' >&2
    printf '[memory-arch]   and a POINTER stays behind, never a second copy (0033, 0038).\n' >&2
    printf '[memory-arch]   Raising this cap requires a new decision record, not an edit to the script.\n' >&2
  fi

  for needle in "active_work_unit" "next_action" "in_flight_uncommitted" "blockers"; do
    if grep -q "${needle}" MEMORY.md; then
      ok "MEMORY.md contains ${needle}"
    else
      note "MEMORY.md is missing ${needle}"
    fi
  done

  # --- each field holds ONE value (decision 0070) ---
  #
  # THIS IS WHAT BINDS, not the file cap. An overwrite-only file has no growth law,
  # so once the section set is closed the only way MEMORY.md can be wrong about size
  # is a FIELD carrying more than one value — a queue in next_action, a roster in
  # active_work_unit (0050), an explanation in blockers that belongs in the tree that
  # owns it (0065 §(d)). A file-level cap cannot name which; this can, and its repair
  # is local: shorten the sentence, the detail is already in layer B or C.
  #
  # FOUND SOMETHING ON THE DAY IT LANDED, which is the non-vacuity that matters: the
  # author's own `blockers` field measured 630 B against the 384 B budget, because it
  # explained four blockers instead of naming them and pointing at the trees that own
  # them. The gate is not decorative.
  for needle in "active_work_unit" "next_action" "in_flight_uncommitted" "blockers"; do
    field_line="$(grep -E "^[-*[:space:]]*\`?${needle}\`?[[:space:]]*:" MEMORY.md || true)"
    [[ -n "${field_line}" ]] || continue
    field_bytes="$(printf '%s' "${field_line}" | wc -c | tr -d ' ')"
    if [[ "${field_bytes}" -le "${MEMORY_POINTER_FIELD_BUDGET}" ]]; then
      ok "MEMORY.md ${needle} is ${field_bytes} B (<= ${MEMORY_POINTER_FIELD_BUDGET} B, one value + one clause)"
    else
      note "MEMORY.md ${needle} is ${field_bytes} B (> ${MEMORY_POINTER_FIELD_BUDGET} B) — it is carrying more than one value"
      printf '[memory-arch]   Layer A holds ONE value per field. The detail belongs to the layer that owns it:\n' >&2
      printf '[memory-arch]     a second work unit / a roster  -> docs/TASK_TREE.md is the roster (0050)\n' >&2
      printf '[memory-arch]     a queue of next actions        -> the owning tree'"'"'s ## Current Frontier (0051)\n' >&2
      printf '[memory-arch]     why a blocker blocks           -> that tree'"'"'s own ## Blockers (0065 §(d))\n' >&2
      printf '[memory-arch]   Shorten the sentence and leave a POINTER — never a second copy (0033).\n' >&2
    fi
  done

  # --- the static preamble is BUDGETED (decision 0092, -4.43; owner directive 2026-08-19) ---
  #
  # THE EIGHTH ASSERTION, and it closes what the fifth one could not. Assertion 5 forbids a
  # fifth SECTION; nothing bounded the size of the two it permits, and the derivation of this
  # file's health target names the preamble as an INPUT while no check held it there. Measured
  # the day this landed: 1,934 B of 2,984 — 64.8 % of layer A's file was not layer A.
  #
  # THE SUBJECT IS EVERYTHING THAT IS NOT LAYER A, not "the text above ## Current state". The
  # two are equal today and only one of them stays true if the sections are ever reordered, so
  # the measure is a SUBTRACTION rather than a prefix: total bytes minus the `## Current state`
  # section, whose name is the swept `MEMORY_POINTER_STATE_SECTION`. `awk` runs under LC_ALL=C
  # so `length()` counts BYTES — this file carries em dashes and `⇒`, and a character count
  # would under-read the subject by exactly the decoration a growing preamble accumulates. The
  # heading match is a PREFIX, for the same reason assertion 5's is: the real heading carries
  # its own instruction (`## Current state (OVERWRITE this block …)`).
  #
  # FLOORED, because §9's delete-the-subject applies to an extractor as much as to a predicate:
  # if `## Current state` is absent the subtraction would silently report the WHOLE FILE as
  # preamble, which fails for the wrong reason and reads as this assertion firing. It refuses
  # by name instead. (Assertion 5 also fires in that case; two checks disagreeing about why is
  # worse than one of them abstaining.)
  cs_bytes="$(LC_ALL=C awk -v want="## ${MEMORY_POINTER_STATE_SECTION}" \
    'index($0, "## ") == 1 { inside = (index($0, want) == 1) } inside { n += length($0) + 1 } END { print n + 0 }' \
    MEMORY.md)"
  total_bytes="$(wc -c < MEMORY.md | tr -d ' ')"
  if [[ "${cs_bytes}" -eq 0 ]]; then
    note "MEMORY.md has no '## ${MEMORY_POINTER_STATE_SECTION}' section — the preamble extractor has no subject, and a subtraction against nothing would report the whole file as preamble"
  else
    preamble_bytes=$(( total_bytes - cs_bytes ))
    if [[ "${preamble_bytes}" -le "${MEMORY_POINTER_PREAMBLE_BUDGET}" ]]; then
      ok "MEMORY.md static preamble is ${preamble_bytes} B (<= ${MEMORY_POINTER_PREAMBLE_BUDGET} B, the reused 384 B row budget x the contract's heading count)"
    else
      note "MEMORY.md static preamble is ${preamble_bytes} B (> ${MEMORY_POINTER_PREAMBLE_BUDGET} B) — layer A's file is mostly not layer A"
      printf '[memory-arch]   This is NOT the file cap and trimming prose is not the repair. The preamble is a\n' >&2
      printf '[memory-arch]   POINTER SET: one destination per line, at most one clause saying why. What it may hold:\n' >&2
      printf '[memory-arch]     the tiered read       -> README.md, MEMORY_ARCHITECTURE.md, SESSION_BOOTSTRAP.md\n' >&2
      printf '[memory-arch]     where work is tracked -> docs/tasks/ + docs/TASK_TREE.md, committed per COMMIT.md\n' >&2
      printf '[memory-arch]     where anything else goes -> this check names the layer at the moment you breach it\n' >&2
      printf '[memory-arch]   An ENUMERATION of destinations is not a pointer: `ls docs/decisions/` already resolves\n' >&2
      printf '[memory-arch]   every record, so a hand-written list of them is derivable, growth-coupled and silent\n' >&2
      printf '[memory-arch]   (0033). Route it and leave ONE link, never a second copy (0087, 0092).\n' >&2
    fi
  fi

  # --- a resume field is a POINTER, not an explanation (decision 0094, -4.47) ---
  #
  # THE NINTH ASSERTION, and it is the one the owner's directive is literally about:
  # `MEMORY.md` holds the pointer to the next frontier and nothing else. -4.43 bounded the
  # preamble's SIZE and said so in its own honest limit — "1,536 B of the wrong thing
  # passes". This bounds the KIND.
  #
  # THE PREDICATE IS A MARKDOWN LINK OR A DECISION-RECORD ID, and both were measured in the
  # live file before it was reduced: `active_work_unit` carried "ONE unit, never a roster =>
  # 0050", `in_flight_uncommitted` carried a paragraph restating 0041 §(g), `blockers`
  # pointed at 0065 §(d). Every one of those rules is already recorded where it is OWNED, so
  # a resume field naming a record is EXPLAINING ITSELF — the enumeration 0092 §(d) removed
  # one level up, arriving inside the fields instead of above them.
  #
  # IT CANNOT CRY WOLF, which is what earns it a place: a legitimate resume field names a
  # WORK-UNIT ID and a state, and has no reason to cite a decision record. The id grammar is
  # untouched by the pattern — `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.3b` contains no
  # four-digit record id and no link — so the near miss and the breach are far apart rather
  # than adjacent.
  #
  # WHAT IT DOES NOT CLOSE, stated rather than discovered: a 384 B field of the wrong PROSE
  # still passes. This bounds the two kinds that were actually there, not "wrongness".
  for needle in "active_work_unit" "next_action" "in_flight_uncommitted" "blockers"; do
    field_line="$(grep -E "^[-*[:space:]]*\`?${needle}\`?[[:space:]]*:" MEMORY.md || true)"
    [[ -n "${field_line}" ]] || continue
    if printf '%s' "${field_line}" | grep -qE "${MEMORY_POINTER_FIELD_FORBIDDEN}"; then
      note "MEMORY.md ${needle} carries a link or a decision-record id — a resume field is a pointer, not an explanation"
      printf '[memory-arch]   The RULE about a field is not the field. It is already recorded where it is owned:\n' >&2
      printf '[memory-arch]     one unit, not a roster   -> decision 0050        one action, not a queue -> 0051\n' >&2
      printf '[memory-arch]     why a blocker blocks     -> that tree'"'"'s ## Blockers (0065)\n' >&2
      printf '[memory-arch]     a standing owner directive -> 0041, and COMMIT.md executes it\n' >&2
      printf '[memory-arch]   Write the VALUE: a work-unit id and a state. Nothing cites itself here (0094).\n' >&2
    else
      ok "MEMORY.md ${needle} is a value, not an explanation (no link, no record id)"
    fi
  done

  # --- the file may not GROW (decision 0094, -4.47; owner directive 2026-08-19) ---
  #
  # THE TENTH ASSERTION, and it is the owner's own sentence made mechanical: "it is an
  # overwrite file … so if it ever grow it means you are storing and appending to it stuff
  # that are different from just a pointer to the next frontier." GROWTH IS THE DETECTOR.
  # Every other bound here says how big the file MAY be; this one says it may not get bigger
  # than it has been, which is a different and stronger claim about an overwrite-only file.
  #
  # THE PIN IS DERIVED, NOT FITTED: the file measured 279 B after 0094's reduction, plus ONE
  # existing per-field budget of headroom so a single field may reach its full allowance
  # without a re-pin. 279 + 384 = 663. No new constant is minted (feedback_full_
  # factorization) and the headroom is one transaction's worth by the same reasoning
  # `transaction_quantum` already uses.
  #
  # IT RATCHETS DOWN ONLY. A landed reduction moves the pin down (0084); raising it needs a
  # new reviewed decision record stating that the resume-pointer contract expanded, never an
  # edit to this line — the same non-licence the byte cap above carries, and the reason
  # 0040's "raising the cap is not a fix" has held for three months.
  #
  # HONEST LIMIT: this is a bound on the resulting tree, so it cannot see a file that grew
  # and shrank within one commit, and it does not know WHY a byte arrived. Assertions 5, 6
  # and 9 bound the kinds; this bounds the total.
  actual_bytes="$(wc -c < MEMORY.md | tr -d ' ')"
  if [[ "${actual_bytes}" -le "${MEMORY_POINTER_HIGH_WATER}" ]]; then
    ok "MEMORY.md is ${actual_bytes} B (<= high-water ${MEMORY_POINTER_HIGH_WATER} B — an overwrite-only file may not grow)"
  else
    note "MEMORY.md is ${actual_bytes} B (> high-water ${MEMORY_POINTER_HIGH_WATER} B) — an overwrite-only file GREW"
    printf '[memory-arch]   This file is the pointer to the next frontier and nothing else, so growth means\n' >&2
    printf '[memory-arch]   something else is in it. Shorten the field that carries more than one value; the\n' >&2
    printf '[memory-arch]   detail already lives in docs/tasks/ (layer B) or docs/decisions/ (layer C).\n' >&2
    printf '[memory-arch]   The pin RATCHETS DOWN ONLY. Raising it needs a decision record stating that the\n' >&2
    printf '[memory-arch]   resume-pointer contract expanded — never an edit to the constant (0040, 0094).\n' >&2
  fi

  # --- the forbidden field (decision 0051, RESUME-POINTER-COMMIT-PATH-COUPLING.2) ---
  #
  # A `latest_commit:` field is a hand-copied projection of `git log -1`. It cannot be
  # correct: written before the commit it belongs to exists, it can only ever name that
  # commit's PREDECESSOR, so it is stale on arrival, and backfilling it cost a follow-up
  # commit per slice. MEMORY_ARCHITECTURE.md §12 already lists hand-maintained
  # current-state as an anti-pattern; this asserts it on the one file that must obey.
  #
  # WHY THIS ONE AND NOT "exactly one work unit". Decision 0050 deliberately declined a
  # gate over `active_work_unit`, because a roster reappearing is VISIBLE on sight. A
  # hash field is the opposite: it looks exactly like correct bookkeeping, so its return
  # would be silent — which is the property that earns a check (DOCTRINE_ENFORCEMENT §2).
  #
  # MATCHES THE FIELD SHAPE, NOT THE WORD. The file legitimately explains in prose why the
  # field is gone, and a whole-file substring match would fire on that explanation — the
  # §9 vacuity failure inverted: a check that cannot tell its subject from a mention of
  # its subject is wrong in whichever direction it errs.
  if grep -qE '^[-*[:space:]]*`?latest_commit`?[[:space:]]*:' MEMORY.md; then
    note "MEMORY.md declares a latest_commit field — a hand-copied hash is stale on arrival (decision 0051)"
    printf '[memory-arch]   HEAD is derived, never written: git log -1 --oneline\n' >&2
    printf '[memory-arch]   The durable commit<->tree join key is the leaf ID in the subject, already there.\n' >&2
  else
    ok "MEMORY.md declares no latest_commit field (HEAD stays derived)"
  fi

  # --- the section set is CLOSED (decision 0070, LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.12) ---
  #
  # THE BYTE CAP WAS BOUNDING THE WRONG THING, and eight months of trimming hid it.
  # Measured 2026-08-14: of 6,135 B, the `## Current state` block — the four overwrite-only
  # fields that ARE layer A — was 2,056 B (33.5 %). The other 66.5 % sat in four sections
  # (Standing directives, Operating gotchas, Lane invariants, Validation policy) each of
  # which OPENED BY DECLARING ITSELF NOT THE RECORD ("They are RECORDED, not summarised
  # here"). So two thirds of a hard-capped, overwrite-only file was a pointer list that
  # nothing overwrote and nothing bounded — and `--update-profile` shows the cost: 609 of
  # 896 commits GREW it, median +362 B, and its max single update (6,770 B) exceeds the
  # whole cap.
  #
  # WHY A SECTION WHITELIST RATHER THAN A SMALLER CAP. A cap says "you are too big, trim
  # something", which pressures an author into deleting recorded facts — the move 0040 §(c)
  # and 0042 both refuse. A closed section set says "that content does not live here", which
  # is the routing hint made mechanical: it can only be satisfied by moving content to the
  # layer that owns it, never by shortening prose. The cap stays as a backstop; this is what
  # binds first, and unlike the cap it names the repair.
  #
  # THE LIST IS A SWEPT PARAMETER, and that is not a convenience: it makes the negative
  # control rung R1 (TOOLBOX.md §6) — scripts/control_memory_sections.sh narrows and widens
  # it in-process, so there is no file substitution that can silently fail to apply and no
  # `negative_control.sh` exit 9 to hit.
  #
  # FLOORED IN BOTH DIRECTIONS. An unexpected section fails (the growth path), AND a missing
  # expected section fails (DOCTRINE_ENFORCEMENT.md §9's delete-the-subject: a file with no
  # sections at all must not read as compliant). Matching is on a PREFIX, because
  # `## Current state (OVERWRITE this block …)` legitimately carries its own instruction.
  # CLOSED TO ONE AT 0094 (owner-directed, 2026-08-19). `How to resume` was a seventh copy
  # of a routing body all six bootstrap files carry byte-identically and read FIRST; the
  # proof is in the preamble-budget block above. Layer A is now the four resume fields and
  # a title, which is what "only the pointer to the next frontier" means when written down.
  IFS='|' read -r -a memory_sections <<< "${MEMORY_POINTER_SECTIONS:-Current state}"
  mapfile -t memory_headings < <(grep -E '^## ' MEMORY.md | sed -E 's/^## //')
  if [[ "${#memory_headings[@]}" -eq 0 ]]; then
    note "MEMORY.md declares no '## ' section at all — refusing to pass vacuously"
  fi
  memory_sections_ok=1
  for heading in "${memory_headings[@]}"; do
    matched=0
    for allowed in "${memory_sections[@]}"; do
      [[ "${heading}" == "${allowed}"* ]] && matched=1 && break
    done
    if [[ "${matched}" -eq 0 ]]; then
      memory_sections_ok=0
      note "MEMORY.md has an UNDECLARED section '## ${heading}' — layer A holds the four resume fields and nothing else"
      printf '[memory-arch]   This is not a size complaint and trimming it is not the fix. Route it:\n' >&2
      printf '[memory-arch]     an owner directive        -> docs/decisions/ (layer C; cite by owner + date)\n' >&2
      printf '[memory-arch]     an operating gotcha       -> docs/knowledge/ fact card (question-keyed)\n' >&2
      printf '[memory-arch]     a lane invariant          -> book/src/ + docs/decisions/\n' >&2
      printf '[memory-arch]     per-unit work state       -> docs/tasks/ (layer B)\n' >&2
      printf '[memory-arch]   Leave a POINTER, never a second copy (0033, 0038). See decision 0070.\n' >&2
    fi
  done
  for allowed in "${memory_sections[@]}"; do
    found=0
    for heading in "${memory_headings[@]}"; do
      [[ "${heading}" == "${allowed}"* ]] && found=1 && break
    done
    if [[ "${found}" -eq 0 ]]; then
      memory_sections_ok=0
      note "MEMORY.md is missing its required '## ${allowed}' section"
    fi
  done
  if [[ "${memory_sections_ok}" -eq 1 && "${#memory_headings[@]}" -gt 0 ]]; then
    ok "MEMORY.md declares exactly its ${#memory_sections[@]} permitted section(s) (layer A holds nothing else)"
  fi
else
  note "MEMORY.md is missing"
fi

bootstrap_bodies=""
for file in "${BOOTSTRAP_FILES[@]}"; do
  if [[ ! -f "${file}" ]]; then
    note "${file} bootstrap pointer is missing"
    continue
  fi
  if grep -q "README.md" "${file}" && grep -q "MEMORY_ARCHITECTURE.md" "${file}"; then
    ok "${file} points at README.md and MEMORY_ARCHITECTURE.md"
  else
    note "${file} must point at README.md and MEMORY_ARCHITECTURE.md"
  fi
  # --- assertion 11: the pointer routes to the ONE read contract ---
  if grep -q "${BOOTSTRAP_READ_CONTRACT}" "${file}"; then
    ok "${file} routes to ${BOOTSTRAP_READ_CONTRACT} (the one read contract)"
  else
    note "${file} must route to ${BOOTSTRAP_READ_CONTRACT} — a pointer that does not name the read contract is free to grow its own, which is the defect BOOTSTRAP-READ-CONTRACT.3 deleted"
  fi
  # --- assertion 12's input: the BODY, i.e. the file minus an optional title line ---
  body="$(pointer_body "${file}")"
  if [[ "${#body}" -lt "${BOOTSTRAP_BODY_MIN_BYTES}" ]]; then
    note "${file}'s body extracts to ${#body} B (< floor ${BOOTSTRAP_BODY_MIN_BYTES}) — the extractor is broken, and an empty comparison reports 'identical'"
  else
    bootstrap_bodies+="$(printf '%s' "${body}" | shasum -a 256 | cut -d' ' -f1)  ${file}"$'\n'
  fi
done

# --- assertion 12: all six BODIES are byte-identical (DOCTRINE_ENFORCEMENT.md §8 Group C) ---
#
# THE FLOOR IS ON THE COMPARISON, NOT ON THE VERDICT. Two files agree vacuously if the
# extractor returned nothing for both, so each body is floored above and the DENOMINATOR is
# asserted here: fewer than two comparable bodies is an extractor failure reported as one,
# never a clean bill of health.
bootstrap_compared="$(printf '%s' "${bootstrap_bodies}" | grep -c . || true)"
bootstrap_distinct="$(printf '%s' "${bootstrap_bodies}" | grep . | cut -d' ' -f1 | sort -u | wc -l | tr -d ' ')"
if [[ "${bootstrap_compared}" -lt 2 ]]; then
  note "only ${bootstrap_compared} bootstrap pointer body could be extracted — parity over fewer than two files is not a measurement"
elif [[ "${bootstrap_distinct}" -eq 1 ]]; then
  ok "all ${bootstrap_compared} bootstrap pointer bodies are byte-identical (Group C parity)"
else
  note "the ${bootstrap_compared} bootstrap pointer bodies carry ${bootstrap_distinct} distinct texts — DOCTRINE_ENFORCEMENT.md §8 Group C requires ONE body across every harness; edit the body once and regenerate all of them"
  printf '%s' "${bootstrap_bodies}" >&2
fi

if [[ -d "${TASKS_DIR}" && -f docs/TASK_TREE.md ]]; then
  ok "${TASKS_DIR}/ and docs/TASK_TREE.md present"
else
  note "${TASKS_DIR}/ or docs/TASK_TREE.md is missing"
fi

# LAYER B IS ONLY RESUMABLE IF ITS FRONTIER IS SINGLE-VALUED, so this doctrine owns the
# claim (leaf .26). §5's read path is "open the active task-tree unit (B) -> its frontier
# row IS the precise next step", and docs/TASK_TREE.md's PNT rule says to pick the FIRST
# ELIGIBLE LEAF. A table offering two rows numbered 1, or a row whose Status contradicts
# the node it names, makes that instruction ambiguous — and .12a found a cold session
# could resolve it onto work that closed two commits earlier.
#
# WHY HERE AND NOT A TWELFTH DOCTRINE, decided on measurement rather than taste:
#   * check_task_tree_ownership.sh exits 0 early on a no-code commit — precisely the
#     commit class that edits these tables — so a leg there would be dead on arrival;
#   * no existing READER of these tables (task_tree_digest.py, task_part_pressure_probe.py,
#     gen_task_index.py) is invoked by the doctrine driver, and .10d already measured what
#     an unrun check costs: --classify read green for two commits while it was red;
#   * a twelfth doctrine is what .16b1 rejected on feedback_full_factorization.
# The claim is this doctrine's own, the checker runs unconditionally, and CI runs it too.
if frontier_out="$(python3 scripts/frontier_integrity.py 2>&1)"; then
  ok "every task tree's Current Frontier is single-valued and agrees with its own nodes"
else
  frontier_rc=$?
  if [[ "${frontier_rc}" -eq 2 ]]; then
    note "frontier-integrity could not read its own universe (exit 2) — an instrument failure, never a clean tree"
  else
    note "a task tree's Current Frontier is ambiguous — MEMORY_ARCHITECTURE.md §5 makes that row the resume step"
  fi
  printf '%s\n' "${frontier_out}" >&2
fi

# A SEVENTH ASSERTION, leaf LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.29, and the sibling of
# the one directly above: the leg above holds a tree against ITS OWN nodes and never against
# the docs/TASK_TREE.md row that advertises it, which is correct scoping for that check and
# is exactly why this class had no owner. Measured 3 of 20 rows adrift, in BOTH directions —
# two advertising leaves that had closed, one reading "None active" over an ordered PENDING
# leaf. The second direction is the one that costs work: PNT Selection Rules send a session
# to the index FIRST, so that row makes it skip the tree and the leaf is never picked.
#
# ONLY THE HEAD OF THE CELL IS READ. The row contract is "the leaf that is NEXT, plus at most
# one clause saying why", and rows legitimately name CLOSED leaves in that clause — so
# "every leaf named in the cell must be open" would fire on 6 of 20 live rows for being
# correct. Generating the cell instead was rejected on the same measurement: the clause is
# authored prose no generator can derive (CI-GATE-HEALTH's is a fact about a push cadence),
# so the CLAIM is gated and the CLAUSE is left alone.
#
# WHY HERE AND NOT A TWELFTH DOCTRINE: 0065 §(b) on the .26 precedent above, for the same
# measured reasons — this is the resume read path, which MEMORY-ARCH already owns, and a
# twelfth doctrine carrying this subject falsifies 0065 rather than implementing it.
if index_out="$(python3 scripts/index_frontier_agreement.py 2>&1)"; then
  ok "every docs/TASK_TREE.md index row agrees with the tree it advertises"
else
  index_rc=$?
  if [[ "${index_rc}" -eq 2 ]]; then
    note "index-frontier could not read its own universe (exit 2) — an instrument failure, never a clean tree"
  else
    note "a docs/TASK_TREE.md index row contradicts its own tree's Current Frontier — PNT Selection Rules read that row first"
  fi
  printf '%s\n' "${index_out}" >&2
fi

# A FOURTH ASSERTION, leaf LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.3: a task file's
# `- Last updated:` field may not GROW. docs/TASK_TREE.md "Required Task File Sections" asks
# Metadata for a last updated DATE, "overwritten in place and never grown"; decision 0063
# could only write that as prose and named its own gap in §(f) — "the next author who appends
# a `Previously` link gets a green commit". Replayed through the predicate: 248 growth events
# over 44 parts, +72,360 B, the last of them the commit immediately BEFORE the prose rule.
#
# WHY HERE, AND WHY NOT A TWELFTH DOCTRINE. Decision 0065 §(b) binds this leg AND
# UNGATED-PRACTICE-AUDIT.10 to this host on the .26 precedent above, for the same measured
# reasons: check_task_tree_ownership.sh exits 0 early on a no-code commit — the exact commit
# class that edits these fields — and no existing reader of docs/tasks/ is in the driver. A
# twelfth doctrine carrying this subject FALSIFIES 0065 rather than implementing it.
#
# THE BASIS IS THE INDEX AGAINST HEAD, falling back to HEAD against HEAD~1 on a clean tree.
# That second half is not a convenience: after the commit — every CI checkout — worktree,
# index and HEAD are one object, so a worktree-vs-HEAD comparison is identically empty and
# would report green forever at the one layer that cannot be bypassed. Grandfathered by
# construction: the baseline is whatever landed, so the two frozen chains are never a breach.
if part_out="$(python3 scripts/part_change_gate.py 2>&1)"; then
  ok "no task file's \`- Last updated:\` field grew in this change"
else
  part_rc=$?
  if [[ "${part_rc}" -eq 2 ]]; then
    note "part-change gate could not read its own universe (exit 2) — an instrument failure, never a clean tree"
  else
    note "a task file's \`- Last updated:\` field GREW — docs/TASK_TREE.md asks Metadata for a date, overwritten in place (decision 0063)"
  fi
  printf '%s\n' "${part_out}" >&2
fi

if [[ -d "${DECISIONS_DIR}" && -f "${DECISIONS_DIR}/INDEX.md" ]]; then
  ok "${DECISIONS_DIR}/INDEX.md present"
  shopt -s nullglob
  for record in "${DECISIONS_DIR}"/[0-9][0-9][0-9][0-9]-*.md; do
    base="$(basename "${record}")"
    if grep -q "${base}" "${DECISIONS_DIR}/INDEX.md"; then
      ok "${base} indexed"
    else
      note "${base} missing from ${DECISIONS_DIR}/INDEX.md"
    fi
  done
  shopt -u nullglob
else
  note "${DECISIONS_DIR}/INDEX.md is missing"
fi

if grep -R -n -E 'SpecForge|specforge|Docling|docling|Ollama|qwen|LLM|VLM' \
  MEMORY_ARCHITECTURE.md README.md MEMORY.md docs/TASK_TREE.md \
  docs/tasks/MEMORY-ARCHITECTURE-DOC.md "${DECISIONS_DIR}" >/dev/null 2>&1; then
  note "donor-project-specific residue found in memory architecture files"
else
  ok "no donor-project-specific residue in memory architecture files"
fi

if [[ "${fail}" -ne 0 ]]; then
  printf '[memory-arch] memory-architecture check FAILED\n' >&2
  exit 1
fi

printf '[memory-arch] all memory-architecture invariants hold\n'
