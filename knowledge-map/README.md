# Knowledge Map (KM) bundle

A self-contained, **project-agnostic**, git-tracked deliverable that gives an AI/LLM (or a
human) a **question-keyed, machine-derived index** over a repo's durable facts — so a future
session **never has to do archaeology** (re-derive a fact from code or runtime) to find
something that was already logged once.

It is an **additive extension** to the Durable Memory Architecture
(`MEMORY_ARCHITECTURE.md`) + task-trees. It **replaces nothing** and requires **no
conversion** of existing docs — see `FAQ.md`.

## Adopt it in another project (copy the bundle)

```bash
cp -r knowledge-map /path/to/other-repo/        # copy the whole self-contained bundle
cd /path/to/other-repo
bash knowledge-map/install.sh                    # create fact dir, gen first map, print wiring
git config core.hooksPath .githooks             # if not already set
# then apply the hook + CI snippets the installer prints
```

The only per-project knobs (env, or a repo-root `.knowledge_map.conf`):
`KM_SCAN_DIRS` (default `docs/knowledge docs/decisions`), `KM_OUTPUT`
(default `KNOWLEDGE_MAP.md`), `KM_TITLE`, `KM_SHARD_BOUND` (the per-file byte bound,
default 32,768 — reused from one-call readability, never fitted to a fact count). The
shard directory is **derived** from `KM_OUTPUT` and is deliberately not a separate knob.

## What's in the bundle

| Path | What it is |
|---|---|
| `KNOWLEDGE_MAP_ARCHITECTURE.md` | the standard: the model, the fact format, what to index / what NEVER to convert, enforcement, the read path |
| `FAQ.md` | plain-language explainer (no conversion, the ceiling, costs, sizing) |
| `scripts/gen_knowledge_map.sh` | derives the deterministic map — a bounded root index and a trie of bounded question shards — from fact front-matter. No id-keyed catalog: an id resolves by the rule in `KNOWLEDGE_MAP_ARCHITECTURE.md` §5.2 |
| `scripts/check_knowledge_map.sh` | validates facts + asserts the whole emitted **set** is in sync, in both directions, and within the per-shard bound (hook + CI) |
| `scripts/knowledge_map.conf` | bundle-default config (`:=`, so env / repo override win) |
| `templates/FACT_TEMPLATE.md` | copy this to author a fact |
| `hooks/pre-commit.snippet` | lines to add to `.githooks/pre-commit` |
| `ci/knowledge-map-gate.yml` | the CI backstop |
| `install.sh` | idempotent adoption helper |

## The model in one breath

A **fact** is one `.md` with a non-empty `answers:` list in its YAML front-matter (the
questions an agent would search for) plus `id`/`title`/`date` and `evidence`/`reverify`. The
generator harvests those into a deterministic question index — one bounded root index over
a trie of bounded shards, so **every emitted file** can be read in a single call however
many facts the repo accumulates. The pre-commit hook and CI regenerate the whole set
in ignored paths and validate it. A fact card is a
**signpost** that points at the canonical home (book/code/decision record) — it does not copy
it. Facts are added **lazily**, one at a time, whenever you establish a durable fact or catch
yourself re-deriving one. **No migration project.**

## How a future agent uses it

1. Run `knowledge-map/scripts/gen_knowledge_map.sh` after checkout and open
   `KNOWLEDGE_MAP.md`, the root index. 2. Follow the entry your question's first words
fall under, repeat until a leaf shard, then find the question. (In a small repo the root
*is* the leaf and this is one scan.) 3. Follow the one pointer; trust the dated fact or run
its `reverify` command. 4. Only investigate if the fact genuinely is not there — then write
a card so it never has to be investigated again.

Enter from the root each time: a shard's path is a function of the current fact set and
moves when a node splits, so it is not a thing to bookmark.

> Read `KNOWLEDGE_MAP_ARCHITECTURE.md` and `FAQ.md` before authoring facts.
