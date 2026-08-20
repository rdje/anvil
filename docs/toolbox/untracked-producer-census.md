# `scripts/untracked_producer_census.py`

Catalogued under **11. Claim quality** of [`TOOLBOX.md`](../../TOOLBOX.md) Part 1, which
carries this instrument's one-line summary and its invocation.

## What it pinpoints

**an IGNORED file that a published claim cites as its producer** — `CLAIM_VERIFICATION.md`
§7 item 3 made re-runnable. Universe **derived**, never listed (`git ls-files --others
--ignored --exclude-standard`), so a new ignored directory is in scope the day it appears.
Measured `2026-08-15`: **91,939** ignored files, **52** script-shaped, **1** excluded as a
tracked-basename collision — correctness rather than tidiness, since a claim citing `foo.py`
cites the *tracked* `foo.py` — ⇒ **51** candidates, **7** cited, **4** real. **THE
COMPLEMENT OF `claim_leg_census.py`, NOT A SECOND COPY, and `census2.py` is the proof:**
that census walks the *claims* and asks what they cite; this one walks the *scratch* and
asks what cites it. `census2.py` resolves in neither `git ls-files` nor history, so the
first reports it **never-existing**; this one finds it on disk under `target/tmp/`. Neither
alone yields the verdict that matters — *cited · absent from git · still recoverable* —
which is the difference between a claim that must be re-labelled and one that can still be
promoted. **The citation leg is a DECLARED over-count and three of seven hits are false
positives, verified rather than assumed:** the `repro.sh` rows are ANVIL's own **product
output** (`anvil hunt --out` emits one per finding, documented in `USER_GUIDE.md` and
`book/src/agent-mcp.md`), so basename matching read prose about a *feature* as a producer
citation. The bias is deliberate — it over-reports, which argues **against** the comfortable
reading — and every hit prints its citing file and line. **Candidates, not verdicts.** **NOT
a gate**

## Output

universe, candidates by top-level directory, every cited candidate with where it is cited,
and the uncited remainder. **11 rung-R1 `--self-test` rows.** `S3`/`S4` are the pair to
read: the ignored twin of a tracked basename is **excluded**, and sweeping the tracked set
makes the same file a candidate again — so the exclusion is proved live rather than
hardcoded. `S2` is §9's *delete the subject*; five floors at **exit 2**, including *zero
published claims*, because a sweep with nothing to have produced means nothing
