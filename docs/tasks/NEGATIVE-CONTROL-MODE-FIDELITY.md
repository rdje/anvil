# NEGATIVE-CONTROL-MODE-FIDELITY: the instrument that proves a revert landed destroys the executable bit and reports "verified byte-identical"

## Metadata

- Tree ID: `NEGATIVE-CONTROL-MODE-FIDELITY`
- Status: `active`
- Roadmap lane: Workflow / gate quality
- Created: `2026-08-08`
- Last updated: `2026-08-08` (`.0` registered from a `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.4a` finding; frontier `.1`)
- Owner: repo-local workflow — opened on a defect **observed in flight**, not on a review

## Goal

`scripts/negative_control.sh` must leave the tree exactly as it found it, and its restore
verification must be able to see every way it can fail to. Today it silently strips the
executable bit from any file it mutates and then prints *"restored, verified byte-identical
to the backup"* — a claim that is narrowly true and materially incomplete, in the one
instrument this repository built to stop exactly that shape of claim.

## The defect, mechanically

Observed `2026-08-08` while running `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.4a`'s controls
against `scripts/check_readme_growth.sh`, which went `100755` → `100644` across an
apply/restore cycle that reported success. Three individually reasonable steps compose into
it:

| Step | Line | What it does | Why the mode is lost |
| --- | --- | --- | --- |
| apply | `scripts/negative_control.sh:93` | `perl … "$file" > "$tmp"` | `$tmp` is created by shell redirection, so it gets `0666 & ~umask` = `0644` |
| apply | `scripts/negative_control.sh:111` | `mv "$tmp" "$file"` | replaces the original **inode and mode**; `+x` is destroyed here, not at restore |
| restore | `scripts/negative_control.sh:124-125` | `cp "$backup" "$file"` then `cmp -s` | `cp` onto an existing file keeps the **destination's** mode, and `cmp` compares **bytes only**, so nothing can observe the loss |

**Two legs, and the second is the serious one.**

1. **A registered check loses `+x`** — `scripts/check_doctrines.sh`'s meta-check catches this
   loudly (`META-FAIL: README-GROWTH — registered check not executable`), which is how it was
   found. Defense in depth held and nothing landed.
2. **A git hook loses `+x` — and NOTHING catches it.** `.githooks/pre-commit` and
   `.githooks/commit-msg` are executable today and **no check in this repository asserts
   that they are** (verified `2026-08-08`: no `-x`/executable test names `.githooks` in
   `scripts/*.sh`). Git **silently skips** a non-executable hook — no error, no warning — so
   a single control run with this instrument against a hook turns the entire E3 local gate
   off with no signal at all. That is `DOCTRINE_ENFORCEMENT.md` §7's *"expensive and visible
   non-compliance"* becoming free and invisible.

**Why it is worth a tree rather than a one-line patch.** The instrument's whole thesis
(decision [`0047`](../decisions/0047-negative-control-carrier-is-the-mutation.md)) is that a
control has a leg which *fails silently* and must be asserted rather than assumed. It then
asserts the leg it thought of — bytes — and is blind to the one it did not. Fixing the `cp`
without asking what else `cmp` cannot see would repeat the error at the next axis.

## Non-Goals

- **Not a rewrite of the instrument.** `0047`'s design is sound; this is a fidelity gap in
  two lines of it plus a missing assertion.
- **Not a licence to widen the instrument into a general file-attribute manager.** Mode is
  in scope because it is *load-bearing for execution*. Timestamps are not.
- **Not a claim that any control's verdict was wrong.** No recorded control is invalidated:
  the mutations landed and the verdicts were read correctly. What was unreliable is the
  **tree state afterwards**, and in the one observed instance the driver caught it.

## Acceptance Criteria

- An apply/restore cycle is **mode-preserving**, proved on an executable carrier.
- The restore's verification **can see** a mode divergence — `cmp` is bytes; the assertion
  must cover what the instrument can actually break.
- Whether git-hook executability gets a mechanical assertion is **decided on
  `feedback_full_factorization`'s own test** (*does an existing doctrine own the subject?*),
  and the answer is recorded either way — not left pending.
