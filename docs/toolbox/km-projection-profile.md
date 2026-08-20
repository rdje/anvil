# `scripts/km_projection_profile.py`

Catalogued under **10. Live-document containment** of [`TOOLBOX.md`](../../TOOLBOX.md) Part
1, which carries this instrument's one-line summary and its invocation.

## What it pinpoints

**what `KNOWLEDGE_MAP.md` is MADE OF, and how much of it is one field copied** — the
measurement that has to happen *before* a bound is designed, since a bound is fitted to
whatever was measured. **Three legs, never summed: COMPOSITION** (bytes per section, located
by the document's own `## ` headings), **DUPLICATION** (for each per-**fact** field the root
view repeats: the first copy per fact, every copy after it, and whether the catalog holds a
counterpart), and **PER-FACT** (the class's own unit — p90 answer keys × the reviewed
content line, both **read** rather than typed). Measured `2026-08-14` **before `-2.5a`**:
the question text a question index exists to hold was **10.1 %** of the root view, while
`reverify` repeats cost **481,936 B — 44.4 % of the whole file**, with **0** facts lacking a
catalog counterpart. **`-2.5a` removed it**: the map went **1,085,719 → 555,072 B (−48.9
%)**, the root view **797,503 → 266,856 B (−66.5 %)**, and facts over the per-fact target
**51 of 158 → 0**. The probe is now that repair's **regression guard** as much as the
measurement that motivated it. **The duplicate is proved at the GENERATOR, not at the
output**, which is the stronger claim rule 5 needs: `gen_knowledge_map.sh` feeds one `awk`
variable into both the per-answer `Q` record and the per-fact `F` record, so the copies are
identical **by construction** and stay so for cards not yet written — where a byte
comparison of today's output establishes only today. **`ROW_FIELDS` is authoritative, not a
shadow** (`0033` test 1) and is **floored against the generator's own `Emits:` contract**,
so a field emitted and not described is a hard failure rather than a silent omission. **NOT
a gate** — the exit code is instrument health, so a surface that is half copy prints at exit
`0`

## Output

composition, duplication and per-fact tables; **11 rung-R1 control rows**, `S0` asserting
the real repository clean **first**. **THREE ROWS DIED WHEN THE DEFECT THEY DESCRIBED WAS
REPAIRED, and rewriting them is the lesson**: a row written against a *defect* expires with
it, where a row written against the *invariant* does not. `S2a` now asserts no per-fact
field but `date` survives in the root view (the regression guard), `S2b`/`S2c` prove on
**constructed** rows that the leg still fires and still reports an orphan — a zero being
worthless without them — and `S4` asserts every row matches the declared **grammar**, so a
new per-row field fails here rather than being measured as growth. `F3` deletes a field from
`ROW_FIELDS` and requires the generator floor to fire; it **failed on its first run**,
because the generator's `Emits:` line ends in commentary and a fullmatch silently dropped
the very field the floor exists to catch, and it **failed again** after `-2.5a` when its
carrier stopped being emitted — so the carrier is now **derived** from the generator rather
than named. `S1` is a partition identity: the three sections must reproduce the file byte
for byte
