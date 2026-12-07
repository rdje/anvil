#!/usr/bin/env bash
# Probe matrix for scripts/hooks/block_status_destroying_pipe.sh
set -o pipefail
cd "$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)" || exit 1

# BLOCK_HOOK lets the baseline control point this probe at a PREVIOUS version of
# the hook — `git show HEAD:...` into a file, then re-run — so "the widened
# allowlist is load-bearing" is a re-runnable measurement rather than a claim.
# That is decision 0047 rung R1: a git-derived baseline has no match step, so it
# cannot silently no-op the way a `sed -i` mutation can. Admissible as a seam
# because the hook path is INPUT to this probe, never the subject of an
# assertion — see [[test-seam-bypassing-the-extraction-under-test]].
H="${BLOCK_HOOK:-scripts/hooks/block_status_destroying_pipe.sh}"
pass=0; fail=0

probe() {
  want="$1"; shift
  cmdtext="$1"
  printf '%s' "$cmdtext" | jq -Rs '{tool_input:{command:.}}' | bash "$H" >/dev/null 2>&1
  r=$?
  case "$r" in
    0) got="allow" ;;
    2) got="BLOCK" ;;
    *) got="unexpected exit $r" ;;
  esac
  if [ "$got" = "$want" ]; then
    pass=$((pass+1)); printf '  ok   %-5s %s\n' "$got" "$(printf '%s' "$cmdtext" | head -1 | cut -c1-92)"
  else
    fail=$((fail+1)); printf '  FAIL want=%s got=%s : %s\n' "$want" "$got" "$(printf '%s' "$cmdtext" | head -1 | cut -c1-92)"
  fi
}

echo "=== MUST BLOCK (the real fault) ==="
probe BLOCK 'cargo test 2>&1 | tail -25'
probe BLOCK 'bash scripts/ram_guard.sh --threshold 90 -- cargo test 2>&1 | tail -25'
probe BLOCK 'scripts/ram_guard.sh --threshold 90 -- cargo test | tail -5'
probe BLOCK 'cargo clippy --all-targets -- -D warnings | tail -3'
probe BLOCK 'cargo test | grep FAILED'
probe BLOCK 'bash scripts/check_doctrines.sh 2>&1 | tail -13'
probe BLOCK 'mdbook build book 2>&1 | tail -5'
probe BLOCK 'bash scripts/verify_changes_archive.sh | tail -2'
probe BLOCK 'cd . && cargo test | tail -4'
probe BLOCK 'git status --short; cargo test 2>&1 | tail -10'

echo "=== MUST BLOCK — the git heads added at UNGATED-PRACTICE-AUDIT.4 ==="
echo "    (a piped commit reports 0 even when rejected, which is what makes a"
echo "     following '&& truncate' — safe unpiped — destroy an unlanded message)"
probe BLOCK 'git commit -F git_message_brief.txt | tail -14'
probe BLOCK 'git --no-pager commit -F git_message_brief.txt | tail -3'
probe BLOCK 'git commit -F git_message_brief.txt | tail -5 && truncate -s 0 git_message_brief.txt'
probe BLOCK 'git push | tail -5'
probe BLOCK 'git push origin main 2>&1 | tail -3'

echo "=== MUST ALLOW — the cry-wolf surface the git heads newly create ==="
probe allow 'git --no-pager commit -F git_message_brief.txt'
probe allow 'scripts/commit_slice.sh | tail -3'
probe allow 'git log --grep UNGATED --oneline | head -5'
probe allow 'git status --short | grep -c commit'
probe allow 'git show --stat HEAD | head -20'
probe allow 'git log -1 --format=%s | cat'
probe allow "echo 'git commit -F brief | tail -3' >> .cache/notes.txt"

echo "=== MUST ALLOW (no crying wolf) ==="
probe allow 'scripts/ram_guard.sh --threshold 90 --log .cache/t.log -- cargo test | tail -5'
probe allow 'bash scripts/ram_guard.sh --log .cache/t.log --tail 40 -- cargo test 2>&1 | tail -50'
probe allow 'git log --oneline | tail -5'
probe allow 'ls -la | head -20'
probe allow 'grep -rn foo src/ | wc -l'
probe allow 'cargo test'
probe allow 'cargo test > .cache/x.log 2>&1; echo "EXIT=$?"; tail -25 .cache/x.log'
probe allow 'git grep -n CHANGES | head -3'
probe allow 'echo hi || true'
probe allow 'git diff --stat | tail -20'
probe allow 'bash scripts/check_markdown_tables.sh > .cache/m.log 2>&1; echo "EXIT=$?"; tail -2 .cache/m.log'

echo "=== MUST BLOCK — the verdict scripts added since .4 (UNGATED-PRACTICE-AUDIT.13) ==="
echo "    (.4 fixed the script half of the head list; the repository kept minting"
echo "     verdict carriers, and hygiene.sh --with-tests RUNS cargo test — so the"
echo "     guard was bypassable by wrapping the very head it blocks)"
probe BLOCK 'scripts/hygiene.sh --with-tests | tail -5'
probe BLOCK 'scripts/hygiene.sh 2>&1 | tail -3'
probe BLOCK 'bash scripts/book_gate.sh | tail -5'
probe BLOCK 'scripts/ci_verdict.sh | tail -3'
probe BLOCK 'scripts/pin_freshness.sh | tail -3'
probe BLOCK 'bash scripts/control_km_evidence.sh | tail -2'
# Segment splitting still applies to the new heads: the offender is the SECOND
# segment, so a head reached through `;` must block exactly as it does alone.
probe BLOCK 'true; scripts/hygiene.sh --with-tests | tail -1'