- Negative-controlled, with the mutation proved to have landed, per this repository's own
  standard. The control's carrier must itself be an **executable** file, or it cannot fire.

## Task Tree

- ID: `NEGATIVE-CONTROL-MODE-FIDELITY`
  Status: `active`
  Goal: `The instrument leaves the tree byte- AND mode-identical, and its verification can see both.`
  Children: `.0` (register), `.1` (fix + assert), `.2` (decide the hook-executability question)

- ID: `NEGATIVE-CONTROL-MODE-FIDELITY.0`
  Status: `done`
  Goal: `Register the defect with its mechanism and its blast radius, before anything is edited.`
  Acceptance: `The mechanism is located to specific lines rather than described; both legs are measured (the driver DOES catch a registered check, NOTHING catches a hook); and the finding is recorded while the observing session still has the evidence, per 0041 §(f). Registration classifies and fixes nothing.`
  Verification: `OBSERVED, not reviewed: scripts/check_readme_growth.sh went 100755 -> 100644 across an apply/restore that printed "restored, verified byte-identical to the backup", during .4a's C8/C9 controls. Mechanism located to three lines — negative_control.sh:93 (shell redirection creates $tmp at 0644), :111 (mv replaces the original inode AND mode, so +x dies at APPLY, not at restore), :124-125 (cp onto an existing file keeps the DESTINATION's mode and cmp -s compares bytes only, so the verification structurally cannot see it). Leg 1 measured: scripts/check_doctrines.sh META-FAIL fired — "registered check not executable: scripts/check_readme_growth.sh (chmod +x it)" — exit 1, so nothing could land. Leg 2 measured and it is the serious one: .githooks/pre-commit and .githooks/commit-msg are 0755 today and NO check in this repository asserts it (grep over scripts/*.sh for an executable test naming .githooks returns nothing), while git SILENTLY SKIPS a non-executable hook — so one control run against a hook disables the E3 gate with no signal. Registered rather than patched in flight because the repo was mid-slice on another tree and the pivot rule forbids switching with a dirty tree; the slice that found it committed clean first.`
  Commit: `this commit`

