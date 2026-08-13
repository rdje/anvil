#!/usr/bin/env python3
"""Measure WHAT a `docs/tasks/` part is made of, and HOW SOON it reaches its ceiling.

`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.16b3` owns the per-part debt `.5b` pinned against
this collection and names one operation — *"split an oversized live tree into two trees"*,
additively, keeping every published id. Rule 5 puts the proof first: measure before a byte
moves, and report an ANATOMY rather than a percentage. This is that measurement, and it is
the one `scripts/task_collection_seal_probe.py` does not make: that probe costs a member
LEAVING the collection, this one costs a member GROWING inside it.

FOUR LEGS, reported separately and never summed — they answer four different questions
about one part, and only together do they say whether an operation can help it.

  * ANATOMY — bytes per section, against the section list `docs/TASK_TREE.md` actually
    requires. A section a part carries that the contract does not name is ACCRETION, and it
    is reported as its own class rather than folded into a total. The widest content line is
    attributed TO ITS SECTION, which is the fact a bare max-line figure cannot carry.
  * EVIDENCE FLOOR — bytes in the two surfaces `COMMIT.md` step 2 and
    `DOCTRINE_ENFORCEMENT.md` §6 make the sole live-doc evidence leg since decision `0053`:
    a leaf's own `Verification:` field and the tree's `## Verification Log`. These may not
    be trimmed to hit a number — `.16`, `.16b` and `.16b3` all forbid it in their own words
    — so this is the FLOOR under any per-part target, and a part whose floor already exceeds
    the target cannot meet it by any operation this repository permits.
  * HEADROOM — each part's own measured transaction quantum, and how many ordinary updates
    fit below the frozen per-part ceiling. A per-part ceiling that may never be raised (the
    ratchet runs down only) turns "how big is it" into "how many more commits does it have",
    which is the question that actually orders the work.
  * ROLLOVER — the verdict that headroom figure earns, against the trigger
    `docs/live-doc-registry.json` declares (`0062`): rollover-required below one ordinary
    update, warning below two, plus the SEAL legs — which parts are `sealed`, where each seal
    landed, and whether anything has written to one since. The thresholds are READ, never
    typed, and the seal's "forward growth is zero" claim is re-derived from git rather than
    taken from the author who declared it.

WHY THE HEADROOM LEG IS THE ONE THAT ORDERS THE WORK. Size alone nominates the biggest part.
Headroom nominates the part that will BREACH first, and the two are not the same part: a
sealed-in-practice tree with no frontier grows at zero regardless of its size, while a tree
under active work spends its headroom every slice. An operation applied to the biggest file
can leave the actual breach untouched — the same shape `.16b` measured when it found that
sealing 70 terminal members left all four worst parts standing.

WHAT IT IS NOT. Not a gate, and deliberately absent from `scripts/check_doctrines.sh`: the
exit code reports INSTRUMENT health — a broken extractor, a tripped floor — and never the
repository's compliance, the line `TOOLBOX.md` §10 draws for `--census`, `--debt` and
`task_collection_seal_probe.py`. A part with 0.9 transactions of headroom is a FINDING,
printed at exit 0; a section matcher that matches nothing is a BROKEN INSTRUMENT, and
exits 1.

NOTHING HERE IS RE-TYPED. The part selector, the per-part target and the frozen ceiling come
from `docs/live-doc-registry.json`; the required section names come from `docs/TASK_TREE.md`
*Required Task File Sections*; the leaf record's field names come from that file's *Node
Rules* block; the transaction quantum is `live_doc_inventory.update_profile`, the primitive
that owns what an ordinary update IS. One mechanism, never two
(`feedback_full_factorization`).

The one thing this file DECIDES rather than derives is WHICH of those names are the evidence
floor — `Verification` and *Verification log* — and that is a definition, not a mirrored
set: decision `0033`'s shadow test needs derivable ∧ growth-coupled ∧ silent, and the
evidence contract names exactly two surfaces and does not grow with the collection. Both
names are still READ from `docs/TASK_TREE.md` rather than spelled here, so a rename of
either is a floor failure and not a silent miss.

Deterministic: sorted input, no clock, no randomness, repo-relative paths only. Reads the
repository and git; mutates nothing (`DOCTRINE_ENFORCEMENT.md` §4).
"""

