#!/usr/bin/env bash
#
# scripts/check_workflow_parse.sh — the WORKFLOW-PARSE doctrine.
#
# DOCTRINE_ENFORCEMENT.md §3 (structural) / §4 (contract) / §10 (registry).
# Registered by CI-GATE-HEALTH.7 on the defect .2 repaired.
#
# WHAT IT CATCHES, AND WHY NOTHING ELSE COULD. On 2026-06-21 this line landed in
# .github/workflows/action-selftest.yml:
#
#     run: echo "Self-test skipped clean: no downstream tools on the runner."
#
# It is idiomatic shell, correct English, and visually unremarkable. It is also
# an invalid YAML document: a PLAIN (unquoted) scalar may not contain ": ", so
# the parser reads "clean: no" as a nested mapping key and aborts at line 99,
# column 43. GitHub could not read the file at all — it listed the workflow under
# its PATH instead of its name: key, which is the fallback for a file it cannot
# parse — and the workflow never once ran in the SEVEN WEEKS it sat there.
#
# Nothing in this repository opened .github/workflows/ with a parser. The gate
# that would have caught it is CI, and CI is the thing that could not start. That
# is the E4 blind spot DOCTRINE_ENFORCEMENT.md §9 concedes in the abstract —
# "only as strong as CI actually running" — arriving in practice.
#
# WHY THIS MINTS NO POLICY, which is what makes it an agent's to write. It does
# not decide how work is done here, what may be committed, or what CI must cover.
# It asserts that a file the enforcement architecture DEPENDS ON can be read at
# all. A concurrency cap or a schedule would be policy; "this document parses" is
# a fact about the tree.
#
# WHY A DOCTRINE RATHER THAN AN ASSERTION INSIDE AN EXISTING ONE. §10's test is
# whether the subject is already OWNED, and the feedback_full_factorization rule
# is applied here rather than waved through: MEMORY-ARCH owns the resume pointer,
# README-GROWTH the landing page, ARCHIVE-RETRIEVAL retired documents,
# EVIDENCE-CITATIONS gate-evidence banks, TASK-TREE-OWNERSHIP co-staging,
# ENUMERATION-PARITY declared list pairs, BOOK-LINK-TARGETS book links,
# TABLE-RENDER-FIDELITY markdown table well-formedness, NO-BOOT-VOLUME-REFS
# paths, KNOWLEDGE-MAP the fact index. NONE OF THE TEN OPENS .github/workflows/
# AT ALL. The subject is unowned, so this is the first mechanism, not a second.
#
# ── THE PARSER IS THE DESIGN RISK, AND IT IS SETTLED HERE ─────────────────────
# python3 in this repository has NO pyyaml (measured). Ruby ships psych in its
# standard library on macOS and on ubuntu-latest, so ruby is the parser.
#
# THE ABSENCE OF EVERY PARSER IS A LOUD FAILURE, NEVER A SKIP. A check that
# silently degrades to "the file exists" is the §9 vacuity failure this doctrine
# family exists to remove — and it would degrade exactly where a backstop is
# needed most, on a fresh clone or a bare runner. verify_changes_archive.sh makes
# the same choice when neither shasum nor sha256sum is present.
#
# WHY Psych.parse_stream AND NOT YAML.load_file. parse_stream builds the node
# tree and constructs no Ruby objects, so it is a pure SYNTAX verdict: it cannot
# fail on a tag psych declines to instantiate, on alias depth, or on any
# safe-load policy, and it reads EVERY document in the stream rather than the
# first. The failure being gated is a spec-level parse error, which is exactly
# what this level reports. (Psych.unsafe_load_file is NOT used and is not
# available here anyway — psych 3.1.0 predates it.)
#
# ── THE SHAPE ASSERTION, AND WHY IT IS NOT SCHEMA VALIDATION ──────────────────
# An EMPTY file is valid YAML: it parses to a stream with zero documents. So
# "did it parse?" alone would pass a file carrying no workflow whatsoever, which
# is a vacuous pass by construction. The check therefore also requires at least
# one document whose root is a MAPPING. That is the weakest possible statement
# that the parse produced something — not a claim about on:, jobs:, runs: or any
# other key, which would be schema validation this doctrine does not do and
# GitHub already does better.
#
# COUNT-FLOORED ON A DERIVED FLOOR: every file git ls-files reports must produce
# a verdict, and an empty file list is a hard failure. The floor self-adjusts as
# workflows are added, and a broken extractor dies rather than passing with zero
# files scanned.
#
# NOT SCOPE-AWARE, DELIBERATELY — the same reasoning README-GROWTH and
# BOOK-LINK-TARGETS use. Whether the workflows parse is a property of the TREE,
# not of a change: an unparseable workflow can arrive by revert, by merge, or by
# a commit that never touches .github/ at all.
#
# NEGATIVE-CONTROLLED by scripts/control_workflow_parse.sh on a CONSTRUCTED
# FIXTURE (decision 0047 rung R1 — no substitution to mis-apply), which replays
# the real 2026-06-21 defect and asserts the near-misses stay silent.
#
# HONEST LIMIT, stated rather than discovered later (§9). This proves the
# document is PARSEABLE, not that the job passes, that the schema is valid, or
# that CI ran. It narrows the class of defects that can stop CI starting; it says
# nothing about a gate that runs and whose verdict nobody reads — which is
# CI-GATE-HEALTH.8's subject, not this one's.
#
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "${ROOT}"

