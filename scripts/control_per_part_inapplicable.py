#!/usr/bin/env python3
"""Can the FOURTH `per_part.status` fire — and is admitting it load-bearing rather than a
widening that quietly forgave everything?

`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.3b3a`, executing decision
[`0093`](../docs/decisions/0093-a-part-is-the-unit-the-surfaces-own-readers-already-cite-it-by.md).
`live_doc_inventory.py --authority` accepted `per_part.status` in `declared` / `derived` /
`pending` only. `0093` (a) ruled `knowledge-map/templates/FACT_TEMPLATE.md`'s part unit
`inapplicable` — it declares no `##` section at all, so a per-part limit has no subject — and
`-4.3b3a` records that verdict IN the registry rather than only in a task file. That needs a
fourth admitted status, and a status admitted with no obligations attached is an exemption
wearing a classification.

**AN ADMITTED VALUE IS WHERE A CHECK BECOMES DECORATIVE**, so the rows are built around that:

* `M1`/`M2`/`M3` — THE ANTI-VACUITY TRIO, and the rows to read. `M1` sweeps the admitted set
  back to the pre-`-4.3b3a` triple and requires the LIVE `inapplicable` record to BREACH;
  `M2` requires the landed four-tuple to be silent on the same record; `M3` requires every
  OTHER live record's verdict to be unchanged by that sweep, so the addition is shown to have
  moved exactly the verdicts it was added for. Every other row here passes for a predicate
  narrowed to a constant `[]`.
* `A1`–`A9` — the obligations the fourth status carries. Missing `reason`, missing
  `authority`, both missing, a whitespace-only `reason`, and the two halves of the
  CONTRADICTION (a verdict of *no part* declared beside a `part_selector` or a
  `health_target` — the surface cannot have no part and an arithmetic bound on it). `A8` is
  the fifth-status row: an unknown value is still refused, and the message enumerates the
  four. `A4` is the one that must stay SILENT.
* `B1`–`B6` — ISOLATION. The other three statuses keep their own obligations and reach them
  independently, so the four branches are not one predicate wearing four names.
* `C1`/`C2` — THE CALL SITE, which the rows above structurally cannot see. `DOCTRINE_ENFORCEMENT.md`
  §9's *delete the subject* applied to the WIRING: a constructed registry with the live
  record's `reason` removed is handed to the REAL `--authority` through `LIVE_DOC_REGISTRY`,
  and the mode must exit 1 naming that field, while the unmodified copy through the same
  path exits 0. Without the pair, a `per_part_status_breaches` nobody calls would pass every
  row above.
* `L1`/`L2` — the LIVE records this leaf mints, read from the registry rather than described.

RUNG R1 THROUGHOUT (`0047`): every case is a constructed dict or a swept parameter, and the
two call-site rows write their fixture under `.cache/scratch/` — a gitignored, repo-relative
path on the repository volume (`0031` §1). No tracked file is edited, so `exit 9` — *the
mutation never landed* — cannot occur, and `T1` proves the tree byte-identical either side.
No live number is pinned as a literal: the population rows PRINT what they measure.

Exit codes are discriminated as `TOOLBOX.md` §6 requires: `0` every row passed, `1` a row
failed, `2` the control itself is broken or a floor tripped.

Deterministic: no clock, no randomness, no network. Paths are repository-root-relative.
"""

from __future__ import annotations

import json
import os
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import live_doc_inventory as L  # noqa: E402  (path set above; reused, never forked)

# `.16b2`'s admitted set — everything `--authority` took before this leaf. A swept
# PARAMETER, not a rebind, so there is nothing to restore and nothing to mis-apply.
PRE_4_3B3A = ("declared", "derived", "pending")

SCRATCH = os.path.join(ROOT, ".cache", "scratch")
TARGET = {"lines": 26, "bytes": 2048, "max_line_bytes": 384}
SELECTOR = {"kind": "sections", "file": "README.md", "heading_level": 2}


def breaches(pp: dict, lim: dict | None = None, owners=frozenset(), admitted=None):
    """The predicate under test, over one constructed declaration."""
    return L.per_part_status_breaches("<fixture>", pp, lim if lim is not None else {},
                                      owners, 1, admitted)


def named(msgs, needle: str) -> bool:
    return any(needle in m for m in msgs)


def run_authority(registry_path: str) -> tuple[int, str]:
    env = dict(os.environ, LIVE_DOC_REGISTRY=os.path.relpath(registry_path, ROOT))
    proc = subprocess.run([sys.executable, "scripts/live_doc_inventory.py", "--authority"],
                          cwd=ROOT, env=env, capture_output=True, text=True, check=False)
    return proc.returncode, proc.stderr


