#!/usr/bin/env bash
# negative_control.sh — the mutation half of a negative control, and the only part
# of one that fails silently.
#
# WHY THIS EXISTS (decision 0047, from NEGATIVE-CONTROL-HARNESS.1's measurement):
# a negative control needs three legs — the check CAN fire, it fires on the RIGHT
# INPUT (the DOCTRINE_ENFORCEMENT.md §9 vacuity probe), and THE EXPERIMENT RAN AT
# ALL. Only the third fails silently, and it does so in one primitive: `sed -i`
# and `perl -pi -e` exit 0 whether or not the pattern matched, so a mistyped
# substitution leaves the tree unchanged, the check passes, and that reads exactly
# like a control that correctly did not fire. Measured over 39 recorded control
# episodes in docs/tasks/*.md, leg 3 was reported in 2.
#
# So this tool refuses to no-op. `apply` exits nonzero when the substitution count
# is zero, BEFORE any verdict can be read, and it distinguishes that from a broken
# expression rather than reporting one status for both.
#
# PREFER NOT TO NEED IT (decision 0047, rung R1). A mutation with no *match* step
# cannot fail this way, so where a control can be written as one, write it there
# and this tool is unnecessary:
#   - in-language, inside a #[test]   (src/ir/case_qualifier.rs breaks its fixture
#     with a Rust statement, after asserting the fixture is clean beforehand)
#   - compiler-checked                 (the landing IS the E0624 / E0616 diagnostic)
#   - a constructed fixture            (README-POLICY-ADOPTION.3's isolated root)
#   - a `git show HEAD:` baseline      (LIVE-DOC-REGISTRY-SHADOWS.1)
#   - a mutation-free test seam        (DOCTRINE_STAGED_OVERRIDE), admissible only
#     where the seam does not bypass the extraction under test.
# This tool is rung R2: for when the subject genuinely IS file text.
#
# CONTRACT NOTE. This is an INSTRUMENT, not a doctrine check, and it is
# deliberately absent from scripts/check_doctrines.sh — per decision 0047 (C) a
# control's mutation is reverted before the commit by construction, so there is
# nothing for a gate to read. It therefore meets the DOCTRINE_ENFORCEMENT.md §4
# contract on determinism, path-agnosticism and exit-code-as-verdict, and
# knowingly departs from §4(4) "mutates nothing": mutating is the job. The
# mutation is bounded — every `apply` writes a backup first and every `restore`
# is verified with `cmp` AND against the backup's permission bits. That second
# half arrived at `NEGATIVE-CONTROL-MODE-FIDELITY.1`: `mv` replaces the inode, so
# an executable subject came back at 0644 while `cmp` still said byte-identical,
# and the success message said so too. Measured on an executable carrier, because
# on a 0644 file the bit cannot be lost and every row would pass regardless.
#
# AND A CHECK THAT ALREADY FAILS FIRES ON ANYTHING (`TRUST-HARDENING.42`). `probe`
# reads a failing check as a control that fired, and the line it prints is the same
# whether the mutation did that or the check was failing anyway. In `TRUST-HARDENING.34`
# all four controls fired on a test whose config panicked before it generated anything,
# and in `.37` on a pinned test that was already failing. Both were caught by reading
# around the verdict and not by the verdict. So `probe ... fires` runs the check on the
# unmodified tree first, and refuses with exit 3, with the subject untouched, if it
# fails. `baseline` lets a batch share one such run: see below.
#
# USAGE
#   negative_control.sh apply    <file> <perl-substitution>
#   negative_control.sh restore  <file>
#   negative_control.sh probe    <file> <perl-substitution> <expectation> <cmd...>
#   negative_control.sh baseline <cmd...>
#   negative_control.sh --self-test
#
# `baseline` runs the check once on the unmodified tree and, if it passes, stamps
# that. A later `probe ... fires` skips its own run only when the tree git can see is
# byte-identical to the stamped one, and its check ENDS WITH the stamped command, so
# `baseline cargo test --test x` covers `probe f s fires wrap.sh NAME cargo test --test
# x` and vouches for nothing else. `restore` is verified byte-identical, so a stamp stays
# good across a batch, and any other edit to a file git can see voids it. An ignored
# file is not seen, so stamp no check that reads one you are editing.
#
# `fires` checks the exit status. `fires-test:NAME` requires a standard Cargo
# test failure row for NAME. `fires-compile` requires Cargo's compiler-error
# summary. `silent` requires exit zero. The probe log is kept under scratch.
# Subjects are local files in the checkout. The backup records the relative
# subject path, so `restore` still works when the checkout and cache move together.
#
# EXIT STATUS
#   0  the requested operation succeeded (for `probe`: the observed verdict
#      matched the declared expectation)
#   1  usage / environment error, or a `probe` whose verdict contradicted its
#      expectation, or a restore that did not reproduce the backup — in BYTES or
#      in MODE. `apply` also exits 1 if it changed the subject's permission bits,
#      which it repairs before reporting (`NEGATIVE-CONTROL-MODE-FIDELITY.1`):
#      the tree a control reads its verdict from must differ from the baseline in
#      the mutation and in nothing else.
#   2  the substitution expression itself is broken (a perl compile error)
#   3  the check already fails with no mutation, so it firing would say nothing.
#      Fix the check. `baseline` exits 3 for the same reason.
#   9  THE ONE THIS TOOL EXISTS FOR: the substitution matched nothing, so the
#      experiment never ran. Not a finding about the check.
set -euo pipefail

