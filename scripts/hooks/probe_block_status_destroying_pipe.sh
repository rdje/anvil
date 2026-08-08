#!/usr/bin/env bash
# Probe matrix for scripts/hooks/block_status_destroying_pipe.sh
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
  got="allow"; [ "$r" -eq 2 ] && got="BLOCK"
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
probe BLOCK 'cd /Volumes/SSD/Documents/github/anvil && cargo test | tail -4'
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

echo "=== THE REGRESSION THAT PROMPTED THE REPAIR (heredoc pipes + safe redirect) ==="
probe allow "$(printf 'python3 - <<PYEOF\nrow=("| 2026-08-08 | .3 | ran scripts/ram_guard.sh and cargo test | ok |")\nprint(row)\nPYEOF\nbash scripts/check_markdown_tables.sh > .cache/m.log 2>&1; echo "EXIT=$?"')"

echo "=== FAIL-OPEN ==="
printf '' | bash "$H" >/dev/null 2>&1; echo "  empty stdin -> exit $? (want 0)"
printf 'not json' | bash "$H" >/dev/null 2>&1; echo "  garbage     -> exit $? (want 0)"

echo
echo "PASS=$pass FAIL=$fail"
[ "$fail" -eq 0 ]