def main() -> int:  # noqa: PLR0915 — one row per assertion, deliberately flat
    rows: list[tuple[str, bool, str]] = []

    def row(rid: str, ok: bool, desc: str) -> None:
        rows.append((rid, ok, desc))

    before = subprocess.run(["git", "-C", ROOT, "status", "--porcelain"],
                            capture_output=True, text=True, check=True).stdout

    # ---------------------------------------------------------------- the live subject
    try:
        with open(os.path.join(ROOT, L.REGISTRY), encoding="utf-8") as fh:
            reg = json.load(fh)
        owners, task_files = L.task_leaf_ids()
    except (OSError, SystemExit, json.JSONDecodeError) as exc:
        print(f"control_per_part_inapplicable: BROKEN: the live registry did not resolve "
              f"({exc})", file=sys.stderr)
        return 2
    mr = [r for r in reg.get("surfaces", [])
          if r.get("lifecycle") == L.MAINTAINED_REFERENCE]
    if not mr:
        print("control_per_part_inapplicable: FLOOR: 0 maintained_reference records — the "
              "registry read is broken, not the repository", file=sys.stderr)
        return 2
    tally: dict[str, int] = {}
    for r in mr:
        st = ((r.get("limits") or {}).get("per_part") or {}).get("status")
        tally[str(st)] = tally.get(str(st), 0) + 1
    missing = [s for s in L.PER_PART_STATUSES if not tally.get(s)]
    if missing:
        print(f"control_per_part_inapplicable: FLOOR: no live record declares "
              f"{', '.join(missing)} — the sweep rows would have no subject and the "
              f"live tally is {tally}", file=sys.stderr)
        return 2
    live_inapplicable = [r for r in mr
                         if r["limits"]["per_part"].get("status") == "inapplicable"]

    # S0 — THE SATURATED-INSTRUMENT TRAP (`TOOLBOX.md` §7): read the live verdict FIRST.
    live_bad = {r["path"]: L.per_part_status_breaches(
        r["path"], r["limits"].get("per_part", {}), r["limits"], owners, task_files)
        for r in mr}
    row("S0", not any(live_bad.values()),
        f"the LIVE registry is silent on all {len(mr)} maintained_reference record(s) "
        f"before any fixture is read — statuses {tally}, resolved against {task_files} "
        "task file(s)")

    # ---------------------------------------------------------------- M — anti-vacuity
    swept = {r["path"]: L.per_part_status_breaches(
        r["path"], r["limits"].get("per_part", {}), r["limits"], owners, task_files,
        PRE_4_3B3A) for r in mr}
    flipped = [p for p in live_bad if swept[p] and not live_bad[p]]
    row("M1", all(swept[r["path"]] for r in live_inapplicable),
        f"swept back to `.16b2`'s admitted triple, all {len(live_inapplicable)} live "
        "`inapplicable` record(s) BREACH — the fourth status is load-bearing, not inert")
    row("M2", not any(live_bad[r["path"]] for r in live_inapplicable),
        "…and with the landed four-tuple the same record(s) are SILENT, which is the half a "
        "widening that forgave everything would also pass")
    row("M3", sorted(flipped) == sorted(r["path"] for r in live_inapplicable),
        f"the sweep moves EXACTLY the {len(live_inapplicable)} `inapplicable` record(s) and "
        f"no other — {len(mr) - len(flipped)} verdict(s) unchanged, so the addition is not a "
        "general loosening")

    # ---------------------------------------------------------------- A — the obligations
    complete = {"status": "inapplicable", "authority": "SOME-TREE.1, 2026-01-01",
                "reason": "the surface declares no `##` section, so a part has no subject"}
    row("A1", named(breaches({k: v for k, v in complete.items() if k != "reason"}),
                    "names no reason"),
        "an `inapplicable` verdict with no REASON fires — a status is not a statement")
    row("A2", named(breaches({k: v for k, v in complete.items() if k != "authority"}),
                    "names no authority"),
        "…and one with no AUTHORITY fires — the same rule `.4b2a` applies to a fixed "
        "aggregate target, and the three `_reason` fields `class_limits` already carries")
    row("A3", len(breaches({"status": "inapplicable"})) == 2,
        "a BARE `inapplicable` fires on BOTH fields at once, so neither obligation is "
        "shadowed by the other")
    row("A4", breaches(complete) == [],
        "a COMPLETE verdict is SILENT — the row without which every other row here passes "
        "for a predicate that fires on everything")
    row("A5", named(breaches({**complete, "reason": "   "}), "names no reason"),
        "a whitespace-only `reason` fires: an empty string is an omission that reads as a "
        "declaration")
    row("A6", named(breaches(complete, {"part_selector": SELECTOR}), "both halves"),
        "`inapplicable` beside a PART_SELECTOR fires — the verdict says the surface has no "
        "part and the selector says which parts it has")
    row("A7", named(breaches({**complete, "health_target": TARGET}), "both halves"),
        "…and beside a HEALTH_TARGET too, which is the half that would otherwise arrive "
        "through the block rather than through the record")
    row("A8", named(breaches({**complete, "status": "waived"}), "'inapplicable'")
        and named(breaches({**complete, "status": "waived"}), "'pending'"),
        "an unknown FIFTH status is still REFUSED, and the message enumerates the four "
        "admitted values rather than naming three of them")
    row("A9", named(breaches({"authority": "x", "reason": "y"}), "declares per_part.status"),
        "a record with NO status at all fires — absence is not one of the four")

    # ---------------------------------------------------------------- B — isolation
    live_owner = sorted(owners)[0]
    row("B1", named(breaches({"status": "derived", "health_target": TARGET}),
                    "carries no part_selector"),
        "`derived` still fires with no part_selector — the selector is what puts a record "
        "in `--partitions`' scope")
    row("B2", breaches({"status": "derived", "health_target": TARGET},
                       {"part_selector": SELECTOR}) == [],
        "…and is silent when both halves are there")
    row("B3", named(breaches({"status": "pending", "owner": "NO-SUCH-TREE.999"},
                             owners=owners), "resolves against no node"),
        "`pending` still fires on an owner that resolves against no task-tree node")
    row("B4", breaches({"status": "pending", "owner": live_owner}, owners=owners) == [],
        f"…and is silent on a live one ({live_owner})")
    row("B5", named(breaches({"status": "declared"}), "names no reused doctrine"),
        "`declared` still fires when it names no reused doctrine — this class reuses gates, "
        "it does not re-implement them")
    row("B6", breaches({"status": "declared",
                        "reuses_doctrines": ["BOOK-LINK-TARGETS"]}) == [],
        "…and is silent when it names one")

    # ---------------------------------------------------------------- C — the CALL SITE
    os.makedirs(SCRATCH, exist_ok=True)
    intact = os.path.join(SCRATCH, "control_per_part_inapplicable_intact.json")
    broken = os.path.join(SCRATCH, "control_per_part_inapplicable_no_reason.json")
    with open(intact, "w", encoding="utf-8") as fh:
        json.dump(reg, fh, indent=2, ensure_ascii=False)
    stripped = json.loads(json.dumps(reg))
    victim = live_inapplicable[0]["path"]
    for rec in stripped["surfaces"]:
        if rec["path"] == victim:
            rec["limits"]["per_part"].pop("reason", None)
    with open(broken, "w", encoding="utf-8") as fh:
        json.dump(stripped, fh, indent=2, ensure_ascii=False)

    rc_ok, _err_ok = run_authority(intact)
    rc_bad, err_bad = run_authority(broken)
    if rc_ok not in (0, 1) or rc_bad not in (0, 1):
        print(f"control_per_part_inapplicable: BROKEN: `--authority` exited {rc_ok} / "
              f"{rc_bad} through LIVE_DOC_REGISTRY — a crash is not a verdict "
              f"(TOOLBOX.md §6)", file=sys.stderr)
        return 2
    row("C1", rc_bad == 1 and "names no reason" in err_bad,
        f"the REAL `--authority` mode exits 1 and names the field when {victim}'s `reason` "
        "is deleted — the predicate is WIRED IN, which no direct call above can show")
    row("C2", rc_ok == 0,
        "…and exits 0 on the unmodified copy through the same override, so `C1`'s fire is "
        "attributable to the deletion and not to reading a registry from elsewhere")

    # ---------------------------------------------------------------- L — the live records
    ft = next((r for r in live_inapplicable
               if r["path"].endswith("FACT_TEMPLATE.md")), None)
    row("L1", ft is not None
        and str(ft["limits"]["per_part"].get("reason", "")).strip() != ""
        and str(ft["limits"]["per_part"].get("authority", "")).strip() != ""
        and not ft["limits"].get("part_selector"),
        "the live `FACT_TEMPLATE.md` record carries the verdict `0093` ruled, with an "
        "authority, a reason, and no arithmetic beside it")
    rp = next((r for r in mr if r["path"] == "README_POLICY.md"), None)
    pp = ((rp or {}).get("limits") or {}).get("per_part") or {}
    row("L2", pp.get("status") == "derived"
        and bool((rp or {}).get("limits", {}).get("part_selector"))
        and (pp.get("health_target") or {}).get("bytes") == TARGET["bytes"],
        "the live `README_POLICY.md` record is the OTHER branch this leaf mints — `derived`, "
        f"in `--partitions`' scope, target {TARGET['bytes']} B — so the two shapes are "
        "proved side by side rather than one at a time")

    after = subprocess.run(["git", "-C", ROOT, "status", "--porcelain"],
                           capture_output=True, text=True, check=True).stdout
    row("T1", before == after,
        "the working tree is byte-identical either side (constructed dicts, a swept "
        "parameter, and two fixtures under `.cache/scratch/`)")

    failed = 0
    for rid, ok, desc in rows:
        print(f"  {rid:<4} {'PASS' if ok else 'FAIL'}  {desc}")
        failed += 0 if ok else 1
    print(f"control_per_part_inapplicable: {len(rows) - failed} passed, {failed} failed")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