echo "=== MUST ALLOW — the cry-wolf surface those heads newly create ==="
probe allow 'scripts/hygiene.sh --with-tests'
probe allow 'scripts/hygiene.sh --print-toolchain'
probe allow 'scripts/hygiene.sh > .cache/h.log 2>&1; echo "EXIT=$?"; tail -6 .cache/h.log'
probe allow 'ls scripts/ | grep hygiene'
probe allow "echo 'redirect, never pipe hygiene' >> .cache/notes.txt"

echo "=== THE DERIVATION — every '<name>: EXIT' carrier is a head or a NAMED exemption ==="
echo "    (the join that had no subject: .4's member list could not fall out of"
echo "     date against anything, which is why four carriers landed unguarded)"
carriers=0
for f in scripts/*.sh; do
  grep -Eq '(printf|echo).*[a-z_]+: EXIT' "$f" || continue
  carriers=$((carriers+1))
  case "$(basename "$f")" in
    # ram_guard is exempt WITH --log (the log keeps the transcript); probed here
    # WITHOUT it, which must still block.
    ram_guard.sh)    probe BLOCK "$f --threshold 90 -- cargo test | tail -3" ;;
    # commit_slice was ruled ALLOWED at .4 and is NOT reversed at .13. Asserted
    # as a row so reversing the exemption becomes a visible act.
    commit_slice.sh) probe allow "$f | tail -3" ;;
    *)               probe BLOCK "$f | tail -1" ;;
  esac
done
if [ "$carriers" -lt 6 ]; then
  fail=$((fail+1))
  printf '  FAIL floor: only %s verdict carrier(s) derived — the grep matched almost\n' "$carriers"
  printf '        nothing, so every row in this section is vacuous (TOOLBOX.md §7)\n'
else
  pass=$((pass+1))
  printf '  ok   floor: %s verdict carrier(s) derived, each probed\n' "$carriers"
fi

echo "=== THE REGRESSION THAT PROMPTED THE REPAIR (heredoc pipes + safe redirect) ==="
probe allow "$(printf 'python3 - <<PYEOF\nrow=("| 2026-08-08 | .3 | ran scripts/ram_guard.sh and cargo test | ok |")\nprint(row)\nPYEOF\nbash scripts/check_markdown_tables.sh > .cache/m.log 2>&1; echo "EXIT=$?"')"

echo "=== QUOTED AND ESCAPED TEXT, WITH AND WITHOUT A REAL PIPE ==="
probe allow "scripts/negative_control.sh probe subject 'alt|other'"
probe allow 'cargo test "a|b; c&&d||e"'
probe allow 'cargo test a\|b'
probe allow 'cargo test # retained comment | tail -3'
probe allow 'cargo test >| .cache/run.log'
probe BLOCK "cargo test 'case;other' | tail -1"
probe BLOCK "cargo test 'case|other' | tail -1"
probe BLOCK 'cargo test "case&&other||more" | tail -1'
probe BLOCK 'cargo test |& tail -1'
probe BLOCK 'scripts/ram_guard.sh --log .cache/test.log -- cargo test | tail -1; cargo test | tail -1'

echo "=== HERE-DOCUMENT DATA AND SURROUNDING COMMANDS ==="
probe allow "$(printf "cat <<'EOF'\ncargo test | tail -1\nEOF\n")"
probe allow "$(printf 'cat <<"EOF"\ncargo test | tail -1\nEOF\n')"
probe allow "$(printf 'cat <<EOF\ncargo test | tail -1\nEOF\n')"
probe allow "$(printf 'cat <<-EOF\n\tcargo test | tail -1\n\tEOF\n')"
probe allow "$(printf "cat <<A <<'B'\ncargo test | tail -1\nA\ncargo check | tail -1\nB\n")"
probe BLOCK "$(printf 'cargo test <<EOF | tail -1\ndata\nEOF\n')"
probe BLOCK "$(printf 'cat <<EOF\ncargo test | tail -1\nEOF\ncargo check | tail -1\n')"
probe BLOCK "$(printf 'cat <<< "EOF"\ncargo test | tail -1\nEOF\n')"
probe BLOCK "$(printf 'echo $((1 << SHIFT))\ncargo test | tail -1\nSHIFT\n')"
probe BLOCK "$(printf 'cat <<EOF\ncargo test | tail -1\n')"
probe BLOCK "$(printf 'cat <<EOF\n$(\ncargo test | tail -1\n)\nEOF\n')"
probe BLOCK "$(printf "printf 'start\n<<EOF\nend'\ncargo test | tail -1\nEOF\n")"

echo "=== THE WRAPPER'S ACTUAL LOG OPTION ==="
probe allow 'bash scripts/ram_guard.sh "--log" ".cache/run file.log" -- cargo test | tail -1'
probe BLOCK 'scripts/ram_guard.sh -- printf "%s" --log | tail -1'
probe BLOCK 'scripts/ram_guard.sh --log=.cache/run.log -- cargo test | tail -1'
probe BLOCK 'scripts/ram_guard.sh --log "" -- cargo test | tail -1'
probe BLOCK 'scripts/ram_guard.sh --log >.cache/run.log -- cargo test | tail -1'
probe BLOCK 'scripts/ram_guard.sh --log | tail -1'
probe BLOCK 'scripts/ram_guard.sh -- cargo test | echo --log .cache/run.log'
probe BLOCK 'scripts/ram_guard.sh --tail --log -- cargo test | tail -1'

echo "=== FAIL-OPEN ==="
printf '' | bash "$H" >/dev/null 2>&1; echo "  empty stdin -> exit $? (want 0)"
printf 'not json' | bash "$H" >/dev/null 2>&1; echo "  garbage     -> exit $? (want 0)"

echo
echo "PASS=$pass FAIL=$fail"
[ "$fail" -eq 0 ]
