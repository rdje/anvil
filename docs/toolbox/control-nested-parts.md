# `scripts/control_nested_parts.py`

Catalogued under **6. Gate quality** of [`TOOLBOX.md`](../../TOOLBOX.md) Part 1, which
carries this instrument's one-line summary and its invocation.

## What it pinpoints

whether the **nested part selector**'s three specified properties can fire — and whether the
selector
[`0093`](../decisions/0093-a-part-is-the-unit-the-surfaces-own-readers-already-cite-it-by.md)
§(d) **refused** gets the opposite verdict from the one it specified. `-4.3b1` moved that
selector out of `part_depth_probe.py` and into `live_doc_inventory.nested_sections`, where
`--partitions`, `--debt`, `per_part_state` and `check_live_doc_containment.measure_parts`
all reach a part; three properties asserted with nothing able to break them is §9's vacuous
pass. **`D1`/`D2` are the rows to read, and they need no mutation at all**: the same
predicates are run against the FLAT level-3 partition and must FAIL on **8 of 8** surfaces
that have a `###` — it drops everything before the first one and its parts run across a `##`
boundary. `F1`–`F3a` then REBIND `nested_sections` in process so each property is seen
firing, and **`F3` is the isolation row**: renaming every parent-level part fires property 3
while 1 and 2 stay silent, so the three predicates are not one predicate wearing three
names. `S0`/`P1`/`P2` clear the live subject **first** and prove both halves of the
population non-empty (**5** surfaces with no `###`, **8** with one), which is §7's
saturated-instrument trap and the reason `P1` cannot pass because nothing ever nests.
**Writing it corrected the leaf's own first predicate:** a child heading line is not
DROPPED, it becomes the part's NAME and is charged at `len(name) + level + 2` — exactly that
line's bytes plus its newline — so the claim is a **reconstruction** one, and every surface
with a `###` failed until it was stated that way. **RUNG R1 THROUGHOUT** (`0047`): every
mutation is an in-process rebind, so `exit 9` cannot occur and `-4.45`'s hardcoded-literal
complaint does not apply

## Output

13 rows PASS/FAIL + exit status, discriminated `0` green · `1` a row failed · `2` broken or
a tripped population floor; no file is written, and `T1` compares `git status --porcelain`
either side
