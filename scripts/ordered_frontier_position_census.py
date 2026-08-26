#!/usr/bin/env python3
"""Census `ordered_frontier_position` declarations against the frontier they name.

`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.64`'s producer, promoted out of `.cache/scratch/`
because a claim whose only leg is prose is a claim nobody can re-check (`TOOLBOX.md` §9,
`CLAIM_VERIFICATION.md` leg 3).

Every debt block in `docs/live-doc-registry.json` may declare an `ordered_frontier_position`
beside its `remediation_owner`. Nothing compares the two: `live_doc_inventory.DEBT_REQUIRED_COMMON`
asserts PRESENCE, and `control_debt_declarations.sh` row J uses the field as a text anchor. This
walks both sides at a named revision and reports the join, so the claim is a command rather than
a sentence.

RUN IT AT MORE THAN ONE REVISION. The single-snapshot form supports `0 of N agree` and cannot
say WHY -- the first version of this measurement concluded `the cause is the rollover` from one
snapshot, and the run immediately before the seal returns 11 agree / 13 disagree, which falsifies
it. Pass revisions explicitly.

Deterministic: reads git and the tree, mutates nothing (`DOCTRINE_ENFORCEMENT.md` §4).

  python3 scripts/ordered_frontier_position_census.py
  python3 scripts/ordered_frontier_position_census.py 8b83543:LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4
"""

import json, re, subprocess, sys

def blob(rev, path):
    return subprocess.run(['git','show',f'{rev}:{path}'],capture_output=True,text=True).stdout

def census(rev, treepath, treeid_re):
    d = json.loads(blob(rev, 'docs/live-doc-registry.json'))
    decls, debt_blocks = [], 0
    def walk(o):
        nonlocal debt_blocks
        if isinstance(o, dict):
            if 'pinned_by_leaf' in o or 'remediation_owner' in o:
                debt_blocks += 1
                decls.append((o.get('remediation_owner'), o.get('ordered_frontier_position')))
            for v in o.values(): walk(v)
        elif isinstance(o, list):
            for v in o: walk(v)
    walk(d)
    txt = blob(rev, treepath)
    order = {m.group(2): m.group(1) for m in
             re.finditer(r"^\| (\d+|—) \| `("+treeid_re+r"\.\d+)` \|", txt, re.M)}
    return decls, debt_blocks, order

ARGS = sys.argv[1:] or ["HEAD:LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5"]
PAIRS = []
for a in ARGS:
    rev, _, tid = a.partition(":")
    tid = tid or "LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5"
    PAIRS.append((rev, f"docs/tasks/{tid}.md", tid))

for rev, treepath, tid in PAIRS:
    decls, blocks, order = census(rev, treepath, tid)
    with_field = [(o,p) for o,p in decls if p is not None]
    no_field   = [(o,p) for o,p in decls if p is None]
    agree = sum(1 for o,p in with_field if order.get(o) not in (None,'—') and int(order[o])==int(p))
    joinable = [(o,p) for o,p in with_field if order.get(o) not in (None,'—')]
    deltas = [int(order[o])-int(p) for o,p in joinable]
    print(f"REV {rev}")
    print(f"  debt-ish blocks seen              {blocks}")
    print(f"  ... declaring ordered_frontier_position  {len(with_field)}   without it: {len(no_field)}")
    print(f"  ... joinable to this tree's frontier     {len(joinable)}")
    if not with_field:
        raise SystemExit("ofp-census: FLOOR: 0 declarations found — the walker is broken, not the registry")
    print(f"  AGREE {agree} of {len(joinable)}   delta range {min(deltas)} .. {max(deltas)}")
    print()