ROOT="$(cd -P "$(dirname "${BASH_SOURCE[0]}")/.." && printf '%s/.' "$PWD")"
ROOT="${ROOT%/.}"
# On-volume, repo-root-derived, never the OS temp dir (decision 0031).
BACKUP_DIR="${NEGATIVE_CONTROL_BACKUP_DIR:-.cache/negative-control}"
case "$BACKUP_DIR" in /*) ;; *) BACKUP_DIR="$ROOT/$BACKUP_DIR" ;; esac
PROBE_LOG_ROOT="$ROOT/.cache/scratch/negative-control-probes"

say()  { printf 'negative-control: %s\n' "$1"; }
warn() { printf 'negative-control: %s\n' "$1" >&2; }
die()  { warn "$1"; exit "${2:-1}"; }

# The permission bits of FILE, as an octal string, or a hard failure.
#
# `NEGATIVE-CONTROL-MODE-FIDELITY.1`. There is no portable `stat` flag: BSD/macOS
# spells it `-f %Lp`, GNU `-c %a`. Both are tried and a file whose mode cannot be
# read is a FLOOR rather than a silent skip — a mode assertion that quietly stops
# asserting is worse than no assertion, because the message keeps claiming it.
mode_of() {
  # THE EXIT CODE IS NOT THE VERDICT HERE, AND ASSUMING IT WAS COST A WRONG READING.
  # GNU `stat -f` is not "the BSD flag failing": it means *filesystem status*, so it
  # SUCCEEDS and prints block counts. A first draft tried BSD then GNU and took the
  # first zero exit, which on a GNU host silently returned a paragraph about apfs —
  # and `chmod` then rejected it, which is the loud end of a class whose quiet end is
  # a mode comparison between two pieces of garbage. So the OUTPUT is validated
  # rather than the status, and the order stops mattering.
  local m
  for m in "$(stat -c '%a' "$1" 2>/dev/null || true)" "$(stat -f '%Lp' "$1" 2>/dev/null || true)"; do
    case "$m" in
      [0-7][0-7][0-7] | [0-7][0-7][0-7][0-7]) printf '%s' "$m"; return 0 ;;
    esac
  done
  die "cannot read the mode of $1 — neither GNU (-c %a) nor BSD (-f %Lp) stat produced octal permission bits, so the mode assertion cannot run" 1
}

with_backup_lock() (
  case "$BACKUP_DIR" in "$ROOT"/.cache/?*) ;; *) die "backup directory must be under .cache in the checkout" ;; esac
  case "$BACKUP_DIR/" in */../*) die "backup directory must not contain '..'" ;; esac
  # Resolve the closest existing parent before creating anything. This also
  # checks the device for a directory mounted under the checkout.
  local parent="$BACKUP_DIR" actual
  while [ ! -e "$parent" ] && [ ! -L "$parent" ]; do parent="${parent%/*}"; done
  actual="$(cd -P -- "$parent" && printf '%s/.' "$PWD")" || die "cannot open backup directory"
  case "${actual%/.}" in "$ROOT"|"$ROOT"/.cache|"$ROOT"/.cache/*) ;; *) die "backup directory resolves outside the checkout cache" ;; esac
  perl -e 'my @root = stat($ARGV[0]); my @parent = stat($ARGV[1]);
    exit(@root && @parent && $root[0] == $parent[0] ? 0 : 1)' "$ROOT" "$parent" \
    || die "backup directory must be on the checkout volume"
  mkdir -p "$BACKUP_DIR" || die "cannot create backup directory"
  exec 9>>"$BACKUP_DIR/.lock" || die "cannot open backup lock"
  # Keep the lock in this shell across apply, check and restore. Leave the lock
  # file in place so every invocation opens the same inode.
  perl -MFcntl=:flock -e 'open(my $lock, ">&=9") or die $!;
    flock($lock, LOCK_EX | LOCK_NB) or die $!' 2>/dev/null \
    || die "another negative control holds the backup lock, or locking failed"
  "$@"
)

subject_path() {
  local file="$1" parent
  case "$file" in /*) ;; *) file="$PWD/$file" ;; esac
  parent="$(cd -P -- "${file%/*}/" && printf '%s/.' "$PWD")" || die "cannot open the subject directory"
  file="${parent%/.}/${file##*/}"
  case "$file" in "$ROOT"/*) ;; *) die "subject must be inside the checkout" ;; esac
  [ ! -L "$file" ] || die "subject is a symbolic link: ${file#"$ROOT"/}"
  printf '%s/.' "$file"
}

backup_path_for() {
  local digest
  digest="$(printf '%s' "${1#"$ROOT"/}" | shasum -a 256)" || return 1
  printf '%s/v2/%s' "$BACKUP_DIR" "${digest%% *}"
}

check_legacy_backups() {
  local legacy
  for legacy in "$BACKUP_DIR"/*.orig; do
    [ -e "$legacy" ] || [ -L "$legacy" ] || continue
    die "legacy backup needs manual recovery: ${legacy#"$ROOT"/}. Verify its subject before copying it."
  done
}

check_backup_aliases() {
  local file="$1" record subject
  for record in "$BACKUP_DIR"/v2/*/subject.path; do
    [ -f "${record%/*}/original" ] || continue
    subject="$(cat "$record" && printf '/.')" || die "cannot read the saved backup subject"
    # Case aliases and hard links can name the same file on this filesystem.
    [ ! "$file" -ef "$ROOT/${subject%/.}" ] || die "a backup already exists for ${subject%/.}; restore it first"
  done
}

clear_backup() {
  local slot="$1"
  rm -f "$slot/original" "$slot/subject.path" "$slot/new" && rmdir "$slot"
}