- ID: `NEGATIVE-CONTROL-MODE-FIDELITY.1`
  Status: `done`
  Goal: `Make apply/restore mode-preserving, and make the restore assertion able to see a mode divergence.`
  Acceptance: `The fix belongs at APPLY (line 111) as well as at restore: the bit dies when mv replaces the inode, so a restore-only repair leaves a window in which the tree is wrong while the check under test is being run — which is precisely when a control reads a verdict. Prove it on an EXECUTABLE carrier: a control on a 0644 file cannot fire and would be the saturated-instrument trap TOOLBOX.md §7 records. The restore's success message must not claim more than it verifies; "byte-identical" is what cmp proves, and if mode is also asserted the message says so.`
  Verification: `DONE 2026-08-27 -- REPRODUCED FIRST, THEN THE 2026-08-16 RULING SECTION (a) EXECUTED VERBATIM. Reproduction on an executable carrier before a byte moved: 755 -> 644 at APPLY, and restore then printed "verified byte-identical to the backup" over the wrong mode -- both halves of the defect observed, not inferred. THE FIX IS THE WRITE PATH, exactly as ruled: cat "$tmp" > "$file" truncates the subject's own inode instead of mv replacing it, so the mode survives on BSD and GNU alike with no stat flavour, and hard links and open handles keep pointing at the subject. ADDED BEYOND THE RULING, and strictly more: apply ASSERTS its own mode afterwards and, if it moved, restores the subject and removes the backup before failing -- the ruling asked for a mode assertion at restore, and an assertion at apply catches it one step earlier, where the tree a control reads from is actually made. restore now sets the mode from the backup (cp onto an existing destination keeps the DESTINATION's mode, which is how a lost bit stayed lost), asserts it, and the success line names the mode it checked rather than claiming byte-identity alone. A TRAP FOUND IN FLIGHT AND WORTH CARRYING PAST THIS TOOL: the first mode_of tried BSD stat -f then GNU stat -c and took the first zero exit. GNU stat -f does NOT fail on that flag -- it means filesystem status, succeeds, and prints block counts -- so on this host the helper returned a paragraph about apfs as a permission mode. It now validates its OUTPUT against octal digits and floors otherwise, and a shimmed stat printing exactly that is a control row. THE CARRIER IS THE DESIGN DECISION: on a 0644 file the executable bit cannot be lost, so every mode row would pass whatever the tool did (TOOLBOX section 7's saturated instrument). --self-test is 19 rows, up from 10, and a checkv helper makes the VALUE assertions print on success too, because an assertion that is silent when it passes cannot be distinguished from one that was deleted. THE SEAM SELECTS THE PRE-REPAIR PRIMITIVE rather than a synthetic one, so the row proves the assertion fires on the real defect. CHECKS: bash scripts/negative_control.sh --self-test 19 of 19; the reproduction and the repaired round trip run by hand on an executable carrier; python3 scripts/sweep_controls.py over every registered control, because this is the shared mutation primitive -- AND ITS VERDICT IS 1, NOT 0, WHICH IS RECORDED HERE RATHER THAN SUMMARISED AWAY: 7 controls RED. ATTRIBUTED BY EXPERIMENT, NOT BY ASSERTION: a worktree at the session-start commit 763f77f puts 5 of the 7 already RED there (collection_bound_operation_probe, control_task_index, control_debt_declarations, control_memory_sections, reverify_0105_leg1 -- the last needing an argv the sweep does not pass), and 2 GREEN there and RED now: control_authority_declarations rows G4/G5/G6 and control_operation_declarations rows A/E, every one reporting the mutation never landed. THOSE TWO ARE NOT THIS SLICE'S: a second worktree at HEAD -- all my landed commits, the OLD negative_control.sh -- reproduces both, so the cause is WORK-UNIT-ID-DOMAIN-GAP.1b's re-pin and .1a's multiplicand move changing the literals those rows substitute into, not this repair. 0 of the 7 are caused by this slice, and the sweep left the tree clean (LEFT THE TREE DIRTY == 0). The two stranded controls are a real defect and take their own leaf rather than a note. bash scripts/check_doctrines.sh all 12 PASS. THE STANDING INSTRUCTION IN TOOLBOX section 10 -- a control that mutates an executable repairs the mode itself -- is WITHDRAWN in the same commit, since leaving it would leave a workaround standing over a repaired defect.`
  Commit: `NEGATIVE-CONTROL-MODE-FIDELITY.1 — the mode dies at apply, and cmp cannot see it`

- ID: `NEGATIVE-CONTROL-MODE-FIDELITY.2`
  Status: `pending`
  Goal: `Decide — on feedback_full_factorization's own test — whether git-hook executability gets a mechanical assertion.`
  Acceptance: `DECIDE, do not default. The §10 test is "does an existing doctrine own the subject?": scripts/check_doctrines.sh's meta-check owns REGISTERED CHECK executability, and nothing owns HOOK executability, so the subject is unowned and a first mechanism is admissible rather than a duplicate. Against that: a hook is only load-bearing on a clone that ran git config core.hooksPath .githooks, so a check would assert a property of the developer's machine from inside the tree — and DOCTRINE_ENFORCEMENT.md §9 already states plainly that local hooks are bypassable and CI is the backstop, which is an argument that this is not worth gating. Weigh both, record the reasoning where the next author hits it, and if the answer is NO say so explicitly rather than leaving the question open — an undecided boundary is what .6a of the containment tree had to go back and settle.`
  Verification: `pending`
  Commit: `pending`

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| — | `NEGATIVE-CONTROL-MODE-FIDELITY.1` | `done` | **Done `2026-08-27`.** Reproduced at **755 → 644** on an executable carrier, then the `2026-08-16` ruling §(a) executed verbatim: the result is written **into** the subject. `apply` asserts its own mode too — one step earlier than the ruling asked. **19** self-test rows, and `mode_of` validates its *output* because GNU `stat -f` succeeds on the BSD flag. |
| 1 | `NEGATIVE-CONTROL-MODE-FIDELITY.2` | `pending` | **Next.** The hook question, already decided at `2026-08-16` §(b) — assert every tracked `.githooks/*` is executable, as a leg of `check_doctrines.sh`'s own meta-check. Implement rather than re-argue. |
| — | `NEGATIVE-CONTROL-MODE-FIDELITY.0` | `done` | Registered `2026-08-08` from a defect observed in flight at `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.4a`. |

