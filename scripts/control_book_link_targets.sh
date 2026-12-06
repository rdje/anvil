#!/usr/bin/env bash
#
# BOOK-LINK-INTEGRITY.3 — negative + positive controls for
# scripts/check_book_link_targets.sh.
#
# Discipline enforced here, learned at USER-GUIDE-CLI-TABLE-SHADOW.7:
#   1. a control proves the check CAN fire,
#   2. the vacuity probe proves it fires on the RIGHT input,
#   3. asserting the mutation LANDED proves the experiment ran at all —
#      and only (3) is routinely skipped. A substitution that silently fails
#      to match leaves the tree unchanged, the check passes, and that is
#      indistinguishable from a control that correctly did not fire.
#
# Run from the repository root:  bash scripts/control_book_link_targets.sh
#
# PROMOTED OUT OF `.cache/` AT `CLAIM-VERIFICATION-ADOPTION.1f` (`2026-08-15`).
# `BOOK-LINK-INTEGRITY.1` kept this and its two sibling instruments untracked
# *by design*, because `.3` and not `.1` was to decide whether a mechanism was
# warranted and "committing a script under scripts/ would preempt that". `.3`
# HAS since decided — it produced `scripts/check_book_link_targets.sh` and the
# `BOOK-LINK-TARGETS` doctrine — and the tree is now `closed`, so the stated
# reason expired and nothing re-examined it. Until this promotion, a REGISTERED
# doctrine had no tracked control, and `CLAIM-VERIFICATION-ADOPTION.1c`'s sweep
# of "every control this repository tracks" could not see this one.
# Re-run verdict at promotion: 10 rows, 0 failed, unchanged from `.cache/`.
#
set -uo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.." || exit 2

broken() { printf 'BROKEN %s\n' "$1" >&2; exit 2; }

VICTIM="book/src/faq.md"
CHECK="scripts/check_book_link_targets.sh"
pass=0; fail=0

# The check looks up tracked chapter paths through Git and reads their contents
# relative to its own checkout. Use the same index with copies of those files.
git_dir=$(git rev-parse --absolute-git-dir) || broken "cannot locate repository"
git_index=$(git rev-parse --path-format=absolute --git-path index) || broken "cannot locate Git index"
mkdir -p .cache/scratch || broken "cannot create book-link fixture directory"
fixture=$(mktemp -d "$PWD/.cache/scratch/book-link-control.XXXXXXXX") || broken "cannot create book-link fixture"
trap 'rm -rf -- "$fixture"' EXIT

git ls-files -z -- book/src > "$fixture/paths" || broken "cannot list tracked book files"
while IFS= read -r -d '' path; do
  mkdir -p "$fixture/$(dirname -- "$path")" || broken "cannot prepare fixture for $path"
  cp -- "$path" "$fixture/$path" || broken "cannot copy $path"
done < "$fixture/paths"
mkdir -p "$fixture/scripts" || broken "cannot prepare fixture scripts"
cp -- "$CHECK" "$fixture/$CHECK" || broken "cannot copy book-link check"
cp -- "$fixture/$VICTIM" "$fixture/faq.baseline" || broken "cannot copy baseline chapter"

export GIT_DIR="$git_dir" GIT_INDEX_FILE="$git_index" GIT_WORK_TREE="$fixture" GIT_OPTIONAL_LOCKS=0
cd "$fixture" || broken "cannot enter book-link fixture"
BACKUP="faq.baseline"
bash "$CHECK" || broken "book-link fixture failed before its first test"