# The whole point of the tool. Applies EXPR to FILE and refuses to report success
# when nothing changed. Slurp mode (-0777) so a multi-line pattern works; add /m
# to the caller's expression when ^ and $ should be per-line.
#
# NEGATIVE_CONTROL_SKIP_COUNT_ASSERT is a seam used ONLY by --self-test, to prove
# the assertion below is load-bearing. It is deliberately a seam and not a source
# edit: a control on THIS tool must not use the primitive this tool exists to
# police, or it inherits the very defect (decision 0047).
apply_mutation() {
  local file expr="$2" slot backup tmp rc mode_before
  file="$(subject_path "$1")" || return 1
  file="${file%/.}"
  [ -f "$file" ] || die "not a file: $file"
  check_legacy_backups
  slot="$(backup_path_for "$file")" || die "cannot compute the backup path"
  backup="$slot/original"
  [ ! -e "$backup" ] || die "a backup already exists for $1 — restore it first: ${backup#"$ROOT"/}"
  check_backup_aliases "$file"
  mode_before="$(mode_of "$file")" || return 1
  mkdir -p "$slot" || die "cannot create the backup slot"
  printf '%s' "${file#"$ROOT"/}" > "$slot/subject.path" || die "cannot record the backup subject"
  cp -p "$file" "$slot/saving" && mv -f "$slot/saving" "$backup" || die "cannot save the original file"

  tmp="$slot/new"
  rc=0
  NC_EXPR="$expr" perl -0777 -pe '
      BEGIN { $n = 0; $bad = 0 }
      $n += eval($ENV{NC_EXPR});
      if ($@) { $bad = 1; warn $@ }
      END { exit($bad ? 2 : ($n > 0 ? 0 : 9)) }
    ' < "$file" > "$tmp" 9>&- || rc=$?

  if [ "$rc" -eq 2 ]; then
    clear_backup "$slot"
    die "the substitution expression is broken (perl could not compile it): $expr" 2
  fi
  if [ "$rc" -eq 9 ] && [ -z "${NEGATIVE_CONTROL_SKIP_COUNT_ASSERT:-}" ]; then
    clear_backup "$slot"
    die "SUBSTITUTION MATCHED NOTHING in $file — the experiment did not run, so no
  verdict from it means anything. This is NOT a finding about the check. Fix the
  expression (escaping is the usual culprit) and re-run:
    $expr" 9
  fi
  if [ "$rc" -ne 0 ] && [ "$rc" -ne 9 ]; then
    clear_backup "$slot"
    die "perl failed with status $rc" 1
  fi

  # THE RESULT IS WRITTEN *INTO* THE SUBJECT, NOT MOVED OVER IT
  # (`NEGATIVE-CONTROL-MODE-FIDELITY.1`, executing this tree's `2026-08-16` ruling
  # §(a) verbatim). `> "$tmp"` creates a fresh file at the umask default and `mv` is
  # a rename, so the temp inode — and its mode — became the subject's: measured on
  # an executable carrier, `755 -> 644`, while `cmp` still reported byte-identity,
  # so the tree was wrong exactly while a control read a verdict from it. A redirect
  # onto the existing path truncates that inode instead of replacing it, which
  # preserves the mode on BSD and GNU alike with no `stat` flavour, and keeps hard
  # links and open handles pointing at the subject.
  #
  # NEGATIVE_CONTROL_SKIP_MODE_PRESERVE is a seam used ONLY by --self-test: it
  # selects the pre-repair primitive, so the control proves the write path is what
  # preserves the mode AND that the assertion below can fire. Same reasoning as the
  # count seam above — a control on THIS tool must not use the primitive this tool
  # exists to police (decision 0047).
  if [ -n "${NEGATIVE_CONTROL_SKIP_MODE_PRESERVE:-}" ]; then
    mv "$tmp" "$file" || die "could not replace $1; run restore to recover it"
  else
    cat "$tmp" > "$file" || die "could not write $1; run restore to recover it"
    rm -f "$tmp"
  fi
  local mode_after; mode_after="$(mode_of "$file")"
  if [ "$mode_after" != "$mode_before" ]; then
    restore_mutation "$file" >/dev/null || die "could not restore $1 after its mode changed"
    die "APPLY CHANGED THE MODE of $file ($mode_before -> $mode_after) — the subject is
  restored and the backup removed. A control that ran against this tree would have
  been reading a file the mutation was not supposed to touch." 1
  fi
  if [ "$rc" -eq 9 ]; then
    say "applied 0 substitutions to $file (count assertion SKIPPED — self-test only)"
  else
    say "applied to $file; backup at ${backup#"$ROOT"/}"
  fi
}

# The half this repo already does by hand 27 times over: prove the revert landed.
restore_mutation() {
  local file slot backup want got
  file="$(subject_path "$1")" || return 1
  file="${file%/.}"
  slot="$(backup_path_for "$file")" || die "cannot compute the backup path"
  backup="$slot/original"
  if [ ! -f "$backup" ]; then
    check_legacy_backups
    die "no backup recorded for $1"
  fi
  printf '%s' "${file#"$ROOT"/}" | cmp -s - "$slot/subject.path" \
    || die "backup subject does not match $1; the backup was kept"
  [ ! -e "$file" ] || [ -f "$file" ] || die "restore destination is not a regular file: $1"
  want="$(mode_of "$backup")" || return 1
  cp "$backup" "$file" || die "could not restore $1; the backup was kept"
  # `cp` onto an EXISTING destination keeps the DESTINATION's mode, so a subject
  # whose bit was already lost stays lost — which is how the old message could say
  # "byte-identical" over a tree that was not identical. The backup carries the
  # original mode (it was made with `cp` onto a fresh path), so it is the authority.
  chmod "$want" "$file" || die "could not restore the mode of $1; the backup was kept"
  cmp -s "$file" "$backup" || die "RESTORE DID NOT REPRODUCE THE BACKUP for $file" 1
  got="$(mode_of "$file")" || return 1
  [ "$got" = "$want" ] || die "RESTORE DID NOT REPRODUCE THE MODE for $file (backup $want, tree $got)" 1
  clear_backup "$slot" || die "restored $1 but could not clear its backup slot"
  # The message claims exactly what was checked, and no more
  # (`NEGATIVE-CONTROL-MODE-FIDELITY.1`): `cmp` proves the bytes, the comparison
  # above proves the mode, and the mode is named so a reader can see which one.
  say "restored $file, verified byte-identical and mode $want against the backup"
}