from __future__ import annotations

import argparse
import json
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

from live_doc_inventory import REGISTRY, sh, update_profile  # noqa: E402

SURFACE = "docs/tasks/"
WORKFLOW = "docs/TASK_TREE.md"

# `## Heading` at the top level of a task file. Fence-masking is deliberately NOT applied:
# a task file's fenced blocks are node records and pasted tool output, and no tracked member
# opens a fenced line with `## `. The floor below catches it if that ever stops being true.
HEADING_RE = re.compile(r"^##\s+(.+?)\s*$")

# A bullet in the workflow's own contract list: `- Metadata: tree ID, status, ...`
CONTRACT_ITEM_RE = re.compile(r"^-\s+([A-Z][A-Za-z -]*?):", re.M)

# A field of the leaf record in the workflow's `Node Rules` fenced block: `  Verification: `
NODE_FIELD_RE = re.compile(r"^ {2}([A-Z][A-Za-z]*):", re.M)

# The two names the evidence contract protects, as they appear in the two surfaces above.
# Read from the workflow rather than spelled out; see the module docstring.
EVIDENCE_SECTION = "verification log"
EVIDENCE_FIELD = "Verification"

# The tree-level declaration a rollover writes (`0062` §(c)). Searched in git history with
# `git log -S` to locate the SEALING COMMIT, so the "no writes after the seal" claim is
# re-derived from history rather than taken from the author who made it.
SEAL_TOKEN = "- Status: `sealed`"
SEAL_RE = re.compile(r"^- Status: `sealed`", re.M)


# --------------------------------------------------------------------------- the contract


def workflow_section(name: str) -> str:
    """One `## ` section body of `docs/TASK_TREE.md`, by heading prefix."""
    with open(os.path.join(ROOT, WORKFLOW), encoding="utf-8") as fh:
        text = fh.read()
    out, keep = [], False
    for line in text.split("\n"):
        m = HEADING_RE.match(line)
        if m:
            keep = m.group(1).lower().startswith(name.lower())
            continue
        if keep:
            out.append(line)
    return "\n".join(out)


def required_sections() -> list[str]:
    """The section names a task file must carry — read from the workflow that requires them."""
    return [m.lower() for m in
            CONTRACT_ITEM_RE.findall(workflow_section("Required Task File Sections"))]


def node_fields() -> list[str]:
    """The leaf record's field names — read from the workflow's `Node Rules` block."""
    seen, out = set(), []
    for m in NODE_FIELD_RE.findall(workflow_section("Node Rules")):
        if m not in seen:
            seen.add(m)
            out.append(m)
    return out


def registry_record() -> dict:
    with open(os.path.join(ROOT, REGISTRY), encoding="utf-8") as fh:
        reg = json.load(fh)
    for rec in reg["surfaces"]:
        if rec.get("path") == SURFACE:
            return rec
    raise SystemExit(
        f"task-part-pressure: FLOOR: {REGISTRY} declares no record for {SURFACE} — "
        "the registry reader is broken, not the repository"
    )


# ------------------------------------------------------------------------------ the parts


def parts(selector: dict) -> list[str]:
    """The collection's members, by the registry's own part selector."""
    exclude = set(selector.get("exclude", []))
    pattern = re.compile(selector["glob"].replace(".", r"\.").replace("*", "[^/]*"))
    return sorted(p for p in sh("git", "ls-files", SURFACE).splitlines()
                  if pattern.fullmatch(p) and p not in exclude)