# probe <name> <expect: FIRE|SILENT> <marker-that-must-appear> <text-to-append>
probe() {
  local name="$1" expect="$2" marker="$3" body="$4"
  cp -- "$BACKUP" "$VICTIM" || broken "cannot reset fixture chapter"
  printf '%s\n' "$body" >> "$VICTIM" || broken "cannot write fixture chapter"

  # (3) prove the sabotage landed before reading any verdict.
  if ! grep -qF -- "$marker" "$VICTIM"; then
    printf 'BROKEN  %-42s mutation did NOT land — experiment never ran\n' "$name"
    fail=$((fail+1)); return
  fi

  local out rc
  out="$(bash "$CHECK" 2>&1)"; rc=$?
  local got=BROKEN
  if [ "$rc" -eq 0 ]; then
    got=SILENT
  elif [ "$rc" -eq 1 ] && grep -qF "[book-links] FAIL: $VICTIM:" <<< "$out" \
      && grep -qF -- "$marker" <<< "$out"; then
    got=FIRE
  fi
  if [ "$got" = BROKEN ]; then
    printf '%s\n' "$out" >&2
    broken "$name did not produce the expected link diagnostic (exit $rc)"
  fi

  if [ "$got" = "$expect" ]; then
    printf 'ok      %-42s %s (exit %d)\n' "$name" "$got" "$rc"
    pass=$((pass+1))
  else
    printf 'FAIL    %-42s expected %s, got %s (exit %d)\n' "$name" "$expect" "$got" "$rc"
    printf '%s\n' "$out" | sed 's/^/          /'
    fail=$((fail+1))
  fi
}

echo "=== controls that MUST FIRE (the check can detect the defect) ==="

probe "escape: repo-root link" FIRE '../../CHANGES.md' \
'
[escape probe](../../CHANGES.md)'

probe "escape: repo-root link with fragment" FIRE '../../USER_GUIDE.md#knobs' \
'
[escape probe 2](../../USER_GUIDE.md#knobs)'

probe "missing: dead in-book chapter" FIRE 'does-not-exist-xyz.md' \
'
[missing probe](does-not-exist-xyz.md)'

probe "escape: link TEXT WRAPPED across a newline" FIRE '../../ROADMAP.md' \
'
[a wrapped escape
probe](../../ROADMAP.md)'

echo
echo "=== controls that MUST STAY SILENT (the check does not cry wolf) ==="

probe "fenced dead link is an example" SILENT 'fenced-not-a-link-xyz.md' \
'
```markdown
[this is documentation, not a link](fenced-not-a-link-xyz.md)
[nor is this](../../CHANGES.md)
```'

probe "valid in-book chapter link" SILENT 'knobs.md' \
'
[valid probe](knobs.md)'

probe "external http link" SILENT 'example.invalid' \
'
[external probe](https://example.invalid/nope.md)'

probe "in-page anchor" SILENT '#no-such-heading-probe' \
'
[anchor probe](#no-such-heading-probe)'

probe "image is not a link" SILENT 'no-such-image-xyz.png' \
'
![alt text](no-such-image-xyz.png)'

cp -- "$BACKUP" "$VICTIM" || broken "cannot reset fixture for the extractor control"
echo
echo "=== count-floor control: a broken extractor must FAIL, not pass ==="
# Neuter the inline-link regex so it matches nothing, exactly as a bad edit would.
tmp="scripts/check_floor_probe.sh"
sed 's/(?<!!)\\\[(?:\[^\\\]\\\\\]|\\\\.)\*\\\]/(?<!!)\\[ZZZ_NEVER_MATCHES/' "$CHECK" > "$tmp" \
  || broken "cannot prepare extractor control"
if cmp -s "$CHECK" "$tmp"; then
  echo "BROKEN  count-floor probe                    mutation did NOT land"
  fail=$((fail+1))
else
  out="$(bash "$tmp" 2>&1)"; rc=$?
  if [ "$rc" -eq 1 ] && grep -qF "BROKEN EXTRACTOR" <<< "$out"; then
    printf 'ok      %-42s FIRE on the floor, not a vacuous pass (exit %d)\n' "count-floor: extractor neutered" "$rc"
    pass=$((pass+1))
  else
    printf 'FAIL    %-42s expected a floor failure, got exit %d\n' "count-floor: extractor neutered" "$rc"
    printf '%s\n' "$out" | sed 's/^/          /'
    fail=$((fail+1))
  fi
fi

echo
echo "=== clean fixture check ==="
bash "$CHECK" || broken "book-link fixture failed its final baseline"
echo
echo "passed=$pass failed=$fail"
[ "$fail" -eq 0 ]