# apply -> run the check -> compare against the DECLARED expectation -> restore.
# Declaring the expectation up front is what makes a `silent` probe meaningful:
# without it, "the check passed" is the same sentence whether the mutation landed
# or not.
# What a baseline stamp vouches for: the tree git can see, tracked and untracked. The key
# of a repo git cannot read differs from any stamp that was written from a real one, so
# the worst case is one more run.
tree_key() {
  {
    git -C "$ROOT" rev-parse HEAD
    git -C "$ROOT" status --porcelain=v1 --untracked-files=all
    git -C "$ROOT" diff HEAD
    git -C "$ROOT" ls-files -o --exclude-standard -z | (cd "$ROOT" && xargs -0 shasum 2>/dev/null)
  } 2>/dev/null | shasum | cut -d' ' -f1
}

# The stamp holds the tree's key, then the command it ran, one word to a line. It sits
# beside the backups and not among them, since a backup left behind means something.
stamp_path() { printf '%s.baseline' "$BACKUP_DIR"; }

run_baseline() {
  [ "$#" -ge 1 ] || die "baseline needs a command to run"
  local rc=0 stamp
  stamp="$(stamp_path)"
  rm -f "$stamp"
  "$@" 9>&- >/dev/null 2>&1 || rc=$?
  [ "$rc" -eq 0 ] || die "BASELINE FAILED: the check already exits $rc with no mutation, so no control on it can say anything" 3
  mkdir -p "$(dirname "$stamp")"
  { tree_key; printf '%s\n' "$@"; } > "$stamp"
  say "BASELINE OK: the check passes on this tree"
}

# Whether a stamp covers this probe: the same tree, and a check ending in its command.
baseline_covers() {
  local stamp stamped_key now
  stamp="$(stamp_path)"
  [ -f "$stamp" ] || return 1
  stamped_key="$(sed -n 1p "$stamp")"
  [ -n "$stamped_key" ] || return 1
  now="$(tree_key)"
  [ "$now" = "$stamped_key" ] || return 1
  local words=() word
  while IFS= read -r word; do words+=("$word"); done < <(sed 1d "$stamp")
  [ "${#words[@]}" -ge 1 ] && [ "${#words[@]}" -le "$#" ] || return 1
  local tail=("${@: -${#words[@]}}") i
  for i in "${!words[@]}"; do
    [ "${words[$i]}" = "${tail[$i]}" ] || return 1
  done
  return 0
}

probe_outcome() {
  local rc="$1" log="$2"
  if [ "$rc" -eq 0 ]; then
    printf '%s\n' silent
  elif [ "$rc" -eq 101 ] && grep -Eq '^error: could not compile .+ due to [0-9]+ previous errors?([; ].*)?$' "$log"; then
    printf '%s\n' compilation-failed
  elif [ "$rc" -eq 101 ] && grep -Eq '^test .+ \.\.\. FAILED$' "$log"; then
    printf '%s\n' test-failed
  else
    printf '%s\n' failed
  fi
}

probe_matches() {
  local want="$1" observed="$2" log="$3"
  case "$want" in
    silent) [ "$observed" = silent ] ;;
    fires) [ "$observed" != silent ] ;;
    fires-compile) [ "$observed" = compilation-failed ] ;;
    fires-test:*)
      [ "$observed" = test-failed ] && grep -Fxq -- "test ${want#fires-test:} ... FAILED" "$log"
      ;;
  esac
}

run_probe() {
  local file="$1" expr="$2" want="$3"; shift 3
  case "$want" in
    fires|silent|fires-compile|fires-test:?*) ;;
    *) die "expectation must be fires, silent, fires-compile, or fires-test:NAME; got $want" ;;
  esac
  [ "$#" -ge 1 ] || die "probe needs a command to run"

  # NEGATIVE_CONTROL_SKIP_BASELINE is a seam used ONLY by --self-test, to prove this
  # refusal is load-bearing. `silent` needs no run: a check already failing reads as
  # fired, which contradicts the expectation and is reported as that.
  if [ "$want" != silent ] && [ -z "${NEGATIVE_CONTROL_SKIP_BASELINE:-}" ]; then
    if baseline_covers "$@"; then
      say "baseline: covered by the stamp on this tree"
    else
      local before=0
      "$@" 9>&- >/dev/null 2>&1 || before=$?
      [ "$before" -eq 0 ] || die "BASELINE FAILED: the check already exits $before with no mutation, so it firing would say nothing; the subject was not touched" 3
    fi
  fi

  local logdir log observed statuses=(0 0)
  mkdir -p "$PROBE_LOG_ROOT"
  logdir="$(mktemp -d "$PROBE_LOG_ROOT/probe.XXXXXX")"
  log="$logdir/check.log"
  say "probe output ${log#"$ROOT"/}"
  apply_mutation "$file" "$expr"
  "$@" 9>&- 2>&1 | NC_ROOT="$ROOT/" perl -pe 's/\Q$ENV{NC_ROOT}\E//g' >"$log" || statuses=("${PIPESTATUS[@]}")
  restore_mutation "$file"
  [ "${statuses[1]}" -eq 0 ] || die "could not retain probe output"

  local rc="${statuses[0]}"
  observed="$(probe_outcome "$rc" "$log")"
  if probe_matches "$want" "$observed" "$log"; then
    say "PROBE OK: expected $want, observed $observed (check exit $rc)"
    return 0
  fi
  die "PROBE FAILED: expected $want, observed $observed (check exit $rc)" 1
}