def dissect(path: str, field_re: re.Pattern) -> dict:
    """One part, measured: per-section bytes, the widest line and where it lives.

    Byte-exact and streaming — a 571 KB part costs the same as a 9 KB one, the property
    `.16a` established for `task_tree_digest.py` and the reason a size is never a blocker.
    """
    sections: dict[str, dict] = {}
    name = "(preamble)"
    total = evidence_field = 0
    worst = {"bytes": 0, "line": 0, "section": name}
    lineno = 0
    with open(os.path.join(ROOT, path), "rb") as fh:
        for raw in fh:
            lineno += 1
            width = len(raw.rstrip(b"\n").rstrip(b"\r"))
            total += len(raw)
            text = raw.decode("utf-8", "replace")
            m = HEADING_RE.match(text.rstrip("\n"))
            if m:
                name = m.group(1).lower()
            elif field_re.match(text):
                evidence_field += len(raw)
            sec = sections.setdefault(name, {"bytes": 0, "lines": 0, "max_line_bytes": 0})
            sec["bytes"] += len(raw)
            sec["lines"] += 1
            sec["max_line_bytes"] = max(sec["max_line_bytes"], width)
            if width > worst["bytes"]:
                worst = {"bytes": width, "line": lineno, "section": name}
    return {
        "path": path,
        "tree": os.path.basename(path)[:-3],
        "bytes": total,
        "lines": lineno,
        "sections": sections,
        "worst_line": worst,
        "evidence_field_bytes": evidence_field,
        "evidence_log_bytes": sum(v["bytes"] for k, v in sections.items()
                                  if k.startswith(EVIDENCE_SECTION)),
    }


PREAMBLE = "(preamble)"


def classify(measured: dict, required: list[str]) -> tuple[dict, dict, int]:
    """Split a part's sections into three classes the contract itself distinguishes.

    A heading is bucketed under the REQUIRED name it extends, not under its own literal
    text: `## Decisions (continued — .3)` is the Decisions section, and reporting it as a
    thirteenth row would say the contract has a section it does not have. The longest
    matching required name wins, so a prefix cannot capture a longer sibling's section.

    The preamble is the `# <TREE>: <title>` line every member opens with — structure the
    template mandates, so counting it as accretion would charge the contract's own shape to
    the class that measures what the contract never asked for.
    """
    req: dict[str, dict] = {}
    extra: dict[str, dict] = {}
    preamble = 0
    for name, sec in measured["sections"].items():
        if name == PREAMBLE:
            preamble += sec["bytes"]
            continue
        hits = [r for r in required if name.startswith(r)]
        if hits:
            key = max(hits, key=len)
            bucket = req.setdefault(key, {"bytes": 0, "lines": 0, "headings": 0})
            bucket["bytes"] += sec["bytes"]
            bucket["lines"] += sec["lines"]
            bucket["headings"] += 1
        else:
            extra[name] = sec
    return req, extra, preamble


# -------------------------------------------------------------------------------- the seal


def seal_state(path: str) -> dict:
    """Is this part sealed, and has anything written to it since?

    THE POINT OF THIS FUNCTION IS THAT THE ZERO IS EARNED. A sealed part's forward growth is
    zero because the rule forbids writing to it — which, left there, is a claim under the
    author's own hand and the self-authorizing check this repository refuses everywhere else.
    So the sealing commit is LOCATED IN HISTORY (`git log -S` on the declaration itself) and
    the commits touching the part after it are COUNTED. Zero is the assertion; a post-seal
    write is reported by name.

    HONEST LIMIT, stated here rather than found later: in the commit that performs a seal the
    count is 0 *by construction* — nothing has touched the file since a seal that is not yet
    committed, and `git log -S` cannot see the declaration at all, which this reports as
    `uncommitted`. So the leg is uninformative in exactly the commit that lands it. That is
    `.16b1`'s "reads 0 today, and that is the whole point tomorrow" in a second instrument,
    and it is why control row U8 DELETES the declaration outright and U9 fabricates a touch.
    """
    with open(os.path.join(ROOT, path), encoding="utf-8") as fh:
        sealed = bool(SEAL_RE.search(fh.read(4096)))
    if not sealed:
        return {"sealed": False, "seal_commit": None, "post_seal_touches": 0, "touching": []}
    intro = sh("git", "log", "--reverse", "--format=%H", "-S", SEAL_TOKEN, "--", path).split()
    if not intro:
        return {"sealed": True, "seal_commit": "uncommitted", "post_seal_touches": 0,
                "touching": []}
    after = [c for c in sh("git", "rev-list", f"{intro[0]}..HEAD", "--", path).split() if c]
    return {"sealed": True, "seal_commit": intro[0][:9], "post_seal_touches": len(after),
            "touching": [c[:9] for c in after]}


