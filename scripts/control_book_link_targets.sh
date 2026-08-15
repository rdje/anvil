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
cd "$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

VICTIM="book/src/faq.md"
BACKUP=".cache/faq.md.control-backup"
CHECK="scripts/check_book_link_targets.sh"
pass=0; fail=0

cleanup() { cp "$BACKUP" "$VICTIM"; }
trap cleanup EXIT

cp "$VICTIM" "$BACKUP"

# probe <name> <expect: FIRE|SILENT> <marker-that-must-appear> <text-to-append>
probe() {
  local name="$1" expect="$2" marker="$3" body="$4"
  cp "$BACKUP" "$VICTIM"
  printf '%s\n' "$body" >> "$VICTIM"

  # (3) prove the sabotage landed before reading any verdict.
  if ! grep -qF "$marker" "$VICTIM"; then
    printf 'BROKEN  %-42s mutation did NOT land — experiment never ran\n' "$name"
    fail=$((fail+1)); return
  fi

  local out rc
  out="$(bash "$CHECK" 2>&1)"; rc=$?
  local got; if [ "$rc" -ne 0 ]; then got=FIRE; else got=SILENT; fi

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

probe "escape: link TEXT WRAPPED across a newline" FIRE 'wrapped escape' \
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

cleanup
echo
echo "=== count-floor control: a broken extractor must FAIL, not pass ==="
# Neuter the inline-link regex so it matches nothing, exactly as a bad edit would.
tmp=".cache/check_floor_probe.sh"
sed 's/(?<!!)\\\[(?:\[^\\\]\\\\\]|\\\\.)\*\\\]/(?<!!)\\[ZZZ_NEVER_MATCHES/' "$CHECK" > "$tmp"
if diff -q "$CHECK" "$tmp" >/dev/null; then
  echo "BROKEN  count-floor probe                    mutation did NOT land"
  fail=$((fail+1))
else
  out="$(bash "$tmp" 2>&1)"; rc=$?
  if [ "$rc" -ne 0 ] && printf '%s' "$out" | grep -q "BROKEN EXTRACTOR"; then
    printf 'ok      %-42s FIRE on the floor, not a vacuous pass (exit %d)\n' "count-floor: extractor neutered" "$rc"
    pass=$((pass+1))
  else
    printf 'FAIL    %-42s expected a floor failure, got exit %d\n' "count-floor: extractor neutered" "$rc"
    printf '%s\n' "$out" | sed 's/^/          /'
    fail=$((fail+1))
  fi
fi
rm -f "$tmp"

echo
echo "=== baseline restored ==="
bash "$CHECK" && echo "baseline: clean"
echo
echo "passed=$pass failed=$fail"
[ "$fail" -eq 0 ]
