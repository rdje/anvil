# YOSYS-ABC-COMPAT: every `with-abc` Yosys run fails on Yosys 0.68, because `abc -fast` no longer exists

## Metadata

- Tree ID: `YOSYS-ABC-COMPAT`
- Status: `active`
- Roadmap lane: `Quality / downstream tool compatibility`
- Created: `2026-11-06`
- Last updated: `2026-11-06`
- Owner: repo-local workflow (found by the first real run of the decision-operand gate)

## Goal

ANVIL's downstream Yosys plan works on the Yosys the host now runs.

`src/downstream/mod.rs` builds its `with-abc` script as `synth -noabc; abc -fast; opt -fast; stat;
check`. The host's Yosys is now 0.68, the `abc` pass has no `-fast` option there, and the run stops
with *"Command syntax error: Unknown option or option in arguments"*.

**The impact is wide.** Every `--yosys-mode both` or `with-abc` run reports all its modules as failing:
36 of 36 on the run that found this. That covers every `tool_matrix` gate run in that mode, `anvil
hunt --yosys-mode both`, and anything that asks `downstream` for the same plan. It says nothing about
the generated RTL, because the failure is a command-line syntax error before synthesis of any design.

**Why no check caught it:** the failure needs a host upgrade rather than a repository change, and the
last banked `with-abc` run predates the upgrade.

## Non-Goals

- **Not a compatibility shim.** Plain `abc` is accepted by Yosys old and new, so there is nothing to
  detect.
- **Not re-banking every gate.** Banked digests record what was true when they ran. A fresh sweep of the
  gates belongs to the deferred verification at the end of the feature set.

## Acceptance Criteria

- The `with-abc` plan runs to a real verdict on the host's Yosys.
- The measured cost of the change is stated, since the default script can be slower.
- Live documents describing the plan say what it now does.

## Task Tree

- ID: `YOSYS-ABC-COMPAT`
  Status: `active`
  Goal: `The downstream with-abc plan works on current Yosys.`
  Children: `YOSYS-ABC-COMPAT.0`, `YOSYS-ABC-COMPAT.1`

- ID: `YOSYS-ABC-COMPAT.0`
  Status: `done`
  Goal: `Register the defect with how to reproduce it.`
  Acceptance: `The tree exists and the reproduction is stated.`
  Verification: `DONE 2026-11-06. Reproduce: yosys -p 'read_verilog -sv F; synth -noabc; abc -fast' exits 1 on Yosys 0.68 with the syntax error above, and yosys -h abc lists no -fast. The same script with plain abc exits 0 on the same module.`
  Commit: `this YOSYS-ABC-COMPAT.0 commit`

- ID: `YOSYS-ABC-COMPAT.1`
  Status: `pending`
  Goal: `Drop the removed flag from the with-abc plan.`
  Acceptance: `src/downstream/mod.rs's four script sites and its tests use plain abc. A real with-abc run passes where it failed. The full cargo test suite is run on this tree, since the host's tools moved and no run has read them since. The cost of the default script against the previous one is measured or stated as unmeasurable.`
  Verification: `pending`
  Commit: `pending`

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1 | `YOSYS-ABC-COMPAT.1` | `pending` | Every `with-abc` verdict is unusable until it lands. |

## Decisions

- `2026-11-06` (`.0`): **Register before fixing.** The defect turned up mid-way through another tree's
  leaf, whose work is set aside so that this fix lands on a clean tree of its own.

## Open Questions

- None.

## Blockers

- None.

## Verification Log

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |
| `2026-11-06` | `YOSYS-ABC-COMPAT.0` | The failing script and plain `abc` on one module; `yosys -h abc`. | `abc -fast` exits 1 with a syntax error; plain `abc` exits 0. |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| `YOSYS-ABC-COMPAT.0` | `YOSYS-ABC-COMPAT.0 — every with-abc Yosys run fails, because abc -fast no longer exists` | Registration only. |

## Changelog

- `2026-11-06`: Created.