note() { printf '[workflow-parse] %s\n' "$1" >&2; }
ok()   { printf '[workflow-parse] ok: %s\n' "$1" >&2; }

# Tracked only: an untracked workflow is not what GitHub will read, and a gate
# must run after `git add` to see newly staged content.
FILES=()
while IFS= read -r f; do
  [ -n "${f}" ] && FILES+=("${f}")
done < <(git ls-files \
  '.github/workflows/*.yml' '.github/workflows/*.yaml' \
  'action.yml' 'action.yaml' '*/action.yml' '*/action.yaml')

if [ "${#FILES[@]}" -eq 0 ]; then
  note "FAIL: no tracked workflow or composite-action file found."
  note "  Either .github/workflows/ is empty or this scan is broken. Failing"
  note "  rather than passing vacuously: a check that scans nothing proves nothing."
  exit 1
fi

# THE PARSER MUST EXIST. Its absence is a breach, not a skip.
if ! command -v ruby >/dev/null 2>&1; then
  note "FAIL: no YAML parser available — ruby is not on PATH."
  note "  This is deliberately a FAILURE, not a skip. A check that silently"
  note "  degrades to 'the file exists' proves nothing, and would degrade exactly"
  note "  where a backstop matters most (a fresh clone, a bare runner)."
  note "  ruby ships psych in its standard library on macOS and ubuntu-latest."
  note "  python3 here has no pyyaml, which is why ruby is the parser."
  exit 1
fi
if ! ruby -ryaml -e 'exit 0' >/dev/null 2>&1; then
  note "FAIL: ruby is present but cannot load psych (ruby -ryaml failed)."
  note "  Same rule as above: no parser is a breach, never a skip."
  exit 1
fi

report="$(ruby -ryaml -e '
  ARGV.each do |f|
    begin
      stream = Psych.parse_stream(File.read(f))
      docs = stream.children
      if docs.empty?
        puts "SHAPE\t#{f}\tthe file parses but contains NO document (it is empty)"
        next
      end
      bad = docs.reject { |d| d.children.first.is_a?(Psych::Nodes::Mapping) }
      if bad.empty?
        puts "OK\t#{f}\t#{docs.length}"
      else
        puts "SHAPE\t#{f}\tparses, but a document root is not a mapping"
      end
    rescue Psych::SyntaxError => e
      puts "FAIL\t#{f}\t#{e.line}\t#{e.column}\t#{e.problem}"
    rescue => e
      puts "FAIL\t#{f}\t0\t0\t#{e.class}: #{e.message}"
    end
  end
' "${FILES[@]}")"

n_seen="$(printf '%s\n' "${report}" | grep -c . || true)"
n_ok="$(printf '%s\n' "${report}" | grep -c '^OK	' || true)"
n_bad="$(( n_seen - n_ok ))"

# Derived floor: every file handed to the parser must come back with a verdict.
if [ "${n_seen}" -ne "${#FILES[@]}" ]; then
  note "FAIL: handed ${#FILES[@]} file(s) to the parser but got ${n_seen} verdict(s)."
  note "  A missing verdict is an invisible skip, so this fails rather than"
  note "  reporting a clean run over a subset. Fix the scan, do not lower the floor."
  exit 1
fi

if [ "${n_bad}" -ne 0 ]; then
  printf '%s\n' "${report}" | awk -F'\t' '
    $1=="FAIL"  { printf "[workflow-parse] FAIL: %s:%s:%s does not parse — %s\n", $2, $3, $4, $5 > "/dev/stderr" }
    $1=="SHAPE" { printf "[workflow-parse] FAIL: %s — %s\n", $2, $3 > "/dev/stderr" }'
  note ""
  note "  GitHub cannot schedule a workflow it cannot parse. It does not report the"
  note "  error where you would look for it: the run shows zero jobs, and the"
  note "  workflows API lists the file under its PATH instead of its name: key."
  note "  That is the signature, and it is easy to read as 'no run happened'."
  note ""
  note "  The defect this gate exists for is spec-level and looks fine to a human:"
  note "  a PLAIN (unquoted) YAML scalar may not contain a colon followed by a"
  note "  space, so an ordinary one-line shell step such as"
  note ""
  note '      run: echo "Self-test skipped clean: no downstream tools"'
  note ""
  note "  aborts the whole document. Use a BLOCK scalar (run: followed by a pipe"
  note "  character on its own) or quote the value. Do not reword the message."
  note ""
  note "  Scanned ${n_seen} tracked workflow / composite-action file(s)."
  note "WORKFLOW-PARSE breached — commit blocked. See"
  note "docs/tasks/CI-GATE-HEALTH.md (.2 repaired it, .7 gated it)"
  note "and docs/knowledge/plain-yaml-scalar-cannot-hold-colon-space.md."
  exit 1
fi

ok "${n_ok} tracked workflow / composite-action file(s) parse and carry a mapping document"
exit 0