# The control on the control. Every case here is mutation-free in the sense that
# matters: the subject files are CONSTRUCTED by this function, so nothing can
# silently fail to match while setting up the test itself.
self_test() {
  local dir status=0 f
  mkdir -p "$ROOT/.cache/scratch"  # a fresh clone has no `.cache/` yet
  dir="$(mktemp -d "$ROOT/.cache/scratch/negative-control-selftest.XXXXXX")"
  trap 'rm -rf "$dir"' RETURN
  local BACKUP_DIR="$dir/backups" PROBE_LOG_ROOT="$dir/probes"
  f="$dir/subject.txt"

  check() { # check <label> <expected-status> <actual-status>
    if [ "$2" = "$3" ]; then printf '  ok   %s (exit %s)\n' "$1" "$3"
    else printf '  FAIL %s: expected exit %s, got %s\n' "$1" "$2" "$3"; status=1; fi
  }

  # A VALUE comparison that prints when it PASSES too. `check` above reports every
  # row it runs; the ad-hoc `|| printf FAIL` assertions beside it are invisible on
  # success, so a reader cannot tell a passing assertion from a deleted one — the
  # shape `DOCTRINE_ENFORCEMENT.md` §6.1 calls a self-tick, in a control's own
  # output. Used by the mode rows (`NEGATIVE-CONTROL-MODE-FIDELITY.1`).
  checkv() { # checkv <label> <expected> <actual>
    if [ "$2" = "$3" ]; then printf '  ok   %s (%s)\n' "$1" "$3"
    else printf '  FAIL %s: expected %s, got %s\n' "$1" "$2" "$3"; status=1; fi
  }

  local rc

  # 1. A matching substitution applies and reports success.
  printf 'alpha\nbeta\n' > "$f"
  rc=0; ( apply_mutation "$f" 's/alpha/ALPHA/g' ) >/dev/null || rc=$?
  check "a matching substitution applies" 0 "$rc"
  grep -q ALPHA "$f" || { printf '  FAIL the file was not actually changed\n'; status=1; }

  # 2. Restore reproduces the original byte-for-byte.
  rc=0; ( restore_mutation "$f" ) >/dev/null || rc=$?
  check "restore succeeds" 0 "$rc"
  [ "$(cat "$f")" = "$(printf 'alpha\nbeta')" ] || { printf '  FAIL restore did not reproduce the original\n'; status=1; }

  # 3. THE SUBJECT: a non-matching substitution must FAIL, not pass quietly.
  rc=0; ( apply_mutation "$f" 's/NOMATCH/x/g' ) >/dev/null 2>&1 || rc=$?
  check "a non-matching substitution is rejected" 9 "$rc"

  # 4. A broken expression is distinguishable from a non-matching one — two
  #    different failures must not share an exit code, which is this tool's own
  #    subject turned on itself.
  rc=0; ( apply_mutation "$f" 's/unterminated' ) >/dev/null 2>&1 || rc=$?
  check "a broken expression is its own status" 2 "$rc"

  # 5. CONTROL ON THE CONTROL: with the count assertion disabled through the
  #    seam, case 3 must SUCCEED. If this passes while case 3 also passes, the
  #    assertion is not what is doing the work.
  rc=0; ( NEGATIVE_CONTROL_SKIP_COUNT_ASSERT=1 apply_mutation "$f" 's/NOMATCH/x/g' ) >/dev/null 2>&1 || rc=$?
  check "without the assertion the same no-op SUCCEEDS (so the assertion is load-bearing)" 0 "$rc"
  rc=0; ( restore_mutation "$f" ) >/dev/null 2>&1 || rc=$?
  check "cleanup restore after the seam case" 0 "$rc"

  # 6. probe honours its declared expectation in both directions, against a
  #    check whose verdict is a real function of the file's content.
  printf 'alpha\n' > "$f"
  rc=0; ( run_probe "$f" 's/alpha/BROKEN/g' fires grep -q '^alpha$' "$f" ) >/dev/null 2>&1 || rc=$?
  check "probe: mutation makes the check fire, as declared" 0 "$rc"
  rc=0; ( run_probe "$f" 's/alpha/ALPHA/g' silent grep -q '.' "$f" ) >/dev/null 2>&1 || rc=$?
  check "probe: mutation leaves the check silent, as declared" 0 "$rc"
  rc=0; ( run_probe "$f" 's/alpha/BROKEN/g' silent grep -q '^alpha$' "$f" ) >/dev/null 2>&1 || rc=$?
  check "probe: a contradicted expectation FAILS" 1 "$rc"

  # 7. A probe whose mutation never lands must NOT be reported as a verdict.
  rc=0; ( run_probe "$f" 's/NOMATCH/x/g' silent true ) >/dev/null 2>&1 || rc=$?
  check "probe: a no-op mutation is rejected before any verdict is read" 9 "$rc"

  # 7a. THE BASELINE (`TRUST-HARDENING.42`). A check that fails with no mutation must be
  #     refused, with the subject untouched, and with its own status. It uses a check
  #     whose verdict is a real function of the subject, and it asks only for what the
  #     subject does not hold, so the mutation is not what makes it fail.
  printf 'alpha\n' > "$f"
  rc=0; ( run_probe "$f" 's/alpha/ALPHA/g' fires grep -q '^absent$' "$f" ) >/dev/null 2>&1 || rc=$?
  check "baseline: a check that already fails is refused" 3 "$rc"
  checkv "baseline: ...with the subject untouched" alpha "$(cat "$f")"
  checkv "baseline: ...and no backup left behind" no "$( [ -e "$(backup_path_for "$f")" ] && echo yes || echo no )"

  # 7b. CONTROL ON THE CONTROL: without the refusal the same probe reads as a control
  #     that fired, which is the defect. If this stopped passing, the row above would
  #     be passing for some other reason.
  rc=0; ( NEGATIVE_CONTROL_SKIP_BASELINE=1 run_probe "$f" 's/alpha/ALPHA/g' fires grep -q '^absent$' "$f" ) >/dev/null 2>&1 || rc=$?
  check "baseline: without the refusal it reads as PROBE OK (so the refusal is load-bearing)" 0 "$rc"

  # 7c. Declared silent, a failing check is a contradicted expectation and not a refusal.
  rc=0; ( run_probe "$f" 's/alpha/ALPHA/g' silent grep -q '^absent$' "$f" ) >/dev/null 2>&1 || rc=$?
  check "baseline: declared silent, a failing check is a contradiction" 1 "$rc"

  # 7d. A stamp saves the run, and only where it should. The check counts its own runs,
  #     so these rows read what happened and not what the tool says happened.
  local counter="$dir/runs" counting="$dir/counting.sh" other="$dir/other.sh"
  printf '#!/usr/bin/env bash\necho x >> "%s"\ngrep -q "^alpha$" "$1"\n' "$counter" > "$counting"
  cp "$counting" "$other"
  chmod 755 "$counting" "$other"
  runs() { [ -f "$counter" ] && wc -l < "$counter" | tr -d ' ' || echo 0; }
  rm -f "$(stamp_path)" "$counter"
  rc=0; ( run_probe "$f" 's/alpha/BROKEN/g' fires "$counting" "$f" ) >/dev/null 2>&1 || rc=$?
  check "stamp: with no stamp the probe passes" 0 "$rc"
  checkv "stamp: ...and ran the check twice, before and under the mutation" 2 "$(runs)"
  rm -f "$counter"
  rc=0; ( run_baseline "$counting" "$f" ) >/dev/null 2>&1 || rc=$?
  check "stamp: a passing baseline succeeds" 0 "$rc"
  checkv "stamp: ...and ran the check once" 1 "$(runs)"
  rm -f "$counter"
  rc=0; ( run_probe "$f" 's/alpha/BROKEN/g' fires "$counting" "$f" ) >/dev/null 2>&1 || rc=$?
  check "stamp: a probe of the stamped check passes" 0 "$rc"
  checkv "stamp: ...running it once, under the mutation" 1 "$(runs)"
  rm -f "$counter"
  rc=0; ( run_probe "$f" 's/alpha/BROKEN/g' fires env "X=1" "$counting" "$f" ) >/dev/null 2>&1 || rc=$?
  check "stamp: a check ending in the stamped command is covered" 0 "$rc"
  checkv "stamp: ...also running once" 1 "$(runs)"
  rm -f "$counter"
  rc=0; ( run_probe "$f" 's/alpha/BROKEN/g' fires "$other" "$f" ) >/dev/null 2>&1 || rc=$?
  check "stamp: a different check gets its own baseline" 0 "$rc"
  checkv "stamp: ...running twice" 2 "$(runs)"

  # A stamp on a command that ends differently must not cover a check that fails.
  rc=0; ( run_probe "$f" 's/alpha/ALPHA/g' fires grep -q '^absent$' "$f" ) >/dev/null 2>&1 || rc=$?
  check "stamp: it does not vouch for a different, failing check" 3 "$rc"

  # 7e. Changing the bytes of a reported untracked file voids the stamp.
  #     Stub the four Git reads and let tree_key hash the actual file.
  local repo="$dir/repo" stamped_subject="$dir/repo/subject.txt"
  local git_fixture="$dir/git-fixture"
  mkdir -p "$repo" "$git_fixture"
  cat > "$git_fixture/git" <<'SH'
#!/bin/sh
[ "$1" = -C ] || exit 1
case "$3" in
  rev-parse) printf '%s\n' fixture-head ;;
  status) printf '?? seen.txt\n' ;;
  diff) : ;;
  ls-files) printf 'seen.txt\0' ;;
  *) exit 1 ;;
