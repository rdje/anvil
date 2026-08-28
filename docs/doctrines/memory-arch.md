# `MEMORY-ARCH`

Registered in **§10, The live ANVIL instance** of
[`DOCTRINE_ENFORCEMENT.md`](../../DOCTRINE_ENFORCEMENT.md), which carries this doctrine's
archetype, its check and a one-line summary. The check is
`scripts/check_memory_architecture.sh`.

## What it proves

the durable 4-layer memory-architecture invariants (`MEMORY_ARCHITECTURE.md` §9):
`MEMORY.md` line **and byte** caps + required fields, bootstrap pointers route correctly,
`docs/decisions/` index in sync. **Why two axes:** a line cap bounds a *projection* of a
file, and content flows into the axis nobody measures. Measured at
`OVERFLOW-DESTINATION-INSTRUMENTATION.2` (decision `0040`): after the 50-line cap landed
(`2d01e8e`, `2026-06-05`, truncating 2,399 lines / 306,099 B to 19 / 1,227 / **64
B-per-line**), the line count went 19 → 50 and **stopped** while bytes went **×16.6** and
density **64 → 406 B/line** against `README.md`'s 65 — the cap binding perfectly on the axis
it measured for two months while the file reached **1.65×** the byte cap its sibling landing
page is held to, with **65 %** of it layer-C content the standard assigns elsewhere. The
byte cap (**6,144**) is a **second assertion inside this check, not a ninth doctrine** —
`MEMORY-ARCH` already owns this file's size, and a second mechanism for one job is what
`feedback_full_factorization` forbids. It is **derived, not fitted** (decision `0040` §(c)):
the contract's *one screen* at ≤ 50 lines × the demonstrated-achievable 64 B/line, budgeted
to ~120, i.e. deliberately **half** `README.md`'s 12,288, a resume pointer being a strictly
smaller contract than a landing page. Fails with a **routing hint whose destinations are
themselves classified** — layer B and layer C are append-only records that are *supposed* to
grow — so the hint does not reproduce the hole it exists to close. **Raising the cap is not
a fix**: it requires a new decision record stating the resume-pointer contract expanded,
never an edit to the constant. **A THIRD ASSERTION was added at
`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.26`: every task tree's `## Current Frontier` is
single-valued and agrees with its own node records** (`scripts/frontier_integrity.py`,
invoked as one leg). §5's read path makes a tree's frontier row *the* next step and
`docs/TASK_TREE.md`'s PNT rule says to pick the **first eligible leaf**, so a table offering
**two rows numbered `1`** — which this repository's own adoption tree did — leaves that
instruction ambiguous, and a cold session can resolve it onto work that closed two commits
earlier. Measured before it was gated: **17** violations across **6** trees, including two
leaves that were **complete and committed while their node still read `pending`**. **Inside
this doctrine rather than a twelfth**, and the placement was measured, not assumed:
`check_task_tree_ownership.sh` exits `0` early on a no-code commit — exactly the commit
class that edits these tables — so a leg there is dead on arrival, and no existing *reader*
of them (`task_tree_digest.py`, `task_part_pressure_probe.py`, `gen_task_index.py`) is in
the driver at all, which is the cost `.10d` already paid. **A FIFTH ASSERTION LANDED INSIDE
THIS LEG AT `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.52` (decision
[`0096`](../decisions/0096-until-unblocked-names-an-actor.md)): a `blocked` node declares
`Unblocked-by:` and at least one id it names is still unsatisfied.** *"A blocked node stays
out of the frontier until unblocked"* named an event with **no actor**, and PNT picks from
that frontier — so a leaf whose blocker had gone was unreachable by every pass. Measured
live: `-4.40`'s two rulings had existed for days at order `—`. **It is the FIRST NODE-DRIVEN
assertion here, and that is the deeper finding:** the four above walk `rows` and reach a
node only through the row naming it, while **472 of 970 node records (48.7 %) are named by
no row** — so this check's own `status-vocabulary` assertion reaches **0 of the 10** live
nodes that breach it (`-4.53`). Three verdicts, not two: an id resolving to neither a record
nor a declared node is **exit 2**, because an unevaluable blocker defaulting to *still
blocked* is the comfortable reading that let the class survive. A **sealed** tree is exempt
by contract — `0062` §(c) forbids promoting its nodes. **Shown red on the live tree and
green after**, `-4.40` promoted in the same commit; **13 new `--self-test` rows, 16 → 29**.
**Convention-independent by construction:** two frontier conventions are in live use (**18**
trees drop a closed leaf's order to `—`, **32** keep it and update the Status), so the check
asserts only what holds under both — no leaf twice, no order twice, row Status ≡ node
Status, no container in an ordered slot. A first cut also asserted `1..N` contiguity and
would have "repaired" 32 trees into a convention they never adopted; that assertion was
**dropped on the measurement**, and `--self-test` rows `F7`/`F8`/`F9` hold it dropped.
**THIS LEG WAS ITSELF PARSING ITS TWO SIDES AT DIFFERENT DEPTHS, and the case is worth
carrying because the failure is invisible by construction**
(`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.28`): the frontier-row filter admitted exactly
**one** dot while `NODE_ID` admits any and `docs/TASK_TREE.md` *ID Rules* define
`<TREE>.1.1.1` unbounded, so a deeper row was dropped by a bare `continue` and all four
assertions said **nothing** about it — **47 of 317 rows, 14.8 %, across 8 trees**. §9's
*delete the subject* test cannot find this, because the subject was never deleted: it was
never **read**, and the check's own `270 row(s); 0 violation(s)` printed the *accepted*
count, so a missing seventh of the subject is indistinguishable from a clean tree. Widening
found **0** new violations — nothing was masked; what was wrong is that nothing could have
been. **The reason eleven green control rows never saw it generalizes past this check:**
`F1`–`F11` construct `rows` dicts and hand them to the predicate, so they **never execute
the extractor** — a control that builds its own input is blind to a defect in the code that
would have produced it, which is the exact complement of the vacuity §9 already names. The
repair splits `parse()` into `parse_text()` + a file wrapper so the extractor is reachable
and adds **`P1`–`P5`, which parse TEXT**, proved load-bearing by rebinding the pattern to
its pre-fix value in-process. **A fifth assertion was designed, measured and dropped**:
*every backticked leaf cell must match the id grammar* flags **56 of 373** live cells
because frontier table shape is heterogeneous, and a gate that cries wolf gets deleted
taking its real coverage with it. **A FOURTH ASSERTION was added at
`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.3`: a task file's `- Last updated:` field may not
GROW** (`scripts/part_change_gate.py`, invoked as one leg). `docs/TASK_TREE.md` asks
Metadata for a *date, overwritten in place and never grown*; decision `0063` could only
write that as prose and named its own gap in §(f) — *"the next author who appends a
`Previously` link gets a green commit."* Replayed through the predicate, **as a rate rather
than a count** (`-2.24`): **248 of 314 at-risk rewrites grew the field — 79.0 %**, +72,360 B
across 44 parts, the widest reaching **33,890 B** inside a one-value cell. The denominator
is load-bearing and was added after its absence let `0067` read a **zero-exposure** window
as a clean one — the vacuous pass §9 names, so an all-neutral window now reports itself as
vacuous instead of green. **Inside this doctrine and not a twelfth**, bound in advance by
decision [`0065`](../decisions/0065-a-shared-host-is-not-a-shared-leaf.md) §(b) on the `.26`
precedent above and for the same measured reasons — a twelfth carrying this subject
**falsifies** `0065` rather than implementing it. **This is the registry's first assertion
about a CHANGE rather than about the tree, and that difference carries a failure mode none
of the others can have**
([`0067`](../decisions/0067-a-change-scoped-gate-must-name-its-comparison-basis.md)): a
change-scoped check has **three** candidate bases — worktree, index, `HEAD` — and *they
coincide the moment the commit lands*. So the obvious *worktree vs `HEAD`* is identically
empty for every part at every CI checkout, and the check would read green forever at the one
layer that cannot be bypassed, with `0057` guaranteeing nobody finds out. The basis is
therefore **the INDEX against `HEAD` when something is staged** (the index is what lands —
an unstaged growth is silent, proved live in both directions) **falling back to `HEAD`
against `HEAD~1` on a clean tree**. **Grandfathered by construction, so no pinned set is
needed** unlike `EVIDENCE-CITATIONS` §1: the baseline is read from git per part, so whatever
landed is legal and the two frozen chains can never be a breach. **Three premise corrections
were measured before the predicate was written**, the adopted acceptance requiring it: one
part carries **two** field lines, so the specified *"its `- Last updated:` line"* is
undefined there and escapable by appending a **new** line — a third syntax, and `0063`
§(a)'s *write against the contract, not the syntax* arriving one turn later, so the subject
is the field **region**; the assertion is **one-sided** because history's **66** shrink
events are the contract's own overwrite-in-place and a two-sided predicate would fire on
compliance; and the census is **92 field lines over 91 parts**, not the 90 quoted. A **new**
part is exempt (no `before` blob — registering a tree may not fail the gate that registers
it) while a part carrying **no** field deliberately is not, that class being measured empty
and reachable only through the retro-edit `0038`/`0031` forbid. **18 rung-R1 `--self-test`
rows**, exit-code discriminated (`1` fired · `0` silent · `2` instrument): `S4` fires on
`+`/`;` accretion containing no `Previously` at all — the syntax the widest field actually
uses — `S5` on a second field line, `S6` and `S8` stay silent on a shrink and on 4 KB of
growth elsewhere in the same part, and `F2`/`F3` are §9's *delete the subject* at exit 2,
refusing by name the vacuity path a worktree comparison would take. **A FIFTH AND SIXTH
ASSERTION were added at `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.12` (decision
[`0070`](../decisions/0070-a-pointer-file-is-bounded-by-its-section-set.md)): `MEMORY.md`'s
SECTION SET is closed, and each of its four fields is budgeted at 384 B.** The byte cap
above had been read for months as *the* bound, and it was bounding the wrong thing:
measured, **33.5 %** of the 6,135 B file was the four overwrite-only fields and **54 %** was
four sections that each *opened by declaring themselves not the record*. **An overwrite-only
file has no growth law**, so a recurring size problem in one is proof that most of it is not
overwrite-only — an append-only region wearing the wrong lifecycle, which no cap can contain
(**609 of 896** commits grew it; its largest update, 6,770 B, exceeded the whole cap). A
whitelist beats a smaller cap because a cap can only say *trim something*, which pressures
deleting recorded facts, while a closed set can **only** be satisfied by routing to the
owning layer. The per-field budget is **reused** from `docs/TASK_TREE.md`'s row contract,
not minted, and it **fired on the author's own `blockers` field** on the day it landed. The
file cap was then **raised 6,144 → 32,768 B**, derived from **one-call readability** (the
token read ceiling ≈ 60,609 B, safety factor 2) rather than *one screen* — not the fitting
`0036`/`0040` forbid, and safe **only because** the section set closed first: **raise a cap
only after removing what could grow into it**. Negative-controlled by
`scripts/control_memory_sections.sh`, **20 rung-R1 rows** (10 when this sentence landed;
`S10`–`S13` arrived with the eighth assertion below, `F1`–`F3` and `H1`–`H3` with the ninth
and tenth), exit-code discriminated. **A SEVENTH ASSERTION was added at
`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.29`: every `docs/TASK_TREE.md` index row agrees
with the tree it advertises** (`scripts/index_frontier_agreement.py`, invoked as one leg).
It is the **sibling** of the third assertion above, and the gap between them is the whole
reason this class had no owner: `frontier_integrity.py` holds a tree against **its own**
nodes and never against the row that advertises it — correct scoping for that check.
Measured **3 of 20 rows adrift, in BOTH directions**, and by the time the leaf ran, **2**,
because `-2.28` had repaired this tree's own row in the commit that registered it. Two
advertised leaves that had **closed**; one read *"None active"* over an ordered
**`pending`** leaf, **and that direction is the one that costs work** — `docs/TASK_TREE.md`
*PNT Selection Rules* send a session to the index **first**, so the row makes it skip the
tree entirely and that leaf is never picked, which is §5's resume path failing rather than
untidiness. **ONLY THE HEAD OF THE CELL IS READ, and that is the entire cry-wolf defence,
measured before it shipped:** the row contract is *"the leaf that is NEXT, plus at most one
clause saying why"*, and **6 of 20** live rows name **closed** leaves inside that clause —
this tree's own names three — so *"every leaf named in the cell must be open"* would fire on
6 rows for being correct, which is `-2.28`'s dropped fifth assertion arriving on a different
axis. **Generating the cell was the obvious repair and was rejected on the contract, not on
taste:** `-2.27` measured the cells at **0.0 % residue**, every word recoverable from
`docs/tasks/`, which reads as a licence to derive them until you notice the clause is
authored prose no generator can produce — `CI-GATE-HEALTH`'s *"and it cannot be executed"*
is a fact about a push cadence, not about a node. So the **claim** is gated and the
**clause** is left alone: assert the property, never copy the data (`0033`). **The tree-side
answer is the first open ORDERED leaf, never order-1**, and that is measured rather than
stylistic — **32** trees keep a closed leaf's order number under convention B, so
`OVERFLOW-DESTINATION-INSTRUMENTATION` correctly advertises `.4` at **order 9** with orders
1–8 `done`, and an order-1 comparison would cry wolf on every such tree. **The extractor is
reused, never forked** (`feedback_full_factorization`): the tree side of every comparison is
`frontier_integrity.parse`, so the two legs cannot drift into parsing one document two ways
— which is precisely the defect the paragraph above found *inside* that module. **Inside
this doctrine and not a twelfth**, on the `.26` precedent and `0065` §(b) for the same
measured reason: this is the resume read path, which `MEMORY-ARCH` already owns. **18
rung-R1 `--self-test` rows**, of which `P1`–`P6` parse **TEXT** so the extractor is
exercised rather than bypassed, `S1` holds the convention-B shape silent, `S3`/`S4` hold a
tree whose frontier is **prose** silent by construction rather than by exemption, and
`F2`/`F3` replay the two live drifts. **The host wiring is proved live in both directions**
by `negative_control.sh probe`, which asserts the mutation landed: restoring the stale row
fails the host at exit 1, while rewriting three **closed** leaf ids inside a **clause**
leaves it at exit 0. **Honest limit:** the fallback basis reads the **tip commit only**, so
a growth in an earlier commit of a bypassed multi-commit push is not re-examined — narrowing
it needs a range, and a range needs a remote ref §4(3) forbids. **And the new leg asserts
agreement, never that the row ORDER is right** — `0069`'s actual unique content, which no
derivation can check because nothing else holds it **AN EIGHTH ASSERTION was added at
`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.43` (decision
[`0092`](../decisions/0092-a-closed-section-set-bounds-the-count-of-parts-never-the-size-of-one.md);
owner directive `2026-08-19`): `MEMORY.md`'s STATIC PREAMBLE is budgeted at 1,536 B.** It
closes the half the fifth assertion structurally could not: **a closed set bounds the COUNT
of parts and never the size of one**. Measured the day it landed, partition-floored — of
2,984 B the four overwrite-only fields' section was 1,050 B (**35.2 %**) and the static
preamble was 1,934 B (**64.8 %**), a ratio barely moved from the **66.5 %** `0070` closed
the section set to fix. The reason is visible at the commit that caused it: the preamble
went **764 → 1,934 B, ×2.53, in `921dc99` itself**, because the four deleted pointer
sections' routing content was folded into the one surviving non-field section instead of
being routed out. **And it was a declared derivation input nothing asserted** — the registry
derives this surface's health target as *static preamble (2,030 B measured) + 4 × 384*, so
the preamble is load-bearing arithmetic that had been held in place by discipline across
**82** revisions and by no mechanism, which is exactly the *earned versus ticked* line §6.1
draws. The budget is **reused, never minted**: `MEMORY_ARCHITECTURE.md` §6's template
declares `## How to resume` as three pointer bullets and a pointer line is the same shape as
a resume field, so `(1 title + 3 bullets) × 384 B = 1,536 B`. **Not fitted, and the proof is
that it fired on the tree that introduced it** — 1,934 B is 1.26× it, so the reduction and
the assertion land in one commit and the registered check has been seen to fire on a real
breach rather than only on a fixture. **The subject is a SUBTRACTION rather than a prefix**
— file bytes minus the `## Current state` section, i.e. *everything in layer A's file that
is not layer A* — so it survives the two permitted sections being reordered, and the layer-A
section name is a swept parameter so `S13` can floor the extractor at rung R1 without
touching a file. What was removed was **proved duplicate first**: a 1,172 B table
enumerating nine decision records, failing `0033`'s three-part test on all three counts (all
nine resolve under `docs/decisions/`; the corpus went **70 → 91** while the list stayed at
**9**; **0** scripts read it), and a restatement of what this very check prints on a
`latest_commit:` field. Result: **2,984 → 1,771 B**, preamble **1,934 → 718 B**, widest line
**1,172 → 314 B**, and layer A's share of its own file **35.2 → 59.5 %**. Three declarations
ratchet **down** — health target 4,096 → 3,072 B, milestones 3,328/4,096 → 2,304/3,072,
`max_line_bytes` 1,280 → 768 with its ceiling 2,560 → 1,536 — and the 32,768 B file ceiling
is untouched, being derived from a different property. **Honest limit:** this bounds the
preamble's SIZE, not its CONTENT — 1,536 B of the wrong thing passes, and what makes the
content rule enforceable is the failure message naming the pointer contract, which is prose
on a path only a breach reaches. **Superseded in that limit by the ninth assertion below,
which bounds the two kinds that were actually present** **A NINTH AND TENTH ASSERTION were
added at `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.47` (decision
[`0094`](../decisions/0094-a-resume-pointer-holds-the-pointer-and-a-ratchet-is-what-makes-that-mechanical.md);
the owner's directive of `2026-08-19`, **repeated**): a resume field carries no link and no
decision-record id, and the file may not GROW.** A repeated directive is evidence the
previous treatment missed, and the miss was already named in `0092`'s own honest limit —
*1,536 B of the wrong thing passes*. The eighth assertion bounds the preamble's **size**;
these bound its **kind** and its **direction**. **The routing section was deleted rather
than shrunk, and the duplicate was proved destination by destination first** (rule 5): all
**six** harness bootstrap files carry a **byte-identical** body and every one is read
*before* this file by construction, so `## How to resume` was a **seventh** copy —
`README.md`, `MEMORY_ARCHITECTURE.md`, `docs/tasks/`, `COMMIT.md`, `docs/decisions/` and
`scripts/check_doctrines.sh` appear in **6 of 6**, and `SESSION_BOOTSTRAP.md` and
`docs/TASK_TREE.md` in `README.md`, which all six name first. No destination had this file
as sole custodian. **All four fields breached assertion 9 on the previous revision**, each
carrying the *rule about the field* rather than the field: *ONE unit, never a roster ⇒
`0050`*, *ONE action, never a queue*, a paragraph restating `0041` §(g), a clause pointing
at `0065` §(d) — every one already recorded where it is owned. It cannot cry wolf, because a
work-unit id contains neither a link nor a four-digit record id. **Assertion 10 is a
RATCHET, not a cap, and that distinction is the whole of it:** every other bound here says
how big layer A *may* be, while an overwrite-only file also admits the stronger claim that
it **may not get bigger than it has been**. Pinned at **663 B** = the measured 279 B plus
one existing per-field budget of headroom, minting no new constant, and it **ratchets down
only** — a landed reduction moves it down
([`0084`](../decisions/0084-a-landed-reduction-moves-the-pin-and-a-warning-state-holds-the-record.md)),
raising it needs a reviewed record, never an edit to the constant. Result: **1,863 → 279
B**, preamble **718 → 39 B**, layer A's share of its own file **59.5 → 86.0 %**, widest line
**332 → 111 B**; the section set closes to **one**, and health target, milestones and both
max-line numbers all ratchet **down**. **WRITING THE CONTROL FOUND THE ASSERTION INERT, and
the lesson generalizes past this check:** assertion 9's predicate was made a swept parameter
as it was written (`-4.45`'s rule, applied before it was needed) — but a `${VAR:-…}` default
**terminates at the first unescaped `}`**, so a regex containing `{3}` truncated to
`0[0-9]{3` and matched nothing while reporting four green fields. A control sweeping only to
a token that is *absent* would have agreed with it. **Sweep a predicate to something that
must FIRE, not only to something that must not** — `F1` is that row, and it is what found
this. `S4`/`S5` were repaired in the same commit because their swept section lists were
written against a default this record changed, and `S9`–`S12` re-sized because the subject
they are aimed at shrank by 6.7× — **a control row is sized against its subject, and this
subject moved**

**Assertions 11 and 12 are about the SIX POINTERS, not `MEMORY.md`** (`BOOTSTRAP-READ-CONTRACT.2`,
`2026-08-28`): every pointer names the read contract (`BOOTSTRAP_READ_CONTRACT`, swept), and all six
**bodies** — the file minus the title line Group C lets each carry — are byte-identical, which
`DOCTRINE_ENFORCEMENT.md` §8 Group C had required in prose and **nothing had ever checked**. They
stop `0049` §(c)'s second read contract growing back after `.3` deleted it. **Decided on
measurement:** the by-product route fails (two leaves proved parity with throwaway scripts), and
replaying every commit that touched one of the six gives **6 of 6** compliant. **The floor is on the
COMPARISON** — two empty extractions are equal, so a short body is an *extractor* failure and fewer
than two comparable bodies is never parity. **Ceiling stated:** nothing asserts a pointer carries no
reading *list*, that being §9's prose class and self-tickable besides. Rows `B1`–`B5`; read `B4`,
where identical bodies under **different titles** must stay silent.
