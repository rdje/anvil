# Knowledge Map (KM) — a derived, question-keyed retrieval layer

A portable, **harness-agnostic** extension to the Durable Memory Architecture that makes
sure an AI/LLM (or a human) **never has to do archaeology** — re-deriving a fact from code
or runtime — to rediscover something that was *already logged once*.

This file is intentionally **project-agnostic**: it names no nouns from any one codebase.
Drop the `knowledge-map/` bundle into any repository that already uses **task-trees** +
`MEMORY_ARCHITECTURE.md` and it applies as-is.

> One-line thesis: **durable facts become findable when each is a small, self-describing,
> front-mattered file, and a machine derives a question-keyed index from them — so
> retrieval is one lookup, not an excavation.**

---

## 0. The problem this solves (and the one it does not)

Teams that already write things down still watch a fresh agent **re-derive facts from
code**. That is *archaeology*, and it is a **retrieval** failure, not a recording failure:
the fact existed (in a task leaf, a commit message, a decision record) but the next session
could not *find* it, so it dug it out of the source again and — worse — sometimes dressed
the re-derivation up as diligence.

Be honest about the ceiling. There are **two** kinds of "finding a fact":

- **Re-deriving a fact that was already established** (a root cause, an architectural
  decision, a gotcha). This is the archaeology the KM **eliminates**.
- **Measuring the current state of a living system for the first time** (today's metric,
  which case fails right now). You *cannot* pre-write a measurement you have not taken;
  this is legitimate **diagnostics**, not a failure. The KM's job there is narrow: once
  measured, its durable **conclusion** becomes a fact card so nobody measures it twice.

Target: **zero archaeology for structural/causal facts; diagnostics only for genuinely-new
state, whose conclusions then become facts.**

---

## 1. Why a derived index (and not a hand-curated one)

