# `scripts/sweep_controls.py`

Catalogued under **6. Gate quality** of [`TOOLBOX.md`](../../TOOLBOX.md) Part 1, which
carries this instrument's one-line summary and its invocation.

## What it pinpoints

**a control that is RED on the unmutated tree and that nothing re-runs** —
`CLAIM_VERIFICATION.md` §7 item 4 (*fire every control and confirm it goes RED*) made
re-runnable. **The universe is DERIVED, never listed** (`0033`): three disjoint,
precedence-ordered classes from `git ls-files` — `control_*.{sh,py}`,
`probe_*`/`reverify_*`, and any tracked `*.py`/`*.sh` whose text declares `--self-test` — so
a control added tomorrow is swept the day it lands. Exit `0` is GREEN, `1` is
RED, `2` is BROKEN and `9` means the experiment did not run.
An exit `1` from a Python script with a standard traceback marker on stderr
is BROKEN. A timeout uses exit `124` (UNKNOWN) and keeps partial output from
both streams. These outcomes are independent of the reported row count.
Row counts are parsed and published as **lexical and
supplementary**; their one load-bearing use is the **DISAGREEMENT** leg, an executable that
prints a failing row and exits `0`. **`git status --porcelain` is taken either side of every
member**, so a control that mutates a real file and fails to restore it is caught — the one
property no control can assert about itself. **Measured `2026-08-15` at
`CLAIM-VERIFICATION-ADOPTION.1c`: 31 executables, 474 rows, 258 s — 4 RED, and all four for
the SAME reason, which was not the reason any of them was written to fail**
([`0072`](../decisions/0072-a-constructed-fixture-protects-the-input-not-the-premise.md)): a
fixture can be rung-R1 **constructed** and its **premise** still pinned to a live fact about
the repository — a registry literal, a leaf's status, an OWNER cost of `0`, a `+1/−1` delta
meaning *exactly one part is sealed*. **A premise is hardest to see when it currently reads
`0`.** **NOT A GATE** and absent from the driver: the wall-clock column is nondeterministic
(`DOCTRINE_ENFORCEMENT.md` §4(3)) and one member costs 162 s (§4(7)) — so **nothing re-runs
this sweep either**, which is the class it exists to find, one level up. **Honest limit:**
it proves each control **runs and reports**, never that its rows still exercise their
subject; that is §9's *delete the subject*, per control

Run the complete sweep from a clean checkout at a control-surface milestone.
During ordinary changes, use `--only` for the affected controls. The 2026-12-06
milestone ran 115 commands in 1,066.2 seconds. Two probes intentionally required
a subject, and the remaining 113 passed.

## Output

per-executable exit code, verdict, wall-clock and rows, then five finding classes (RED ·
BROKEN · NO-RUN · DISAGREEING · LEFT THE TREE DIRTY). Run `--self-test` to
exercise discovery, a deliberate exit `1`, an uncaught Python exception,
and a child that produces output before its deadline.
For `10 row(s) PASS, 0 FAIL`, the sweep reports ten rows, zero failed rows,
and no disagreement. For `8 row(s) PASS, 2 FAIL` at exit `0`, it reports ten
rows, two failed rows, and a disagreement.
`S0` asserts the live derivation clears every floor first, `S2` is *delete the subject*,
`S3` holds class precedence so the three counts still sum, and **`F6` is the recursion guard
the instrument earned by finding itself in its own universe** — named `control_sweep.py`, it
classified into the `control` class and would have swept itself forever