def rollover_policy(per_part: dict) -> dict:
    """The trigger, read from the registry that declares it — never a number typed here."""
    roll = per_part.get("rollover")
    if not isinstance(roll, dict):
        raise SystemExit(
            f"task-part-pressure: FLOOR: {REGISTRY} declares no per_part.rollover block for "
            f"{SURFACE} — the trigger this leg reports is undeclared, so there is nothing to "
            "measure against (LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.16b3a, decision 0062)"
        )
    if roll.get("axis") != "transactions":
        raise SystemExit(
            f"task-part-pressure: FLOOR: {SURFACE} declares rollover.axis "
            f"{roll.get('axis')!r}; this leg measures 'transactions' and cannot report a "
            "verdict on an axis it does not compute"
        )
    warn = roll.get("warning_transactions")
    roll_at = roll.get("rollover_required_transactions")
    if not isinstance(warn, (int, float)) or not isinstance(roll_at, (int, float)):
        raise SystemExit(
            f"task-part-pressure: FLOOR: {SURFACE} declares rollover thresholds "
            f"warning={warn!r} / rollover_required={roll_at!r}; both must be numbers"
        )
    if not roll_at >= 1:
        raise SystemExit(
            f"task-part-pressure: FLOOR: {SURFACE} declares "
            f"rollover_required_transactions={roll_at!r}. The rollover is itself a WRITE to "
            "the part it seals, so a threshold below one transaction disqualifies its own "
            "remedy — decision 0062 (a)"
        )
    if not warn > roll_at:
        raise SystemExit(
            f"task-part-pressure: FLOOR: {SURFACE} declares warning={warn!r} which is not "
            f"above rollover_required={roll_at!r}; the doctrine's warning must leave room for "
            "one ordinary update PLUS the rollover transaction"
        )
    return {"warning": warn, "rollover": roll_at,
            "operation": roll.get("operation", "(undeclared)")}


def verdict(row: dict, policy: dict) -> str:
    """One part's rollover verdict. `sealed` outranks every pressure label by construction."""
    if row["seal"]["sealed"]:
        return "sealed"
    if row["txns"] is None:
        return "never"
    if row["txns"] < policy["rollover"]:
        return "ROLLOVER"
    if row["txns"] < policy["warning"]:
        return "warning"
    return "ok"


# ---------------------------------------------------------------------------------- report