## Decisions

- `2026-08-16`: **OWNER-DELEGATED RULING — both `.1` and `.2` are accepted for execution, and
  `.2`'s question is decided in advance so whoever picks it implements rather than re-argues.**
  Surfaced at `CLAIM-VERIFICATION-ADOPTION.1f` after this defect took **three** executable bits
  in flight and **landed them in a commit** — its second occurrence and the first to reach
  history (see this file's `2026-08-15` Changelog entry). The owner's response was *"these
  decisions are yours to make"*, so they are taken here rather than deferred again.
  **(a) `.1`: the repair belongs at APPLY, not at restore.** `apply_mutation` writes its result
  through `mv "$tmp" "$file"`, and `$tmp` is created by shell redirection at `0644`, so the mode
  is destroyed there; `restore_mutation`'s `cp` onto an existing file then faithfully preserves
  the wrong mode and `cmp` — a byte comparison — cannot see it. The portable fix is to write
  **into** the existing file (`cat "$tmp" > "$file"`) rather than replacing its inode, which
  preserves mode on BSD and GNU alike with no `stat` dependency, and to add a mode assertion to
  the restore verification so the leg is checked rather than merely fixed. **(b) `.2`: YES —
  assert that every tracked `.githooks/*` is executable.** The class is not hypothetical and its
  cost is asymmetric: git **silently skips** a non-executable hook, so one control run against a
  hook turns the entire E3 gate off with no signal, while the check costs one `test -x` per file.
  Place it as a leg of an existing doctrine rather than as a twelfth — `feedback_full_factorization`
  — and `MEMORY-ARCH` is the wrong host (it owns memory layers): the natural owner is
  `check_doctrines.sh`'s own **meta-check**, which already asserts every *registered check* exists
  and is executable and is exactly one file-set short of this. **(c) The honest limit to state when
  it lands:** this closes the *hook* half of the blast radius, not the general one — any executable
  the instrument is pointed at still loses its bit until `.1` lands, and `.1` is therefore the
  ordering constraint, not `.2`.

- `2026-08-08` (`.0`): **Registered rather than patched in flight.** The finding arrived
  mid-slice on another tree, and the pivot rule forbids switching trees with a dirty
  worktree. The observing slice committed clean first, then registered this. A one-line
  `chmod` inside `.4a` would have been a code change no leaf owned, and would have buried a
  latent E3 hazard under a tidy-up.
- `2026-08-08` (`.0`): **The blast radius was measured, not assumed**, and the two legs
  differ sharply. A registered check losing `+x` is caught loudly by the driver's
  meta-check. A **git hook** losing `+x` is caught by nothing, and git skips it in silence —
  so the severity lives in the leg nobody would have looked at from the observed symptom.

## Open Questions

- Does `perl -i` (rather than the explicit `> $tmp` + `mv`) preserve mode? Irrelevant to the
  fix, since `.1` will set the mode explicitly, but worth knowing before anyone "simplifies"
  the apply path back to `perl -i`.
- Is there any *other* attribute `cmp` cannot see that this instrument can break? `.1`
  should ask the question once rather than fix one axis at a time — that is the error being
  repaired.

## Blockers

- None.

## Verification Log

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |
| `2026-08-27` | `NEGATIVE-CONTROL-MODE-FIDELITY.1` | **Reproduce on an executable carrier, then execute the ruling and control the repair against the pre-repair primitive.** A by-hand reproduction and repaired round trip on a 755 carrier; `bash scripts/negative_control.sh --self-test`; `python3 scripts/sweep_controls.py` over every registered control, because this is the shared mutation primitive; `bash scripts/check_doctrines.sh`. | **`755 → 644` at APPLY, reproduced before a byte moved — and `restore` printed *"verified byte-identical"* over it.** The repair is the write path (`cat "$tmp" > "$file"`), which is §(a)'s own prescription; `apply` now also asserts its mode and repairs+fails if it moved, which is one step earlier than the ruling asked. **19** self-test rows (was 10), the carrier executable because a 0644 file cannot lose the bit and every row would pass regardless. **A trap found in flight:** the first `mode_of` trusted `stat`'s exit code, and GNU `stat -f` *succeeds* on the BSD flag — it means filesystem status — so it returned a paragraph about apfs as a mode. It now validates its output and floors otherwise, with a shimmed `stat` as a row. All 12 doctrines PASS. |
| `2026-08-08` | `.0` | `Defect OBSERVED in flight during LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.4a's controls: scripts/check_readme_growth.sh 100755 -> 100644 across an apply/restore that reported "restored, verified byte-identical to the backup". Mechanism located to negative_control.sh:93 / :111 / :124-125 — the bit dies at APPLY (mv replaces the inode and mode), and the restore's cmp -s is byte-only so it structurally cannot see it. Leg 1: scripts/check_doctrines.sh META-FAIL fired, exit 1, nothing landed. Leg 2: .githooks/pre-commit and commit-msg are 0755 and NOTHING asserts it (grep over scripts/*.sh finds no executable test naming .githooks); git silently skips a non-executable hook, so one control run against a hook disables E3 with no signal. Registration only — nothing edited, nothing fixed.` | `.0 registered` (docs-only; no `src/`, DUT byte-identical) |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| `NEGATIVE-CONTROL-MODE-FIDELITY.1` | `NEGATIVE-CONTROL-MODE-FIDELITY.1 — the mode dies at apply, and cmp cannot see it` | Executes the `2026-08-16` ruling §(a); `.2` is the hook question, already decided at §(b). |
| `.0` | `this commit` — `NEGATIVE-CONTROL-MODE-FIDELITY.0 — register the mode-fidelity defect` | Docs-only. `.0` is this repo's registration-commit convention, required because `.githooks/commit-msg` rejects a subject naming no leaf. |

## Changelog

- `2026-08-15`: **SECOND OCCURRENCE, in flight again, and this one landed in a commit.**
  `CLAIM-VERIFICATION-ADOPTION.1c` ran four apply/restore cycles to prove its control repairs
  load-bearing, and took **three** files `100755` → `100644`:
  `scripts/control_pointer_staleness.sh`, `scripts/control_task_collection_seal_probe.py`,
  `scripts/control_task_part_pressure_probe.py`. Every `restore` printed *"verified
  byte-identical to the backup"* and every gate stayed green — `check_doctrines.sh`'s
  meta-check covers **registered checks**, and none of these is one, so leg 1's defense did
  **not** apply. Nothing observed it; it was read off `git commit`'s own
  `mode change 100755 => 100644` lines *after* the commit landed, which is a report from
  outside the enforcement architecture. **Two facts this adds to `.0`'s statement.** The
  blast radius is not *"a registered check or a hook"* — it is **any executable the
  instrument is pointed at**, and the observed population is three controls, i.e. exactly
  the artifacts `0072` has just recorded as the class with **no watcher**. And the leg-1
  defense is narrower than `.0` reads: it is not *"the driver catches it"* but *"the driver
  catches it **for the 11 registered checks**"*. Restored by `chmod 755` in the commit that
  records this; the tree's own `.1` and `.2` are untouched and stay `pending`.
- `2026-08-08`: Created from a defect **observed in flight**, not from a review. The
  instrument built to prove that a control's silent leg was asserted
  ([`0047`](../decisions/0047-negative-control-carrier-is-the-mutation.md)) asserts the leg
  it thought of — bytes — and is blind to one it can itself break. The symptom was a
  registered check going non-executable, which the driver caught; the **hazard** is a git
  hook going non-executable, which nothing catches and git skips in silence.
