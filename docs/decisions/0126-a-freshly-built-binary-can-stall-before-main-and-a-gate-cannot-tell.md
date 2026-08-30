---
id: a-freshly-built-binary-can-stall-before-main-and-a-gate-cannot-tell
title: A freshly built binary can stall **before `main`**, and a gate reads that as a slow run — the workstation quirk, and what the repository does about it
answers:
  - "why does a freshly built anvil binary sometimes hang at zero cpu before printing anything"
  - "why did a 200 seed census sweep stop after one seed with no error"
  - "what does a process stuck in _dyld_start mean on this workstation"
  - "why do anvil harnesses put a deadline on every binary invocation"
  - "is a slow cargo test on this machine a project defect"
date: 2026-08-30
status: accepted
tags: [decision, environment, workstation, measurement, instrument-health, honest-limits, macos]
evidence: scripts/constant_output_root_census.py `BINARY_TIMEOUT_S` + `_run_binary` (the treatment this record justifies); docs/toolbox/constant-output-root-census.md (its floors section, which names the stall); DEVELOPMENT_NOTES.md "A stalled run and a clean sweep publish the same number" (the general rule); docs/tasks/POOL-INDEX-STALENESS.md (`.2`, the leaf whose sweep it truncated); docs/decisions/0031-ssd-volume-exclusivity.md (the volume the binaries live on, ruled out here by measurement rather than assumed innocent)
reverify: "grep -qF 'BINARY_TIMEOUT_S' scripts/constant_output_root_census.py && grep -qF 'did not finish within' scripts/constant_output_root_census.py   # TWO STRUCTURAL LEGS, and they are the only part of this record a clone can check. The subject is a MACHINE, not the repository, so nothing here re-derives the diagnosis -- see the ## Honest limits section, which says so in terms. Leg 1 is the deadline constant and leg 2 is the message that names a stalled run as a floor rather than reporting a smaller count; if either disappears, the treatment this record justifies is gone and the record is describing something the tree no longer does. DATED OBSERVATION per 0114, 2026-08-30: `anvil --seed 1 --count 1` sat 4 min at 0:00.00 CPU; `sample` put its only thread in `_dyld_start` with a 96K physical footprint; `syspolicyd` was in state Rs at 56-67 % CPU with 3155 min of accumulated CPU over 8 days; the repository volume measured 2.4 GB/s write and 19.3 GB/s read at the same moment."
---

# 0126 — A freshly built binary can stall before `main`, and a gate cannot tell

- Date: `2026-08-30`
- Status: accepted
- Owning tree: `POOL-INDEX-STALENESS.2a` (found while `.2` measured; the subject is not this tree's)

## Context

While `POOL-INDEX-STALENESS.2` was measuring, a 200-seed census sweep stopped dead. The
child process — `anvil --seed 1 --count 1`, a binary `cargo build --release` had written
seconds earlier — sat for **four minutes at 0:00.00 CPU**, produced no stdout and no
stderr, and the parent blocked on it. Nothing was wrong with the sweep, the mutation, or
the corpus.

## The diagnosis

Taken with tools rather than inferred, in this order:

1. **It is not the instrument.** The same stall reproduced with the mutations reverted and
   the tree byte-identical to `HEAD`, so it is not the probe.
2. **It is not `main`.** `sample <pid>` put the process's only thread in **`_dyld_start`**
   with a **96 K** physical footprint — it had not finished dynamic linking, let alone
   reached the program.
3. **It is not the volume.** [`0031`](0031-ssd-volume-exclusivity.md) puts every build
   artifact on the repository volume, which makes it the obvious suspect and therefore the
   one to measure: at the same moment it wrote at **2.4 GB/s** and read at **19.3 GB/s**.
4. **It is the code-signing policy daemon.** `syspolicyd` was in state `Rs` at **56–67 %
   CPU**, with **3,155 minutes** — 52 hours — of accumulated CPU time over an 8-day uptime.
   Every `exec` of a freshly written, unsigned binary consults it, and a backlogged
   `syspolicyd` is exactly a stall in `_dyld_start` at zero CPU.

The stalls were intermittent and cleared on their own, which fits a queue draining rather
than anything deterministic.

## The decision

**This is a workstation condition, not an ANVIL defect, and the repository's response is
confined to making it visible.** Two things follow, and only two:

- **Every harness that shells out in a loop puts a deadline on the child, and a timeout is
  a FLOOR rather than a smaller number.** `scripts/constant_output_root_census.py` does this
  at `BINARY_TIMEOUT_S`; exceeding it raises the instrument's `ProbeError`, the same class
  as a mutation that matched nothing. Without it, a truncated sweep publishes a low count
  that looks exactly like a clean result — the failure this record exists to prevent, and
  the one it nearly caused.
- **A slow `cargo test` or a slow doctrine run on this machine is not, by itself, evidence
  of a project defect.** Check `syspolicyd`'s CPU time before diagnosing the tree.

**No repair is attempted from inside the repository, deliberately.** The mitigations are
system-level and outside a clone's authority — restarting the daemon, or excluding the
build tree from Spotlight indexing, both of which need `sudo` and are the owner's call, not
an agent's. Recording the diagnosis is what makes the next session not re-derive it from a
four-minute hang.

## Honest limits

- **The attribution is strong but not proved by a controlled experiment.** A pegged
  `syspolicyd` and a thread parked in `_dyld_start` are consistent, and steps 1–3 rule out
  the instrument, the program and the volume; no arm was run with the daemon healthy,
  because that state is not one a clone can produce on demand.
- **Nothing here re-derives.** The subject is a machine, so this record's `reverify` asserts
  only that the *treatment* is still in the tree. The numbers are a dated observation under
  [`0114`](0114-an-expectation-annotation-states-a-dated-observation-not-a-prediction.md).
- **One instrument is fixed, not the class.** Other harnesses in `scripts/` shell out in
  loops without a deadline. They are not enumerated here, and doing so is cheaper than
  guessing — but it belongs to whichever leaf next has a reason to care.