esac
SH
  chmod 755 "$git_fixture/git"
  printf 'one\n' > "$repo/seen.txt"
  printf 'alpha\n' > "$stamped_subject"
  rm -f "$counter"
  rc=0; ( ROOT="$repo"; PATH="$git_fixture:$PATH"; run_baseline "$counting" "$stamped_subject" ) >/dev/null 2>&1 || rc=$?
  check "stamp: stamped the fixture's reported tree" 0 "$rc"
  rm -f "$counter"
  rc=0; ( ROOT="$repo"; PATH="$git_fixture:$PATH"; run_probe "$stamped_subject" 's/alpha/BROKEN/g' fires "$counting" "$stamped_subject" ) >/dev/null 2>&1 || rc=$?
  check "stamp: with that tree unchanged the probe passes" 0 "$rc"
  checkv "stamp: ...running once, since the stamp holds" 1 "$(runs)"
  printf 'two\n' > "$repo/seen.txt"
  rm -f "$counter"
  rc=0; ( ROOT="$repo"; PATH="$git_fixture:$PATH"; run_probe "$stamped_subject" 's/alpha/BROKEN/g' fires "$counting" "$stamped_subject" ) >/dev/null 2>&1 || rc=$?
  check "stamp: after an edit to a file git sees the probe still passes" 0 "$rc"
  checkv "stamp: ...running its own baseline, so twice" 2 "$(runs)"

  # 7f. A failing baseline refuses, and leaves no stamp to be trusted.
  rc=0; ( run_baseline grep -q '^absent$' "$f" ) >/dev/null 2>&1 || rc=$?
  check "baseline: a failing check is refused" 3 "$rc"
  checkv "baseline: ...and leaves no stamp" no "$( [ -e "$(stamp_path)" ] && echo yes || echo no )"

  local reason="$dir/reason.sh"
  printf 'alpha\nbeta\n' > "$f"
  cat > "$reason" <<'SH'