def _bar(share: float) -> str:
    return "#" * int(round(share * 24))


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--top", type=int, default=8, metavar="N",
                    help="how many parts to detail (default 8)")
    ap.add_argument("--ceiling", type=int, default=None, metavar="BYTES",
                    help="override the frozen per-part ceiling. A rung-R1 parameter sweep "
                         "(0047): moving it proves the headroom leg is live with no file "
                         "to mutate.")
    ap.add_argument("--target", type=int, default=None, metavar="BYTES",
                    help="override the per-part health target — the same rung-R1 sweep for "
                         "the anatomy and evidence legs.")
    ap.add_argument("--trigger", type=float, default=None, metavar="TXNS",
                    help="override the declared rollover trigger, in transactions. The "
                         "rung-R1 sweep for the ROLLOVER leg: moving it to 0 and to a large "
                         "number must reach both endpoints, which a leg returning a constant "
                         "cannot do.")
    ap.add_argument("--json", action="store_true", help="machine-readable output")
    args = ap.parse_args()

    rec = registry_record()
    per_part = rec["limits"]["per_part"]
    target = args.target if args.target is not None else per_part["health_target"]["bytes"]
    ceiling = args.ceiling if args.ceiling is not None else per_part["ceiling"]["bytes"]
    policy = rollover_policy(per_part)
    if args.trigger is not None:
        policy = {**policy, "rollover": args.trigger,
                  "warning": max(args.trigger + 1, policy["warning"])}

    required = required_sections()
    if not required:
        print(f"task-part-pressure: FLOOR: 0 required section name(s) parsed from "
              f"{WORKFLOW} — the contract extractor is broken, not the repository",
              file=sys.stderr)
        return 1
    fields = node_fields()
    if EVIDENCE_FIELD not in fields:
        print(f"task-part-pressure: FLOOR: {WORKFLOW} `Node Rules` declares no "
              f"`{EVIDENCE_FIELD}:` field (found: {', '.join(fields) or 'nothing'}) — the "
              "evidence floor is measured against a field name that no longer exists",
              file=sys.stderr)
        return 1
    if not any(s.startswith(EVIDENCE_SECTION) for s in required):
        print(f"task-part-pressure: FLOOR: {WORKFLOW} requires no `{EVIDENCE_SECTION}` "
              "section — the evidence floor is measured against a section name that no "
              "longer exists", file=sys.stderr)
        return 1
    field_re = re.compile(r"^ {2}" + re.escape(EVIDENCE_FIELD) + r":")

    paths = parts(rec["limits"]["part_selector"])
    if not paths:
        print(f"task-part-pressure: FLOOR: 0 members selected from {SURFACE} — the part "
              "selector is broken, not the repository", file=sys.stderr)
        return 1

    rows = [dissect(p, field_re) for p in paths]
    matched = [r for r in rows
               if sum(1 for s in r["sections"] if any(s.startswith(q) for q in required))
               >= len(required) // 2]
    if not matched:
        print(f"task-part-pressure: FLOOR: none of {len(rows)} part(s) matches half of the "
              f"{len(required)} required section names — the section matcher is broken, "
              "not the repository", file=sys.stderr)
        return 1

    for r in rows:
        prof = update_profile(r["path"])
        r["seal"] = seal_state(r["path"])
        # A SEALED part's FORWARD quantum is zero — the rule forbids writing to it — while its
        # MEASURED quantum is a fact about a past the seal has ended. Both are kept: the
        # measured one is what the trigger fired on, so dropping it would erase the reading
        # that justified the operation.
        r["measured_quantum"] = prof["p90"]
        r["quantum"] = 0 if r["seal"]["sealed"] else prof["p90"]
        r["median_update"] = prof["median"]
        r["updates"] = prof["growth_commits"]
        r["headroom"] = ceiling - r["bytes"]
        r["txns"] = (r["headroom"] / r["quantum"]) if r["quantum"] else None
        r["evidence"] = r["evidence_field_bytes"] + r["evidence_log_bytes"]
        r["verdict"] = verdict(r, policy)
    # Floored on the MEASURED quantum, never the forward one: a collection whose members were
    # all sealed would legitimately report every forward quantum as zero, and a floor that
    # fired there would call a fully contained collection a broken git walk.
    if not any(r["measured_quantum"] for r in rows):
        print(f"task-part-pressure: FLOOR: not one of {len(rows)} part(s) has a measured "
              "update quantum — the git walk is broken, not the repository", file=sys.stderr)
        return 1
    if not any(r["evidence"] for r in rows):
        print(f"task-part-pressure: FLOOR: 0 evidence bytes across {len(rows)} part(s) — "
              f"the `{EVIDENCE_FIELD}:` / `{EVIDENCE_SECTION}` extractor is broken, not the "
              "repository", file=sys.stderr)
        return 1

    aggregate = sum(r["bytes"] for r in rows)
    evidence_total = sum(r["evidence"] for r in rows)
    over = [r for r in rows if r["bytes"] > target]
    floored = [r for r in rows if r["evidence"] > target]
    by_section: dict[str, int] = {}
    accretion = preamble = 0
    accretion_headings: dict[str, int] = {}
    for r in rows:
        req, extra, pre = classify(r, required)
        for name, sec in req.items():
            by_section[name] = by_section.get(name, 0) + sec["bytes"]
        for name, sec in extra.items():
            accretion += sec["bytes"]
            accretion_headings[name] = accretion_headings.get(name, 0) + sec["bytes"]
        preamble += pre
    # The `0.0` fallback is load-bearing rather than defensive noise: `None < None` raises,
    # so a key of `(is_none, txns)` crashes the moment TWO parts have no transaction figure —
    # which one sealed part made reachable and a second one would have hit.
    ranked = sorted(rows, key=lambda r: (r["txns"] is None,
                                         r["txns"] if r["txns"] is not None else 0.0))

    if args.json:
        json.dump({
            "target_bytes": target, "ceiling_bytes": ceiling, "rollover_policy": policy,
            "parts_rollover_required": sum(1 for r in rows if r["verdict"] == "ROLLOVER"),
            "parts_sealed": sum(1 for r in rows if r["verdict"] == "sealed"),
            "sealed_parts_written_since_seal": sum(
                1 for r in rows if r["seal"]["sealed"] and r["seal"]["post_seal_touches"]),
            "required_sections": required, "aggregate_bytes": aggregate,
            "evidence_bytes": evidence_total, "accretion_bytes": accretion,
            "parts_over_target": len(over), "parts_evidence_over_target": len(floored),
            "preamble_bytes": preamble, "by_section": by_section,
            "accretion_headings": accretion_headings,
            "parts": [{k: v for k, v in r.items() if k != "sections"} for r in rows],
        }, sys.stdout, indent=2, sort_keys=True, default=str)
        print()
        return 0

    print(f"COLLECTION  {SURFACE}   {len(rows)} parts / {aggregate:,} B   "
          f"(target {target:,} B, frozen ceiling {ceiling:,} B — both read from {REGISTRY})")
    print()
    print(f"ANATOMY   by the {len(required)} section names {WORKFLOW} requires")
    for name, nbytes in sorted(by_section.items(), key=lambda kv: -kv[1]):
        print(f"  {name:<22}{nbytes:>11,} B{100 * nbytes / aggregate:>7.1f}%  "
              f"{_bar(nbytes / aggregate)}")
    print(f"  {'(title line)':<22}{preamble:>11,} B{100 * preamble / aggregate:>7.1f}%  "
          f"{_bar(preamble / aggregate)}")
    print(f"  {'(accretion)':<22}{accretion:>11,} B{100 * accretion / aggregate:>7.1f}%  "
          f"{_bar(accretion / aggregate)}   {len(accretion_headings)} heading(s) no "
          "contract names")
    for name, nbytes in sorted(accretion_headings.items(), key=lambda kv: -kv[1])[:3]:
        print(f"      {nbytes:>9,} B  ## {name[:56]}")
    widest = max(rows, key=lambda r: r["worst_line"]["bytes"])
    print(f"\n  widest content line   {widest['worst_line']['bytes']:,} B  "
          f"{widest['tree']}:{widest['worst_line']['line']}  "
          f"in `## {widest['worst_line']['section']}`")
    print("  — attributed to its section, which is the half a bare max-line figure drops.")

    print(f"\nEVIDENCE FLOOR   `{EVIDENCE_FIELD}:` fields + `## {EVIDENCE_SECTION}` — the leg "
          f"{'COMMIT.md'} step 2 and")
    print("                 DOCTRINE_ENFORCEMENT.md §6 make the sole live-doc evidence "
          "surface (0053).")
    print(f"  collection-wide  {evidence_total:>11,} B{100 * evidence_total / aggregate:>7.1f}% "
          "of the aggregate")
    print(f"  parts whose EVIDENCE ALONE exceeds the {target:,} B whole-file target: "
          f"{len(floored)} of {len(rows)}")
    print("  Those parts cannot reach the target by ANY operation this repository permits: "
          "the content")
    print("  is append-only layer B, and trimming the evidence leg is what .16/.16b/.16b3 "
          "each forbid.")

    print(f"\nHEADROOM   ordinary updates below the frozen ceiling  "
          f"(quantum = p90 growth per commit, this part's own)")
    print(f"  {'PART':<44}{'BYTES':>10}{'EVIDENCE':>10}{'QUANTUM':>9}"
          f"{'HEADROOM':>10}{'TXNS':>7}")
    for r in ranked[:args.top]:
        if r["seal"]["sealed"]:
            txn = " sealed"
        elif r["txns"] is None:
            txn = "  never"
        else:
            txn = f"{r['txns']:>7.1f}"
        print(f"  {r['tree'][:43]:<44}{r['bytes']:>10,}{r['evidence']:>10,}"
              f"{r['quantum']:>9,}{r['headroom']:>10,}{txn}")
    print(f"\n  {len(over)} of {len(rows)} parts are over target; "
          f"{sum(1 for r in rows if r['verdict'] == 'ROLLOVER')} "
          "cannot absorb even one ordinary update below the ceiling.")
    print("  A part with no measured update reports `never` — it is not growing, whatever "
          "its size.")
    print("  Exit code is INSTRUMENT health, never the repository's compliance: a part out "
          "of headroom")
    print("  is a finding, printed at exit 0.")

    triggered = [r for r in rows if r["verdict"] == "ROLLOVER"]
    warned = [r for r in rows if r["verdict"] == "warning"]
    sealed = [r for r in rows if r["verdict"] == "sealed"]
    print(f"\nROLLOVER   trigger read from {REGISTRY}: rollover-required below "
          f"{policy['rollover']:g} transaction(s), warning below {policy['warning']:g}; "
          f"operation `{policy['operation']}`")
    print("  Both thresholds are the doctrine's own sentences in the unit that makes them "
          "decidable, and")
    print("  the trigger cannot be 0: the rollover is ITSELF a write to the part it seals "
          "(0062 (a)).")
    print(f"  rollover-required  {len(triggered)}   warning  {len(warned)}   "
          f"sealed  {len(sealed)}   of {len(rows)} parts")
    for r in triggered + warned:
        print(f"    {r['verdict']:<9}{r['tree'][:43]:<44}{r['txns']:>5.1f} txns  "
              f"(headroom {r['headroom']:,} B / quantum {r['quantum']:,} B)")
    for r in sealed:
        s = r["seal"]
        print(f"    sealed   {r['tree'][:43]:<44}at {s['seal_commit']}, "
              f"post-seal writes {s['post_seal_touches']}"
              + (f" — {' '.join(s['touching'][:4])}" if s["touching"] else ""))
    breached = [r for r in sealed if r["seal"]["post_seal_touches"]]
    if breached:
        print(f"  BREACH: {len(breached)} sealed part(s) have been WRITTEN TO since their "
              "seal — the doctrine's")
        print("  'a mutable sealed/frozen unit' fail item. REPORTED here, never failed: this "
              "exit code is")
        print("  instrument health, and the checker that fails on it is .6b/.7's.")
    else:
        print("  No sealed part has been written to since its seal. THAT ZERO IS EARNED FROM "
              "GIT — the")
        print("  sealing commit is located with `git log -S` and later commits touching the "
              "part are")
        print("  counted — but it is 0 BY CONSTRUCTION in the commit that performs a seal, "
              "which reads")
        print("  `uncommitted` above. Control row U8 DELETES the declaration and U9 "
              "fabricates a write.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