A hand-maintained index is the very anti-pattern `MEMORY_ARCHITECTURE.md` forbids
("prefer derived over hand-written … so it cannot drift"; "hand-maintained current-state
that drifts" is an explicit anti-pattern). It also costs time at every commit. So the KM
splits the two costs and keeps only the cheap one:

- **Curation cost** — a human/agent deciding what to index and phrasing the keys. This is
  the expensive, rot-prone part. The KM **eliminates** it: the keys live *inside* each
  fact file, authored once, when you write the fact you were recording anyway.
- **Generation cost** — a script scanning files and emitting the map. Milliseconds. The
  **machine** pays it (in the pre-commit hook), never the workflow, never the agent.

The map is a **build artifact**, never hand-edited, **deterministic** (sorted, no
timestamps) so "regenerate-and-diff" is a valid sync gate. Because the facts are atomic and
front-mattered, an agent can also **skip the map entirely** and grep the fact files
directly — the map is a convenience cache, not a load-bearing dependency. (Contrast a
hand-index, where staleness breaks everything.)

---

## 2. What a fact is

A **fact** is one `.md` file whose YAML front-matter has a **non-empty `answers:` list**.
The presence of `answers:` *is* the marker — no separate flag. Required and optional
fields:

| Field | Req? | Purpose |
|---|---|---|
| `id` | ✅ | stable, unique, kebab-case identifier (used as the map anchor) |
| `title` | ✅ | one-line human title |
| `answers` | ✅ | the **questions a future agent will search for**, in *their* words (this is the retrieval surface — list synonyms) |
| `date` | ✅ | when the fact was established (absolute, `YYYY-MM-DD`) |
| `evidence` *or* `reverify` | ✅ (≥1) | what proves it / the cheap command to re-confirm it |
| `reverify` | ⬚ | a single cheap command that re-establishes the fact (so an agent trusts it, or runs ONE command — never full archaeology) |
| `tags` | ⬚ | topical tags |
| `status` | ⬚ | `current` (default) · `superseded` · `deprecated` |
| `supersedes` | ⬚ | id of the fact this replaces |

Front-matter format is a **constrained YAML subset** (so it parses in portable awk):
scalars `key: value`; inline lists `key: [a, b]`; block lists (`key:` then `  - item`).
Use **plain or double-quoted** scalars; **no tabs** in values; questions containing a comma
must use the block-list form. Copy `templates/FACT_TEMPLATE.md` to start.

---

## 3. The six properties LLMs need (why the format is shaped this way)

Humans *browse and recognize*; LLMs *query (grep/semantic) and follow pointers*. So:

1. **Query-shaped keys.** `answers:` are phrased as the questions you'd actually grep —
   not topics a human would skim. Include synonyms and the literal error string.
2. **Canonical vocabulary.** One canonical term per concept; list aliases in `answers:` so
   any search term routes to the one home. (Grep is lexical — drift loses half the hits.)
3. **Atomic, titled units.** One fact per file; the `title` *is* the index entry. (A fact
   buried at line 480 of a 600-line chapter is grep-findable but expensive to read.)
4. **Self-dating + self-verifying.** `date` + `evidence` + `reverify` let an agent *trust*
   a fact, or re-confirm with **one** command — instead of re-deriving "to be safe."
5. **Stable anchors + cross-links.** `id` is a stable anchor; link related facts with
   `[[other-id]]` so one lookup leads to its neighbors.
6. **Pointer, not copy.** A fact card *points to* the canonical home (book chapter, code,
   decision record). The full story stays there; the card makes it findable.

---

## 4. What to index — and what NEVER to convert

**The KM is additive. You convert nothing.** It is a retrieval layer *on top of* your
existing docs, not a replacement. Each existing layer keeps its job; the KM points into it.

| Layer | Role | KM relationship |
|---|---|---|
| mdBook | narrative / teaching | **destination** — a card's body links to the chapter |
| live status / changelog | current state | not indexed — changes too fast (it's not a durable fact) |
| task-trees | work frontier (layer B) | not indexed — a fact that *emerges* from a task is promoted to a card on conclusion |
| decision records (layer C) | durable ADR facts | **optionally** add `answers:` front-matter in place to fold one into the map (zero duplication) |
| **Knowledge Map** | retrieval index | **derived** from the cards above |

**DO** write a card when:
- you establish a **durable, structural/causal fact** (a root cause, an architectural
  constraint, a gotcha, where-something-lives) — i.e. the kind that would otherwise need
  archaeology; or
- you **catch yourself re-deriving** a fact that should already have been written down
  (write the card *then*, so it never recurs).

**DON'T**:
- ❌ Convert prose docs/the book/task-trees into cards (destroys narrative, duplicates
  content, goes stale — the §12 anti-pattern).
- ❌ Hand-edit the generated map. It is derived.
- ❌ Card a **measurement that changes every run** (a metric, today's count). Card the
  durable **conclusion**, not the reading.
- ❌ Card narrative/teaching (book's job), current status (live-docs' job), history
  (git's job).
- ❌ Duplicate a fact across cards. One canonical card per fact; `supersedes` when it
  changes (don't silently rewrite).
- ❌ Omit `evidence`/`reverify` — without them an agent re-derives anyway, defeating the
  purpose.
- ❌ Put nondeterminism (timestamps) into the map — it breaks the sync gate.

There is **no migration project.** The map grows one cheap card at a time; each card
permanently retires one future archaeology.

---

## 5. The scripts, and what they emit

Two portable scripts (POSIX shell + awk; work on BSD/macOS and GNU/Linux):

- **`scripts/gen_knowledge_map.sh`** — scans `KM_SCAN_DIRS`, parses each fact's
  front-matter, and emits a deterministic **set** of files: a bounded root index at
  `KM_OUTPUT` and a **trie of bounded question shards** under `KM_SHARD_DIR`.
  `--print-map-path` and `--print-shard-dir` print the resolved paths. It emits **no
  id-keyed catalog**; an id resolves to its file by the rule in §5.2.
- **`scripts/check_knowledge_map.sh`** — fails nonzero if any fact is missing a required
  field, if two facts share an `id`, if the committed **set** differs from a fresh
  regeneration in **either direction**, if any emitted file exceeds the per-shard bound, or
  if §5.2's resolution rule is not total and injective. This is what the hook and CI run.

Config precedence (`scripts/knowledge_map.conf`, all `:=` assignments): **environment >
repo-root `.knowledge_map.conf` > bundle default**. Knobs: `KM_SCAN_DIRS`, `KM_OUTPUT`,
`KM_TITLE`, `KM_SHARD_BOUND`. (`KM_SHARD_DIR` is *derived* from `KM_OUTPUT` and should not
be set independently — the generator deletes its own previous output there, so a shard
directory that did not follow `KM_OUTPUT` would let a regeneration into a scratch path
erase the committed set.)

### 5.1 Why a trie, and what is actually bounded

A question index owes **one row per question key**, so its extent is the fact count. That
makes it the one shape a *fixed* partition cannot bound: whatever you partition on — the
first word, the first letter, the source directory — a bucket's extent is the questions
falling in it, and that grows exactly as the whole does. **Sharding relocates growth; it
does not stop it.**

What bounds every file is a partition **allowed to grow**:

- The **boundary** is the question's tokens, taken as successive levels of a **trie**, with
  **path compression** — a level that fails to separate is skipped rather than treated as a
  dead end. This matters: every question beginning *"how do I …"* agrees for three tokens
  and differs at the fourth, and a splitter without compression declares the node
  unsplittable and reports the design unbounded when it is merely deep.
- The **discriminator must be TOTAL**, and question text alone is not: two different facts
  may publish the same question. The **fact id** is therefore appended to the key sequence.
  A trie keyed on the question alone reaches a node it cannot divide, and *an undividable
  node is an unbounded file wearing a bound.*
- The **root is a node of the same trie**, held to the same bound. That is what lets one
  rule bound the entry point and the shards together, rather than two rules that can
  disagree.
- The **split operation is pure recomputation** — the whole tree is a function of the fact
  set, rebuilt from scratch on every generation. No incremental split, no rotation, no
  state carried between runs, and therefore **no merge rule to get wrong**, which is what
  keeps derive-and-diff able to cover every emitted file.

State the limit rather than over-claiming it:

> **Bounded: every emitted file, the root included, by one rule.**
> **Not bounded, and not boundable: the total bytes, and the number of files.** Both grow
> with the fact count, because the information does.

Two honest consequences follow, and both are stated here rather than discovered later.
**Shard paths are not stable** — adding a fact can split a node and move a file — which is
why the checker compares the emitted set in *both* directions and why a hook that stages
the set must stage deletions too. And the split divides a node whose **rows** exceed the
bound; it has no branch for an index node that is too **wide**, so a very large fanout is
*reported* by the checker rather than paginated. Where the fanout is the vocabulary of
question first-words, that headroom is large — but it is a limit, not an absence of one.

### 5.2 Resolving an id without an index

The `id` is a stable anchor (§3), and cross-links are written `[[other-id]]` — so *something*
has to turn an id into a path. A generated **catalog**, one row per fact, is the obvious
answer and it is the wrong one. It is a stored copy of a function of the filename; it grows
one entry per fact without bound; and it grows **inside the file the read path enters**,
which is the one thing §5.1 exists to prevent. So the generator emits a rule instead:

> **A fact's file is the tracked `.md` under `KM_SCAN_DIRS` whose basename is `<id>.md`; if
> there is none, the one whose basename ends `-<id>.md`.** Exact match takes precedence.

Three properties make that a *replacement* for the table rather than a hope about filenames,
and the checker asserts all three on every run:

1. **Total** — every id resolves to at least one candidate.
2. **Injective** — to at most one.
3. **And that one is the fact's own file** — which (1) and (2) do not imply, because the
   scan directories also hold `.md` that are not facts (an index, a README, a record with no
   `answers:`). A rule can land on one of those; a stored table could not.

**Precedence is part of the rule, not a detail.** Nothing forbids one id from being a
hyphen-suffix of another — `foo` beside `bar-foo` and `baz-foo` — and where that happens the
suffix branch alone matches several files while only the exact branch separates them. A
checker consulting both branches at once would fire on a compliant repository.

**Why the assertion is not optional.** A stored table gives uniqueness away for free: one
row, one path. Nothing ever has to ask for it, so nothing ever measures it — which means the
metric you already have (*"does every id match some filename?"*) answers a **weaker**
question and answers it *yes* even when a lookup returns three files. **Totality is not
sufficiency.** Withdraw the table without the assertion and a checked fact quietly becomes a
convention.

---

## 6. Enforcement — so the map cannot rot

Mirror the four-layer defense from `MEMORY_ARCHITECTURE.md` §9 (a rule nothing checks is a
rule nothing follows):

- **Pre-commit hook** regenerates the map **and its shard set**, stages both — the shard
  directory with `git add -A`, so a shard the split no longer emits is *removed* rather
  than left behind — then runs the check. The agent spends **zero** time indexing and the
  set is always in sync. See `hooks/pre-commit.snippet`.
- **CI** runs `check_knowledge_map.sh` (same script) — catches a bypassed hook; a stale map
  or invalid fact **fails the build**. See `ci/knowledge-map-gate.yml`.

Because generation is deterministic, the hook's "regenerate + stage" makes drift
structurally impossible: the committed set always equals what the facts produce.

**A set is not a file, and the difference decides what the gate is worth.** A checker that
compares one path while the generator emits *N* leaves *N−1* files ungated — and reports
the same reassuring line while doing it. It must therefore compare the whole set, **in both
directions**: a file the generator emits and the tree lacks, and a file the tree carries
that the generator no longer emits. The second is the one a one-sided diff cannot see, and
it is not hypothetical — a pure-recomputation split *moves* files whenever the fact set
changes shape.

---

## 7. Read path — how a future agent uses it (no archaeology)

1. From the bootstrap entrypoint → open the map's **root index** (`KM_OUTPUT`) — your
   window and the agent's entry point.
2. **Descend.** Follow the entry your question's first words fall under, repeat until a
   leaf shard, then scan its rows for the question at hand and follow the one pointer to
   the canonical home. (While the whole question index still fits one bounded file, the
   root *is* that leaf and step 2 is a single scan — the small-repository case, unchanged.)
3. Trust the fact (it is dated + evidenced), or run its one `reverify` command.
4. Only if the fact is genuinely **not** in the map is new investigation warranted — and
   its conclusion becomes a new card before the turn ends.

The descent is what a bounded read path costs: each step is one file you can take in a
single read, which is the property the per-shard bound is derived from. **Do not bookmark a
shard** — its path is a function of the current fact set and moves when a node splits;
enter from the root every time, or grep the fact files directly (§1).

**Holding an `id` rather than a question** — following an `[[other-id]]` cross-link — apply
§5.2's rule and open the file directly. The map is not consulted at all, and that is the
point: §1 and §9 already say the map is a convenience cache and that facts must stay
findable without it, and this is what that means in the id direction.

---

## 8. Adoption checklist (any repo already using task-trees + MEMORY_ARCHITECTURE)

1. Copy the `knowledge-map/` bundle into the repo root; commit it.
2. `bash knowledge-map/install.sh` (creates `docs/knowledge/`, generates the first map,
   prints the hook + CI wiring) — or do those steps by hand from §6.
3. Add the hook snippet (`hooks/pre-commit.snippet`) to `.githooks/pre-commit`; ensure
   `git config core.hooksPath .githooks` is set.
4. Add the CI step (`ci/knowledge-map-gate.yml`) to your pipeline.
5. Seed it: write a card for each fact you have recently had to re-derive. Going forward,
   add a card whenever you establish a durable fact or catch archaeology.
6. *(Optional)* fold high-traffic `docs/decisions/` records into the map by adding
   `answers:` front-matter in place.

---

## 9. Anti-patterns (quick reference)

- ❌ Hand-editing the generated map.
- ❌ A big-bang "convert all docs to the KM" project.
- ❌ Cards that duplicate book/prose instead of pointing to it.
- ❌ Carding volatile metrics instead of durable conclusions.
- ❌ Cards with no `evidence`/`reverify` (agent re-derives anyway).
- ❌ Nondeterministic map output (breaks the sync gate).
- ❌ Treating the map as load-bearing — facts must stay greppable without it.
- ❌ Emitting an id-keyed catalog beside the question index — it is a stored copy of a
  resolution rule (§5.2), and it grows without bound inside the file the read path enters.
- ❌ An index with no enforcement — it rots.

---

*This bundle is itself an instance of what it describes: small, structured, in-repo,
git-tracked, self-describing, and backed by a derive-and-diff gate so it is hard to let it
drift. It composes with — and does not replace — `MEMORY_ARCHITECTURE.md`.*