#!/bin/sh
case "$(head -n 1 "$1")" in
  alpha) exit 0 ;;
  target) printf 'test expected::value ... FAILED\n' ;;
  other) printf 'test other::value ... FAILED\n' ;;
  compiler) printf 'error: could not compile `sample` due to 1 previous error\n' ;;
  *) exit 124 ;;
esac
exit 101
SH
  chmod 755 "$reason"
  rc=0; ( run_probe "$f" 's/alpha/target/' fires-test:expected::value "$reason" "$f" ) >/dev/null 2>&1 || rc=$?
  check "reason: exact failed test is accepted" 0 "$rc"
  rc=0; ( run_probe "$f" 's/alpha/other/' fires-test:expected::value "$reason" "$f" ) >/dev/null 2>&1 || rc=$?
  check "reason: another failed test is refused" 1 "$rc"
  rc=0; ( run_probe "$f" 's/alpha/compiler/' fires-test:expected::value "$reason" "$f" ) >/dev/null 2>&1 || rc=$?
  check "reason: failed compile cannot stand in for the test" 1 "$rc"
  rc=0; ( run_probe "$f" 's/alpha/compiler/' fires-compile "$reason" "$f" ) >/dev/null 2>&1 || rc=$?
  check "reason: declared compiler error is accepted" 0 "$rc"
  rc=0; ( run_probe "$f" 's/alpha/target/' fires-compile "$reason" "$f" ) >/dev/null 2>&1 || rc=$?
  check "reason: a test failure cannot stand in for a compiler error" 1 "$rc"
  rc=0; ( run_probe "$f" 's/alpha/timeout/' fires-test:expected::value "$reason" "$f" ) >/dev/null 2>&1 || rc=$?
  check "reason: a timeout cannot stand in for the test" 1 "$rc"
  checkv "reason: all probes restored the subject" "$(printf 'alpha\nbeta')" "$(cat "$f")"

  # 8-12. THE MODE (`NEGATIVE-CONTROL-MODE-FIDELITY.1`). The carrier must be
  #       EXECUTABLE: on a 0644 file the bit cannot be lost, so every row below
  #       would pass whatever the tool did — the saturated-instrument trap
  #       TOOLBOX.md §7 records, and the reason `.4b2a`'s hook row is what found
  #       this in the first place.
  local x="$dir/carrier.sh"
  printf '#!/usr/bin/env bash\necho alpha\n' > "$x"; chmod 755 "$x"
  rc=0; ( apply_mutation "$x" 's/alpha/BETA/g' ) >/dev/null 2>&1 || rc=$?
  check "mode: apply on an executable carrier succeeds" 0 "$rc"
  checkv "mode: the executable carrier keeps its bit across apply" 755 "$(mode_of "$x")"
  rc=0; ( restore_mutation "$x" ) >/dev/null 2>&1 || rc=$?
  check "mode: restore on an executable carrier succeeds" 0 "$rc"
  checkv "mode: ...and across restore" 755 "$(mode_of "$x")"

  # THE SEAM: it selects the PRE-REPAIR primitive — `mv`, which replaces the inode —
  # so apply must FAIL on its own assertion rather than report success over a changed
  # tree. If this passes while the rows above also pass, the write path is what is
  # doing the work, and the assertion is proved able to fire on the real defect.
  rc=0; ( NEGATIVE_CONTROL_SKIP_MODE_PRESERVE=1 apply_mutation "$x" 's/alpha/BETA/g' ) >/dev/null 2>&1 || rc=$?
  check "mode: with the OLD mv primitive, apply FAILS on its own assertion (so the write path is load-bearing)" 1 "$rc"
  checkv "mode: the failing apply leaves the subject at its ORIGINAL mode" 755 "$(mode_of "$x")"
  checkv "mode: ...and at its original CONTENT" "$(printf '#!/usr/bin/env bash\necho alpha')" "$(cat "$x")"

  # THE SILENT HALF: the assertion is about IDENTITY, not about executability — a
  # 0644 carrier must round-trip at 0644 and report nothing.
  printf 'alpha\n' > "$f"; chmod 644 "$f"
  ( apply_mutation "$f" 's/alpha/BETA/g' ) >/dev/null 2>&1
  ( restore_mutation "$f" ) >/dev/null 2>&1
  checkv "mode: the SILENT half — a 0644 carrier round-trips at 0644" 644 "$(mode_of "$f")"

  # THE READER ITSELF: `mode_of` validates its OUTPUT, not `stat`'s exit code —
  # GNU `stat -f` SUCCEEDS and prints filesystem status, which a status-trusting
  # draft returned as a mode. A shimmed `stat` that prints exactly that must FLOOR.
  mkdir -p "$dir/shim"
  printf '#!/usr/bin/env bash\nprintf "  File: x\\n Type: apfs\\n"\n' > "$dir/shim/stat"
  chmod 755 "$dir/shim/stat"
  rc=0; ( PATH="$dir/shim:$PATH"; mode_of "$x" ) >/dev/null 2>&1 || rc=$?
  check "mode: a stat that prints non-octal text FLOORS rather than being believed" 1 "$rc"

  local left="$dir/a/b%z" right="$dir/a%b/z" alias="$dir/alias" slot legacy
  mkdir -p "$dir/a" "$dir/a%b"
  printf 'alpha\n' > "$left"; chmod 755 "$left"
  printf 'bravo\n' > "$right"
  ln "$left" "$alias"
  rc=0; with_backup_lock apply_mutation "$left" 's/alpha/mutated/' >/dev/null 2>&1 || rc=$?
  check "backup: apply to the first path succeeds" 0 "$rc"
  rc=0; with_backup_lock restore_mutation "$right" >/dev/null 2>&1 || rc=$?
  check "backup: the other path cannot consume the old flattened name" 1 "$rc"
  checkv "backup: the other file is unchanged" bravo "$(cat "$right")"
  checkv "backup: the original edit is still pending" mutated "$(cat "$left")"
  rc=0; with_backup_lock apply_mutation "$alias" 's/mutated/alias/' >/dev/null 2>&1 || rc=$?
  check "backup: a hard link cannot save a second original for the same file" 1 "$rc"
  rc=0; with_backup_lock apply_mutation "$right" 's/bravo/changed/' >/dev/null 2>&1 || rc=$?
  check "backup: the other path can hold an independent backup" 0 "$rc"
  slot="$(backup_path_for "$left")"
  printf '%s' "${right#"$ROOT"/}" > "$slot/subject.path"
  rc=0; with_backup_lock restore_mutation "$left" >/dev/null 2>&1 || rc=$?
  check "backup: a mismatched subject record is refused" 1 "$rc"
  checkv "backup: refusal preserves the original bytes" alpha "$(cat "$slot/original")"
  checkv "backup: refusal preserves the pending edit" mutated "$(cat "$left")"
  printf '%s' "${left#"$ROOT"/}" > "$slot/subject.path"
  rc=0; with_backup_lock restore_mutation "$left" >/dev/null 2>&1 || rc=$?
  check "backup: the exact subject record permits restoration" 0 "$rc"
  rc=0; with_backup_lock restore_mutation "$right" >/dev/null 2>&1 || rc=$?
  check "backup: the other original can be restored independently" 0 "$rc"
  checkv "backup: both contents are back" 'alpha,bravo' "$(cat "$left"),$(cat "$right")"
  checkv "backup: executable mode is back" 755 "$(mode_of "$left")"

  legacy="$BACKUP_DIR/old%absolute%name.orig"
  printf 'legacy data\n' > "$legacy"
  rc=0; with_backup_lock restore_mutation "$right" >/dev/null 2>&1 || rc=$?
  check "backup: an unlabelled legacy copy requires manual recovery" 1 "$rc"
  rc=0; with_backup_lock apply_mutation "$right" 's/bravo/changed/' >/dev/null 2>&1 || rc=$?
  check "backup: new edits wait for legacy recovery" 1 "$rc"
  checkv "backup: legacy data and the destination are intact" 'legacy data,bravo' "$(cat "$legacy"),$(cat "$right")"
  rm -f "$legacy"

  rc=0; with_backup_lock with_backup_lock apply_mutation "$left" 's/alpha/mutated/' >/dev/null 2>&1 || rc=$?
  check "backup: the lock rejects a second operation" 1 "$rc"
  checkv "backup: the rejected operation leaves the subject intact" alpha "$(cat "$left")"

  local fixture="$dir/before" moved="$dir/after"
  mkdir -p "$fixture/scripts"
  cp "${BASH_SOURCE[0]}" "$fixture/scripts/negative_control.sh"
  printf 'portable\n' > "$fixture/carrier"; chmod 751 "$fixture/carrier"
  rc=0; ( unset NEGATIVE_CONTROL_BACKUP_DIR; cd "$fixture"; bash scripts/negative_control.sh apply carrier 's/portable/edited/' ) >/dev/null 2>&1 || rc=$?
  check "backup: the portable fixture is edited before relocation" 0 "$rc"
  mv "$fixture" "$moved"
  rc=0; ( unset NEGATIVE_CONTROL_BACKUP_DIR; cd "$moved"; bash scripts/negative_control.sh restore ./carrier ) >/dev/null 2>&1 || rc=$?
  check "backup: a moved checkout can restore by relative name" 0 "$rc"
  checkv "backup: the moved fixture has its original content and mode" 'portable,751' "$(cat "$moved/carrier"),$(mode_of "$moved/carrier")"

  if [ "$status" -eq 0 ]; then say "--self-test: all cases pass"; else warn "--self-test: FAILURES above"; fi
  return "$status"
}

case "${1:---help}" in
  apply)      shift; [ "$#" -eq 2 ] || die "usage: apply <file> <perl-substitution>"; with_backup_lock apply_mutation "$1" "$2" ;;
  restore)    shift; [ "$#" -eq 1 ] || die "usage: restore <file>"; with_backup_lock restore_mutation "$1" ;;
  probe)      shift; [ "$#" -ge 4 ] || die "usage: probe <file> <perl-substitution> <expectation> <cmd...>"; with_backup_lock run_probe "$@" ;;
  baseline)   shift; [ "$#" -ge 1 ] || die "usage: baseline <cmd...>"; with_backup_lock run_baseline "$@" ;;
  --self-test) self_test ;;
  --help|-h)  sed -n '/^# USAGE/,/^# 9 /p' "${BASH_SOURCE[0]}" | sed 's/^# \{0,1\}//' ;;
  *)          die "unknown command: $1 (try --help)" ;;
esac
