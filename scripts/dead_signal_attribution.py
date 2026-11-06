#!/usr/bin/env python3
"""Attribute Verilator's `Signal is not used` to the EMITTED FORM that drops the reference.

`UNUSED-BITS-OF-SIGNAL.3`. `.1` measured that **71.7 %** of `UNUSEDSIGNAL` warnings are
signals the emitted text reads **nowhere** — the dominant class, and the one no width
rewrite addresses — while ANVIL's own Rule-18 audit logs `orphans=0` for the very same
module. Two predicates over one artifact disagree, and nothing in the repository had ever
compared them. This instrument is that comparison, and the attribution `.3` owes.

THE TWO PREDICATES ARE NOT THE SAME QUESTION, WHICH IS WHY BOTH CAN BE RIGHT.
`count_orphan_gates` (`src/gen/module.rs`) asks *"does any gate list this node as an
operand?"* over the **IR operand graph**. Verilator asks *"does the emitted text read this
signal?"* over the **emitted text**. They diverge wherever an emitter resolves a gate at
emit time and stops naming operands it no longer needs: the operand edge survives in the
IR, so the node is `used`, while its wire is declared, driven, and read by nobody.

WHAT MAKES THE ATTRIBUTION TRUSTWORTHY IS THAT THE IR AND THE ARTIFACT COME FROM ONE
SOURCE. Both are pulled from a single `anvil-mcp` session per seed: `analyze
query=node_drivers` yields the IR graph, and `resources/read anvil://artifact/<run_id>/sv`
yields the very SystemVerilog that IR describes. Nothing is generated twice and there is no
"did the corpus match the IR?" assumption to be wrong about.

AND THE NODE-TO-NAME JOIN IS VERIFIED, NEVER ASSUMED. The emitter names a gate
`<kind>_<per-kind counter>` walking nodes in id order (`build_names`, `src/emit/sv.rs`), so
emitted declaration order and IR node order coincide — a property this instrument
**re-derives on every file** rather than trusting: it pairs the two sequences positionally
and requires, for every pair, that the declared name's kind prefix matches the IR op and
that the declared width equals the IR width. Any mismatch is a floor (exit 2), because a
misaligned join would attribute every warning to the wrong gate while looking perfectly
tidy.

THE JOIN CANNOT BE A NAME REPLAY, AND THE REASON IS A REAL ASYMMETRY BETWEEN TWO SHIPPED
SURFACES. `analyze`'s `gate_op_str` collapses `GateOp::ForFold { kind, .. }` to `"for_fold"`
while the emitter mints `for_fold_xor` / `for_fold_or` / `for_fold_and` / `for_fold_add`, so
a name minted from the analysis op alone is wrong for exactly that family and right for
every other — the silent failure a positional-and-verified join does not have.

Deterministic for a fixed seed set: seeded generation, a deterministic linter, sorted
output, no clock and no network. Reads the repository and writes only under
`.cache/scratch/` (decision `0031`). Requires `verilator` on PATH and builds `anvil-mcp`.

NOT A GATE. It is absent from `scripts/check_doctrines.sh` and its exit code is instrument
health: `0` an attribution was produced, `2` a floor tripped or it could not run.
"""

from __future__ import annotations

import argparse
import json
import os
import re
import shutil
import subprocess
import sys
from collections import defaultdict

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "scripts"))

# ONE READ PREDICATE, NOT TWO. `unused_bits_census.py` already owns what *"the emitted text
# reads this signal"* means and publishes `.1`'s figures from it; a second parser here would
# be free to drift from the numbers this instrument is attributing
# (`feedback_full_factorization`).
import unused_bits_census as census  # noqa: E402

SCRATCH = os.path.join(ROOT, ".cache", "scratch", "dead_signal_attribution")
MCP_BIN = os.path.join(ROOT, "target", "debug", "anvil-mcp")

EXIT_OK = 0
EXIT_FLOOR = 2

# The structured gates `render_static_structured_gate` (`src/emit/sv.rs`) may resolve at
# emit time, keyed by the analysis op name. Each takes its decision from operand 0 — the
# `CaseMux`/`CasezMux` selector, the `ForFold` source — and emits only the surviving arm or
# a literal, naming no other operand.
STATIC_FOLD_OPS = {"case_mux", "casez_mux", "for_fold"}

_last_floor: dict[str, str] = {}


def die(message: str, **fields: str) -> None:
    _last_floor.clear()
    _last_floor.update(fields)
    sys.stderr.write(f"dead-signal-attribution: FLOOR: {message}\n")
    sys.exit(EXIT_FLOOR)


# ---------------------------------------------------------------------------
# The MCP session — one process, every seed, both surfaces.
# ---------------------------------------------------------------------------


KNOB = "dynamic_decision_operand_prob"
SLICE_KNOB = "slice_read_source_prob"


def derive_knob_config(prob: float | None, slice_prob: float | None = None) -> dict:
    """The full `Config` for the knob arguments, **derived through the binary**.

    `anvil --dump-config` is the authority on what a `Config` contains, so the config is
    read out of it rather than hand-written — the rule `scripts/hunt_sweep.py` records,
    and for the reason it records: a hand-built config that names a key wrong emits output
    byte-identical to the default and reports success, so the sweep would silently measure
    the control under the treated label.

    **Floored on the value, not on the exit code.** The derived config must actually carry
    the knob at `prob`; a rename, a typo or a clamp that silently dropped it is a hard
    failure here rather than a number published from an untreated corpus.
    """
    binary = os.path.join(ROOT, "target", "release", "anvil")
    if not os.path.isfile(binary):
        build = subprocess.run(["cargo", "build", "--quiet", "--release", "--bin", "anvil"],
                               cwd=ROOT, capture_output=True, text=True)
        if build.returncode != 0:
            die(f"cargo build --release --bin anvil failed:\n{build.stderr[-2000:]}")
    requested = {name: value for name, value in ((KNOB, prob), (SLICE_KNOB, slice_prob))
                 if value is not None}
    flags = [arg for name, value in requested.items()
             for arg in (f"--{name.replace('_', '-')}", str(value))]
    proc = subprocess.run(
        [binary, "--seed", "0", "--dump-config", *flags],
        cwd=ROOT, capture_output=True, text=True,
    )
    if proc.returncode != 0:
        die(f"anvil --dump-config exited {proc.returncode}: {proc.stderr[-1000:]}")
    try:
        cfg = json.loads(proc.stdout)
    except json.JSONDecodeError as exc:
        die(f"--dump-config did not return JSON: {exc}")
    for name, value in requested.items():
        if name not in cfg:
            die(f"the derived config has no `{name}` key — the knob has been renamed, and "
                "measuring the default under a treated label is exactly what this floor exists "
                "to prevent")
        if abs(float(cfg[name]) - value) > 1e-12:
            die(f"the derived config carries {name} = {cfg[name]}, not the requested {value}; "
                "the corpus would be untreated and the number would be the control's")
    return cfg


def _analyze_args(seed: int, config: dict | None) -> dict:
    """The `analyze` arguments for one seed, with the knob config when there is one.

    `config` is `None` for the default-knob corpus, and the request is then byte-for-byte
    what it has always been — which is what lets a re-run reproduce `0120`'s published
    figures rather than merely resemble them.
    """
    out: dict = {"seed": seed, "query": "node_drivers"}
    if config is not None:
        out["config"] = config
    return out


def mcp_session(seeds: list[int], config: dict | None = None) -> list[dict]:
    """One `anvil-mcp` run: per seed, the `node_drivers` analysis and its own `.sv`.

    The artifact is read back through the resource the analysis itself advertises, so the
    text this instrument lints is the text the IR describes — by construction rather than
    by a matching `(seed, knobs)` argument made twice. `config`, when given, rides on the
    *same* request, so that property survives the knob axis unchanged.
    """
    requests: list[str] = [json.dumps({"jsonrpc": "2.0", "id": 0, "method": "initialize", "params": {}})]
    for i, seed in enumerate(seeds):
        requests.append(json.dumps({
            "jsonrpc": "2.0", "id": 1000 + i, "method": "tools/call",
            "params": {"name": "analyze", "arguments": _analyze_args(seed, config)},
        }))
    proc = subprocess.run(
        [MCP_BIN], input="\n".join(requests) + "\n",
        capture_output=True, text=True, cwd=ROOT,
    )
    if proc.returncode != 0:
        die(f"anvil-mcp exited {proc.returncode}: {proc.stderr[-2000:]}")
    analyses = _decode(proc.stdout, seeds, "analyze")

    # A second pass for the artifacts: the resource uri is only known once the analysis has
    # named its run_id, and the cache lives in the server process, so both passes share one
    # session.
    requests = [json.dumps({"jsonrpc": "2.0", "id": 0, "method": "initialize", "params": {}})]
    for i, seed in enumerate(seeds):
        requests.append(json.dumps({
            "jsonrpc": "2.0", "id": 1000 + i, "method": "tools/call",
            "params": {"name": "analyze", "arguments": _analyze_args(seed, config)},
        }))
    for i, doc in enumerate(analyses):
        requests.append(json.dumps({
            "jsonrpc": "2.0", "id": 2000 + i, "method": "resources/read",
            "params": {"uri": f"anvil://artifact/{doc['request']['run_id']}/sv"},
        }))
    proc = subprocess.run(
        [MCP_BIN], input="\n".join(requests) + "\n",
        capture_output=True, text=True, cwd=ROOT,
    )
    if proc.returncode != 0:
        die(f"anvil-mcp exited {proc.returncode} on the artifact pass: {proc.stderr[-2000:]}")
    svs = _decode_resources(proc.stdout, len(seeds))

    out = []
    for seed, doc, sv in zip(seeds, analyses, svs):
        # THE SIZE HINT IS AN INDEPENDENT WITNESS THAT THE RESOURCE IS THIS ANALYSIS'S
        # ARTIFACT: the descriptor's `bytes` is measured off the emitter inside the same
        # request that built the IR, so a mismatch means the two came from different runs.
        hint = doc["artifact"]["sv"].get("bytes")
        if hint is not None and hint != len(sv):
            die(f"seed {seed}: the analysis advertises {hint} bytes of SV and the resource "
                f"returned {len(sv)} — the IR and the text are not the same artifact")
        out.append({"seed": seed, "doc": doc, "sv": sv, "top": doc["artifact"]["top"]})
    return out


def _decode(stdout: str, seeds: list[int], what: str) -> list[dict]:
    by_id: dict[int, dict] = {}
    for line in stdout.split("\n"):
        if not line.strip():
            continue
        msg = json.loads(line)
        if "error" in msg:
            die(f"anvil-mcp {what} error: {msg['error']}")
        by_id[msg["id"]] = msg
    docs = []
    for i, seed in enumerate(seeds):
        msg = by_id.get(1000 + i)
        if msg is None:
            die(f"anvil-mcp returned no {what} response for seed {seed}")
        docs.append(json.loads(msg["result"]["content"][0]["text"]))
    return docs


def _decode_resources(stdout: str, count: int) -> list[str]:
    by_id: dict[int, dict] = {}
    for line in stdout.split("\n"):
        if not line.strip():
            continue
        msg = json.loads(line)
        if "error" in msg:
            die(f"anvil-mcp resource error: {msg['error']}")
        by_id[msg["id"]] = msg
    out = []
    for i in range(count):
        msg = by_id.get(2000 + i)
        if msg is None:
            die(f"anvil-mcp returned no artifact resource for index {i}")
        out.append(msg["result"]["contents"][0]["text"])
    return out


# ---------------------------------------------------------------------------
# The node <-> emitted-name join, verified per file.
# ---------------------------------------------------------------------------


def declared_gate_names(sv_text: str, ops: set[str]) -> list[str]:
    """Every gate wire declaration, in file order, first occurrence only."""
    text = census.strip_comments(sv_text)
    names: list[str] = []
    seen: set[str] = set()
    for line in text.split("\n"):
        if line.strip().startswith("assign"):
            continue
        match = census.DECL.match(line)
        if match is None:
            continue
        name = match.group(4)
        if name is None or name in census.SV_KEYWORDS or name in seen:
            continue
        if not any(name.startswith(op + "_") for op in ops):
            continue
        seen.add(name)
        names.append(name)
    return names


def join_nodes_to_names(nodes: list[dict], sv_text: str, parse, label: str) -> dict[int, str]:
    """Pair IR gate nodes (node order) with emitted gate declarations (file order).

    THE PAIRING IS THE CHEAP PART AND THE VERIFICATION IS THE POINT. Every pair must agree
    on the op — the declared name's kind prefix, with the `for_fold` family matched on its
    stem because `analyze` reports the base op and the emitter mints the sub-kind — and on
    the width. A single disagreement means the sequences are not the same sequence, and
    every attribution downstream would be confidently wrong, so it is a floor.
    """
    ops = {row["op"] for row in nodes if row["kind"] == "gate"}
    ir_gates = [row for row in nodes if row["kind"] == "gate"]
    names = declared_gate_names(sv_text, ops)
    if len(names) != len(ir_gates):
        die(f"{label}: {len(ir_gates)} IR gate nodes against {len(names)} emitted gate "
            f"declarations — the join has no basis", reason="count")
    join: dict[int, str] = {}
    for name, row in zip(names, ir_gates):
        op = row["op"]
        stem = name.rsplit("_", 1)[0]
        if stem != op and not (op == "for_fold" and stem.startswith("for_fold_")):
            die(f"{label}: node {row['node']} is op `{op}` but the declaration paired with "
                f"it is `{name}` — declaration order is not node order", reason="op")
        declared = parse.decls.get(name)
        if declared is None:
            die(f"{label}: `{name}` was collected as a declaration but the shared parse "
                f"does not hold it — the two readers of this file disagree", reason="parse")
        if declared[1] != row["width"]:
            die(f"{label}: node {row['node']} (`{name}`) is width {row['width']} in the IR "
                f"and {declared[1]} in the declaration", reason="width")
        join[row["node"]] = name
    return join


# ---------------------------------------------------------------------------
# Attribution
# ---------------------------------------------------------------------------


def readers_of(nodes: list[dict]) -> dict[int, list[tuple[int, int]]]:
    """Transpose the operand edges: node -> [(reader node, operand position)]."""
    readers: dict[int, list[tuple[int, int]]] = defaultdict(list)
    for row in nodes:
        for position, driver in enumerate(row.get("drivers", [])):
            readers[driver["node"]].append((row["node"], position))
    return readers


def non_gate_class(name: str, parse, leaf_kinds: set[str]) -> str:
    """Which non-gate emitted form a warned signal is, from the emitter's own minters.

    The prefix vocabulary is `unused_bits_census.derive_signal_kinds`' — read out of
    `src/emit/sv.rs` on every run rather than copied here, so a new leaf form cannot be
    silently attributed to nothing (`0033`).
    """
    direction = parse.decls.get(name, (0, 0, "net"))[2]
    if direction == "input":
        return "input port (bits unread inside the module)"
    kind = census.kind_of(name, leaf_kinds)
    if kind is None:
        die(f"warned non-gate signal `{name}` matches no name minter derived from "
            f"src/emit/sv.rs — the derivation is stale, so this class would be "
            f"under-counted silently. Derived: {sorted(leaf_kinds)}", reason="leaf_kind")
    return {
        "flop": "flop Q (a register nothing reads)",
        "memrd": "memory read data (nothing reads the read port)",
        "fsm": "FSM Moore output (nothing reads it)",
        "fsm_state": "FSM state register (nothing reads it)",
        "instout": "child-instance output port (nothing reads it)",
    }.get(kind, f"{kind} (leaf form)")


def flop_q_rows(nodes: list[dict], parse, label: str) -> list[dict]:
    """The `flop_q` rows, indexed by flop id: `flop_N` is the Nth in node order.

    `node_drivers` carries no flop id, so this join is positional, and it holds because a
    flop and its `Q` are allocated together and compaction preserves relative order. **It is
    verified per file rather than assumed**: every declared `flop_N` must exist and match its
    row's width, or the attribution stops, since a wrong join would name the wrong readers.
    """
    rows = [row for row in nodes if row.get("kind") == "flop_q"]
    declared = sorted(int(name[5:]) for name in parse.decls if re.fullmatch(r"flop_\d+", name))
    if declared != list(range(len(rows))):
        die(f"{label}: declared flops {declared} do not line up with {len(rows)} flop_q rows")
    for index, row in enumerate(rows):
        width = int(parse.decls[f"flop_{index}"][1])
        if width != row["width"]:
            die(f"{label}: flop_{index} is {width} bits but its flop_q row is {row['width']}")
    return rows


def is_static_fold(row: dict) -> bool:
    """Does `render_static_structured_gate` resolve this gate at emit time?

    Read straight off the emitter's own condition: a structured op whose decision operand
    (operand 0 — the `CaseMux`/`CasezMux` selector, the `ForFold` source) is a constant.
    """
    if row.get("op") not in STATIC_FOLD_OPS:
        return False
    drivers = row.get("drivers") or []
    return bool(drivers) and drivers[0]["kind"] == "constant"


def attribute_one(entry: dict, corpus_dir: str, leaf_kinds: set[str]) -> dict:
    seed, sv_text, top = entry["seed"], entry["sv"], entry["top"]
    label = f"seed {seed} ({top})"
    path = os.path.join(corpus_dir, f"{top}.sv")
    with open(path, "w", encoding="utf-8") as handle:
        handle.write(sv_text)

    nodes = entry["doc"]["analysis"]["node_drivers"]
    if [row["node"] for row in nodes] != list(range(len(nodes))):
        die(f"{label}: node_drivers is not a dense 0..n-1 sequence — the id join is unsafe")

    parse = census.ModuleParse(path)
    join = join_nodes_to_names(nodes, sv_text, parse, label)
    node_of = {name: node for node, name in join.items()}
    row_of = {row["node"]: row for row in nodes}
    readers = readers_of(nodes)

    v_dead, v_partial = census.verilator_unused(path)

    result = {
        "label": label,
        "seed": seed,
        "top": top,
        "nodes": len(nodes),
        "gates": len(join),
        "signals_declared": len(parse.decls),
        "warnings": len(v_dead) + len(v_partial),
        "dead": len(v_dead),
        "partial": len(v_partial),
        "structured_total": defaultdict(int),
        "structured_folded": defaultdict(int),
        "by_reader": defaultdict(int),
        "non_gate_dead": defaultdict(int),
        # GATE NODES NO OTHER NODE LISTS AS AN OPERAND, over the whole module rather than
        # over the warned signals. It is an **upper bound** on what `count_orphan_gates`
        # reports and never that number itself: `node_drivers` carries node-to-node operand
        # edges only, while `count_orphan_gates` also credits a flop `D`, an output drive
        # root and a child-instance input binding as consumers, none of which is a node.
        #
        # THE SUB-COUNT BESIDE IT IS WHAT MAKES THE BOUND USABLE. A gate with no node
        # reader is either consumed by one of those three non-node holders — in which case
        # the emitted text reads it — or it is a genuine orphan, in which case the text
        # reads it nowhere and verilator says so. So the members of this set that are ALSO
        # text-dead are exactly the candidate orphans, and a `0` there discharges the whole
        # set: every member is text-read, hence non-node-consumed, hence `used` under
        # `count_orphan_gates`. That is a derivation over the emitted graph rather than an
        # echo of the generator's own log line.
        "gates_without_node_reader": 0,
        "gates_without_node_reader_and_text_dead": 0,
        "dead_not_a_gate": 0,
        "flop_q_dead": 0,
        "flop_q_dead_all_readers_folded": 0,
        "dead_no_ir_reader": 0,
        "dead_all_readers_static_fold": 0,
        "dead_some_reader_not_static_fold": 0,
        "folded_emitted_as_assign": 0,
        "unfolded_emitted_as_assign": 0,
        "examples": [],
    }

    for row in nodes:
        if row["kind"] == "gate" and not readers.get(row["node"]):
            result["gates_without_node_reader"] += 1
            if join.get(row["node"]) in v_dead:
                result["gates_without_node_reader_and_text_dead"] += 1
        if row.get("op") in STATIC_FOLD_OPS:
            result["structured_total"][row["op"]] += 1
            if is_static_fold(row):
                result["structured_folded"][row["op"]] += 1
            # THE SECOND, INDEPENDENT LEG. The IR says a gate is statically resolved; the
            # text says so too, by carrying a plain `assign` where a live structured gate
            # carries an `always_comb` block. Two derivations from two surfaces, reported
            # side by side rather than one asserted.
            name = join.get(row["node"])
            if name is not None:
                inline = f"assign {name} = " in sv_text
                key = "folded_emitted_as_assign" if is_static_fold(row) else "unfolded_emitted_as_assign"
                result[key] += 1 if inline else 0

    for name in sorted(v_dead):
        node = node_of.get(name)
        if node is None:
            # NOT A GATE, SO `count_orphan_gates` NEVER HAD AN OPINION ABOUT IT — its
            # population is gate nodes only. These are a genuinely different emitted form
            # and are named rather than lumped: a register, a memory read port, an FSM
            # output, a child-instance output, or an input port whose bits go unread.
            result["dead_not_a_gate"] += 1
            result["non_gate_dead"][non_gate_class(name, parse, leaf_kinds)] += 1
            flop = re.fullmatch(r"flop_(\d+)", name)
            if flop:
                q_rows = flop_q_rows(nodes, parse, label)
                q_readers = readers.get(q_rows[int(flop.group(1))]["node"], [])
                result["flop_q_dead"] += 1
                result["flop_q_dead_all_readers_folded"] += bool(q_readers) and all(
                    is_static_fold(row_of[reader]) for reader, _ in q_readers)
            result["by_reader"]["(not a gate node — see the non-gate split)"] += 1
            continue
        consumers = readers.get(node, [])
        if not consumers:
            # WOULD CONTRADICT `orphans=0` RATHER THAN EXPLAIN IT, so it gets its own
            # bucket instead of being folded into the finding.
            result["dead_no_ir_reader"] += 1
            result["by_reader"]["(no IR reader at all)"] += 1
            continue
        all_static = True
        for reader_node, position in consumers:
            reader = row_of[reader_node]
            static = is_static_fold(reader)
            all_static = all_static and static
            op = reader.get("op", reader["kind"])
            result["by_reader"][f"{op} ({'static fold' if static else 'live'})"] += 1
        if all_static:
            result["dead_all_readers_static_fold"] += 1
        else:
            result["dead_some_reader_not_static_fold"] += 1
        if len(result["examples"]) < 4:
            reader_node, position = consumers[0]
            reader = row_of[reader_node]
            result["examples"].append({
                "signal": name,
                "read_by": join.get(reader_node, f"node:{reader_node}"),
                "reader_op": reader.get("op"),
                "operand_position": position,
                "selector_kind": (reader.get("drivers") or [{}])[0].get("kind"),
                "emitted_as": _emitted_line(sv_text, join.get(reader_node, "")),
            })

    for key in ("structured_total", "structured_folded", "by_reader"):
        result[key] = dict(result[key])
    return result


def _emitted_line(sv_text: str, name: str) -> str:
    if not name:
        return ""
    needle = f"assign {name} = "
    index = sv_text.find(needle)
    if index < 0:
        return f"(always_comb block driving {name})"
    return sv_text[index : sv_text.find("\n", index)].strip()[:100]


# ---------------------------------------------------------------------------
# Report
# ---------------------------------------------------------------------------


def classify_empty_class(results: list[dict]) -> tuple[str, str]:
    """Decide whether a **zero** read-nowhere count is a floor or a result.

    Repaired at `UNUSED-BITS-OF-SIGNAL.4a3a`, by the measurement that made a
    legitimate zero reachable. This floor used to refuse **any** zero, on the sound
    reasoning that a broken harness reports one — and `dynamic_decision_operand_prob`
    at `1.0` then drove the class to a real `0` of 43,436 declared signals, which
    made the closing measurement unpublishable by the very instrument the leaf's
    acceptance names.

    **The discriminator is the denominator, never the numerator** — `.1`'s own rule,
    turned on the instrument that taught it. A broken harness cannot produce a corpus
    that has modules in it, declares signals, *and* carries verilator's own warnings:

    * no modules, or no declared signals ⇒ nothing was measured ⇒ **floor**;
    * warnings of **neither** class ⇒ a parse or invocation failure, because the
      partial-read class is untouched by any treatment this instrument knows about
      ⇒ **floor**;
    * warnings parsed, none of them read-nowhere ⇒ the class really is empty ⇒ a
      **result**, printed as one.

    Returns `(verdict, message)` where verdict is `floor`, `empty-but-live` or `ok`.
    """
    modules = len(results)
    signals = sum(r["signals_declared"] for r in results)
    warnings = sum(r["warnings"] for r in results)
    dead = sum(r["dead"] for r in results)

    if modules == 0 or signals == 0:
        return ("floor",
                f"the corpus declares {signals} signal(s) across {modules} module(s) — "
                "nothing was measured, so any count taken from it is a broken harness's zero")
    if warnings == 0:
        return ("floor",
                f"verilator reported no UNUSEDSIGNAL warning of EITHER class across "
                f"{modules} module(s) and {signals} declared signals. The partial-read class "
                "is untouched by any treatment this instrument knows about, so an empty "
                "total is a parse or invocation failure rather than a result")
    if dead == 0:
        return ("empty-but-live",
                f"dead-signal-attribution: the read-nowhere class is EMPTY on this corpus — "
                f"0 of {signals} declared signals across {modules} module(s), with {warnings} "
                f"UNUSEDSIGNAL warning(s) parsed and all of them the partial-read class.\n"
                "dead-signal-attribution: that is a RESULT and not a floor, because the "
                "denominator is live — modules were generated, signals were declared, and "
                "verilator's own warnings were read.")
    return ("ok", "")


def pct(n: int, d: int) -> str:
    return f"{100.0 * n / d:5.1f} %" if d else "    — "


def report(results: list[dict], seeds: list[int], knob_label: str | None = None) -> None:
    out = sys.stdout.write
    total = {
        key: sum(r[key] for r in results)
        for key in ("nodes", "gates", "signals_declared", "warnings", "dead", "partial",
                    "dead_not_a_gate", "flop_q_dead", "flop_q_dead_all_readers_folded",
                    "dead_no_ir_reader", "dead_all_readers_static_fold",
                    "dead_some_reader_not_static_fold", "folded_emitted_as_assign",
                    "unfolded_emitted_as_assign", "gates_without_node_reader",
                    "gates_without_node_reader_and_text_dead")
    }
    structured_total: dict[str, int] = defaultdict(int)
    structured_folded: dict[str, int] = defaultdict(int)
    by_reader: dict[str, int] = defaultdict(int)
    non_gate: dict[str, int] = defaultdict(int)
    for r in results:
        for op, n in r["structured_total"].items():
            structured_total[op] += n
        for op, n in r["structured_folded"].items():
            structured_folded[op] += n
        for key, n in r["by_reader"].items():
            by_reader[key] += n
        for key, n in r["non_gate_dead"].items():
            non_gate[key] += n

    out("dead-signal-attribution: `Signal is not used` attributed to the emitted form\n")
    knobs = "default knobs" if knob_label is None else f"default knobs + {knob_label}"
    out(f"dead-signal-attribution: corpus = {len(results)} module(s), one per seed, "
        f"seeds {seeds[0]}..{seeds[-1]}, {knobs}\n\n")

    out("  DENOMINATORS\n")
    out(f"    modules                          {len(results):6d}\n")
    out(f"    IR nodes                         {total['nodes']:6d}\n")
    out(f"    IR gate nodes (the join)         {total['gates']:6d}\n")
    out(f"    signals declared                 {total['signals_declared']:6d}\n")
    out(f"    UNUSEDSIGNAL warnings            {total['warnings']:6d}\n")
    out(f"    ... `Signal is not used`         {total['dead']:6d}   "
        f"{pct(total['dead'], total['warnings'])}  THIS INSTRUMENT'S SUBJECT\n")
    out(f"    ... `Bits of signal are not used`{total['partial']:6d}   "
        f"{pct(total['partial'], total['warnings'])}  `.2`'s narrowing population\n\n")

    candidates = total["gates_without_node_reader_and_text_dead"]
    out("  THE TWO PREDICATES, ON THE SAME ARTIFACTS\n")
    out(f"    IR:   gate nodes NO node lists as an operand   "
        f"{total['gates_without_node_reader']:6d}   of {total['gates']} gates\n")
    out("          an UPPER BOUND on `count_orphan_gates`, never that number: this query\n"
        "          carries node-to-node operand edges only, while that predicate also\n"
        "          credits a flop `D`, an output drive root and a child-instance input\n"
        "          binding — none of which is a node.\n")
    out(f"    ...of those, ALSO read nowhere in the text     {candidates:6d}   "
        "the candidate orphans\n")
    out("          " + (
        "ZERO, so every member of the set above is read in the text, hence held by\n"
        "          one of those three non-node consumers, hence `used` under\n"
        "          `count_orphan_gates` — `orphans = 0` DERIVED over the emitted graph,\n"
        "          not echoed from the generator's log line.\n"
        if candidates == 0 else
        "NONZERO — these gates are read by nothing in either graph, which\n"
        "          contradicts `orphans = 0`. Read this before anything else on this page.\n"))
    out(f"    TEXT: signals verilator finds no reader for    {total['dead']:6d}   "
        f"of {total['signals_declared']} declared\n\n")

    out("  WHAT READS A READ-NOWHERE SIGNAL IN THE IR\n")
    for key, n in sorted(by_reader.items(), key=lambda kv: (-kv[1], kv[0])):
        out(f"    {key:<44s} {n:6d}   {pct(n, total['dead'])}\n")
    out(f"    -> every IR reader is a STATICALLY FOLDED structured gate: "
        f"{total['dead_all_readers_static_fold']:6d}   "
        f"{pct(total['dead_all_readers_static_fold'], total['dead'])} of the class\n")
    out(f"    -> at least one reader is a LIVE gate:      "
        f"{total['dead_some_reader_not_static_fold']:6d}   "
        f"{pct(total['dead_some_reader_not_static_fold'], total['dead'])}\n")
    out(f"    -> the warned signal is not a gate node:    {total['dead_not_a_gate']:6d}   "
        f"{pct(total['dead_not_a_gate'], total['dead'])}\n")
    out("  THE NON-GATE REMAINDER, NAMED (a different emitted form, and outside\n"
        "  `count_orphan_gates`' population by construction — it counts gates)\n")
    if total["flop_q_dead"]:
        out(f"  AN UNREAD FLOP Q, BY ITS IR READERS (joined per file, and refused on a mismatch)\n"
            f"    every reader is a statically folded structured gate   "
            f"{total['flop_q_dead_all_readers_folded']:6d} of {total['flop_q_dead']}\n")
    if non_gate:
        for key, n in sorted(non_gate.items(), key=lambda kv: (-kv[1], kv[0])):
            out(f"    {key:<52s} {n:6d}\n")
    else:
        out("    none observed\n")
    out("\n")

    out("  THE PRODUCING FORM, COUNTED ON ITS OWN\n")
    folded_all = sum(structured_folded.values())
    total_all = sum(structured_total.values())
    for op in sorted(structured_total):
        out(f"    {op:<12s} {structured_total[op]:6d} emitted, of which statically folded "
            f"{structured_folded.get(op, 0):6d}   {pct(structured_folded.get(op, 0), structured_total[op])}\n")
    out(f"    {'ALL':<12s} {total_all:6d} emitted, of which statically folded "
        f"{folded_all:6d}   {pct(folded_all, total_all)}\n")
    out("  THE SAME SPLIT, DERIVED FROM THE TEXT INSTEAD (a plain `assign` where a live\n"
        "  structured gate carries an `always_comb` block)\n")
    out(f"    statically folded and emitted as a plain assign  "
        f"{total['folded_emitted_as_assign']:6d} of {folded_all}\n")
    out(f"    live and emitted as a plain assign               "
        f"{total['unfolded_emitted_as_assign']:6d} of {total_all - folded_all}\n")
    agree = (total["folded_emitted_as_assign"] == folded_all
             and total["unfolded_emitted_as_assign"] == 0)
    out(f"    -> the IR derivation and the text derivation "
        f"{'AGREE exactly' if agree else 'DISAGREE — read this before the table above'}\n\n")

    out("  EXAMPLES (the signal, the gate that reads it in the IR, and that gate's text)\n")
    for r in results[: min(3, len(results))]:
        for ex in r["examples"][:2]:
            out(f"    {r['top']}: `{ex['signal']}` is operand {ex['operand_position']} of "
                f"`{ex['read_by']}` ({ex['reader_op']}, selector is a "
                f"{ex['selector_kind']})\n")
            out(f"        which emits as: {ex['emitted_as']}\n")


# ---------------------------------------------------------------------------
# Self-test — constructed payloads, rung R1 (decision 0047): no file is mutated.
# ---------------------------------------------------------------------------


def _fixture_nodes() -> list[dict]:
    """A hand-built `node_drivers` payload whose truth is constructed, not measured.

    node 0 constant (the selector) · 1 `and` · 2 `and` · 3 `case_mux` reading 0,1,2 ·
    4 primary input · 5 `xor` reading 4 · 6 `mux` reading 4,5,5.
    """
    def gate(node, op, width, drivers):
        return {"node": node, "kind": "gate", "op": op, "width": width,
                "drivers": [{"node": d, "kind": k, "name": f"node:{d}"} for d, k in drivers]}
    return [
        {"node": 0, "kind": "constant", "width": 2, "drivers": []},
        gate(1, "and", 4, []),
        gate(2, "and", 4, []),
        gate(3, "case_mux", 4, [(0, "constant"), (1, "gate"), (2, "gate")]),
        {"node": 4, "kind": "primary_input", "width": 4, "drivers": []},
        gate(5, "xor", 4, [(4, "primary_input")]),
        gate(6, "mux", 4, [(4, "primary_input"), (5, "gate"), (5, "gate")]),
    ]


FIXTURE_SV = """module fx (
    input  logic [3:0] i_0,
    output logic [3:0] o_0
);
    wire [3:0] and_0;
    wire [3:0] and_1;
    logic [3:0] case_mux_0;
    wire [3:0] xor_0;
    wire [3:0] mux_0;
    assign and_0 = i_0 & 4'hf;
    assign and_1 = i_0 & 4'h3;
    assign case_mux_0 = and_0;
    assign xor_0 = i_0 ^ 4'h5;
    assign mux_0 = (xor_0) ? (i_0) : (xor_0);
    assign o_0 = case_mux_0 ^ mux_0;
endmodule
"""


def self_test() -> int:
    rows: list[tuple[str, bool, str]] = []

    def row(name: str, ok: bool, detail: str = "") -> None:
        rows.append((name, ok, detail))

    sandbox = os.path.join(SCRATCH, "selftest")
    if os.path.isdir(sandbox):
        shutil.rmtree(sandbox)
    os.makedirs(sandbox, exist_ok=True)
    path = os.path.join(sandbox, "fx.sv")
    with open(path, "w", encoding="utf-8") as handle:
        handle.write(FIXTURE_SV)
    parse = census.ModuleParse(path)
    nodes = _fixture_nodes()

    # D1 — the static-fold predicate reads the emitter's own condition, and separates the
    # two cases that look identical in the op column.
    row("D1a a case_mux with a constant selector is a static fold", is_static_fold(nodes[3]))
    live = json.loads(json.dumps(nodes[3]))
    live["drivers"][0]["kind"] = "gate"
    row("D1b the same gate with a live selector is NOT", not is_static_fold(live))
    row("D1c a non-structured op is never a static fold", not is_static_fold(nodes[6]))
    row("D1d a structured op with no operands is not a fold",
        not is_static_fold({"node": 9, "kind": "gate", "op": "case_mux", "drivers": []}))

    # D2 — the join, on a payload whose pairing is known.
    join = join_nodes_to_names(nodes, FIXTURE_SV, parse, "fixture")
    row("D2a the join pairs every gate node", set(join) == {1, 2, 3, 5, 6}, f"got={sorted(join)}")
    row("D2b it pairs them with the emitted names",
        join == {1: "and_0", 2: "and_1", 3: "case_mux_0", 5: "xor_0", 6: "mux_0"}, f"{join}")

    # D3 — THE JOIN'S VERIFICATION MUST FIRE, or it is decoration. Three ways to break the
    # correspondence, three named floors — and then the one way it CANNOT, measured rather
    # than left for a reader to discover.
    for label, mutate, want in (
        ("D3a a reordered op sequence is a floor",
         lambda ns: [ns[0], ns[3], ns[2], ns[1], ns[4], ns[5], ns[6]], "op"),
        ("D3b a width disagreement is a floor",
         lambda ns: [dict(n, width=9) if n["node"] == 1 else n for n in ns], "width"),
        ("D3c a missing gate node is a floor",
         lambda ns: [n for n in ns if n["node"] != 2], "count"),
        # D3d IS THE HONEST LIMIT, CONSTRUCTED. Nodes 1 and 2 are both `and`, both width 4,
        # so swapping them leaves the op sequence and the width sequence identical and the
        # join is silent. It is stated as a row so the bound is measured and cannot rot into
        # a claim that the verification is total.
        ("D3d a swap of two nodes identical in op AND width is INVISIBLE",
         lambda ns: [ns[0], ns[2], ns[1], ns[3], ns[4], ns[5], ns[6]], "(no floor fired)"),
    ):
        try:
            join_nodes_to_names(mutate(json.loads(json.dumps(nodes))), FIXTURE_SV, parse, "fx")
            got = "(no floor fired)"
        except SystemExit:
            got = _last_floor.get("reason", "(no reason reported)")
        row(label, got == want, f"got={got!r} want={want!r}")

    # D4 — the transpose, which is what "who reads this in the IR" means.
    readers = readers_of(nodes)
    row("D4a a folded arm has an IR reader", readers.get(1) == [(3, 1)], f"{readers.get(1)}")
    row("D4b an operand listed twice is read twice", readers.get(5) == [(6, 1), (6, 2)],
        f"{readers.get(5)}")
    row("D4c a node nothing lists has no reader", not readers.get(3), f"{readers.get(3)}")

    # D5 — the two derivations of the same fact, on the fixture: `and_1` is a dropped arm.
    row("D5a the fixture's dropped arm is text-dead",
        parse.read_bits("and_1") == set(), f"read_bits={parse.read_bits('and_1')}")
    row("D5b the surviving arm is read full-width", parse.read_bits("and_0") is None,
        f"read_bits={parse.read_bits('and_0')} (None == a full-width reader)")
    row("D5c the folded gate emits as a plain assign", "assign case_mux_0 = " in FIXTURE_SV)

    # D6 — verilator agrees the dropped arm is the dead one, so the fixture is not just this
    # parser's opinion of itself.
    if shutil.which("verilator"):
        v_dead, _v_partial = census.verilator_unused(path)
        row("D6 verilator warns on the dropped arm only", v_dead == {"and_1"}, f"dead={sorted(v_dead)}")
    else:
        row("D6 verilator warns on the dropped arm only", False, "verilator not on PATH")

    # D8 — the non-gate remainder is NAMED from the emitter's own minters, and an
    # unrecognised leaf form is a floor rather than an unattributed row.
    gate_kinds, minters = census.derive_signal_kinds()
    leaf_kinds = gate_kinds | minters
    row("D8a a flop Q is named as a register",
        non_gate_class("flop_11", parse, leaf_kinds).startswith("flop Q"),
        non_gate_class("flop_11", parse, leaf_kinds))
    row("D8b an input port is named as a port, not by prefix",
        non_gate_class("i_0", parse, leaf_kinds).startswith("input port"),
        non_gate_class("i_0", parse, leaf_kinds))
    try:
        non_gate_class("narrowx_3", parse, leaf_kinds)
        got = "(no floor fired)"
    except SystemExit:
        got = _last_floor.get("reason", "(no reason reported)")
    row("D8c an unrecognised leaf form is a floor", got == "leaf_kind", f"got={got!r}")

    # D7 — the floors that stop a comfortable zero.
    code = subprocess.run(
        [sys.executable, os.path.abspath(__file__), "--seeds", "0"],
        cwd=ROOT, capture_output=True, text=True)
    # D9 — the knob axis (`UNUSED-BITS-OF-SIGNAL.4a3a`). Two properties, and the first
    # is what keeps a re-run of the DEFAULT arm comparable to `0120`'s published figures.
    # D10 — the positional flop join refuses a file it does not fit.
    class _Parse:
        decls = {"flop_0": (0, 4, "net"), "flop_1": (0, 2, "net")}
    q = [{"node": 5, "kind": "flop_q", "width": 4}, {"node": 7, "kind": "flop_q", "width": 2}]
    row("D10a the flop join reads flop_N as the Nth flop_q row",
        [r["node"] for r in flop_q_rows(q, _Parse, "t")] == [5, 7])
    try:
        flop_q_rows([{"node": 5, "kind": "flop_q", "width": 9}, q[1]], _Parse, "t")
        row("D10b a width mismatch refuses the join", False)
    except SystemExit:
        row("D10b a width mismatch refuses the join", True)
    row("D9a the default arm sends no config, so its request is unchanged",
        _analyze_args(7, None) == {"seed": 7, "query": "node_drivers"},
        str(_analyze_args(7, None)))
    row("D9b a knob arm rides the config on the SAME request",
        _analyze_args(7, {KNOB: 1.0}).get("config") == {KNOB: 1.0}
        and _analyze_args(7, {KNOB: 1.0})["query"] == "node_drivers")
    # D9c — the derivation is floored on the VALUE, not on the exit code: a config that
    # silently came back at the default would publish the control under a treated label.
    try:
        derived = derive_knob_config(1.0)
        row("D9c --dump-config derives the knob at the requested value",
            abs(float(derived[KNOB]) - 1.0) < 1e-12, f"{KNOB}={derived[KNOB]}")
    except SystemExit as exc:
        row("D9c --dump-config derives the knob at the requested value", False, str(exc))

    # D10 — the empty-class discriminator (`UNUSED-BITS-OF-SIGNAL.4a3a`). The floor
    # used to refuse ANY zero; a treatment then produced a real one. These rows are
    # what keep the repair from being a weakening: three ways to be a floor, one way
    # to be a result, and the difference is the DENOMINATOR every time.
    def _mod(signals: int, warnings: int, dead: int) -> dict:
        return {"signals_declared": signals, "warnings": warnings, "dead": dead}

    row("D10a an empty corpus is still a floor",
        classify_empty_class([])[0] == "floor")
    row("D10b a corpus declaring no signals is still a floor",
        classify_empty_class([_mod(0, 0, 0)])[0] == "floor")
    row("D10c warnings of NEITHER class is still a floor — a parse failure, not a result",
        classify_empty_class([_mod(43436, 0, 0)])[0] == "floor")
    row("D10d zero dead under a LIVE denominator is a result, not a floor",
        classify_empty_class([_mod(43436, 284, 0)])[0] == "empty-but-live")
    row("D10e a nonzero class reports neither",
        classify_empty_class([_mod(39139, 907, 591)])[0] == "ok")

    row("D7a an empty seed set is a floor (exit 2)", code.returncode == EXIT_FLOOR,
        f"exit={code.returncode}")

    width = max(len(name) for name, _, _ in rows)
    failed = sum(0 if ok else 1 for _, ok, _ in rows)
    for name, ok, detail in rows:
        sys.stdout.write(f"  {'ok  ' if ok else 'FAIL'}  {name:<{width}s}  {detail}\n")
    sys.stdout.write(
        f"dead-signal-attribution: --self-test {len(rows) - failed}/{len(rows)} rows ok\n")
    return EXIT_OK if failed == 0 else 1


# ---------------------------------------------------------------------------


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--seed-start", type=int, default=1, help="first seed (default: 1)")
    ap.add_argument("--seeds", type=int, default=40, help="number of seeds (default: 40)")
    ap.add_argument("--decision-operand-prob", type=float, default=None,
                    help="run at dynamic_decision_operand_prob = P (default: default knobs)")
    ap.add_argument("--slice-read-source-prob", type=float, default=None,
                    help="run at slice_read_source_prob = P (default: default knobs)")
    ap.add_argument("--json", action="store_true", help="emit the attribution as JSON")
    ap.add_argument("--self-test", action="store_true", help="run the constructed-payload rows")
    args = ap.parse_args()

    if args.self_test:
        return self_test()

    if not shutil.which("verilator"):
        die("verilator is not on PATH — the dead-signal class has no oracle")
    build = subprocess.run(["cargo", "build", "--quiet", "--bin", "anvil-mcp"],
                           cwd=ROOT, capture_output=True, text=True)
    if build.returncode != 0:
        die(f"cargo build --bin anvil-mcp failed:\n{build.stderr[-2000:]}")
    if not os.path.isfile(MCP_BIN):
        die(f"{os.path.relpath(MCP_BIN, ROOT)} is missing after a successful build")

    if args.seeds < 1:
        die("--seeds resolved to an empty corpus, which is also what a broken harness "
            "produces, so it is a floor rather than an empty report")
    seeds = list(range(args.seed_start, args.seed_start + args.seeds))

    knob_config = None
    for flag, value in (("--decision-operand-prob", args.decision_operand_prob),
                        ("--slice-read-source-prob", args.slice_read_source_prob)):
        if value is not None and not 0.0 <= value <= 1.0:
            die(f"{flag} {value} is outside [0, 1]")
    if args.decision_operand_prob is not None or args.slice_read_source_prob is not None:
        knob_config = derive_knob_config(args.decision_operand_prob, args.slice_read_source_prob)

    knob_label = ", ".join(f"{name} = {value}" for name, value in (
        (KNOB, args.decision_operand_prob), (SLICE_KNOB, args.slice_read_source_prob))
        if value is not None) or None
    arm = "default" if knob_config is None else "".join(
        f"{tag}{value}" for tag, value in (("ddop", args.decision_operand_prob),
                                           ("srs", args.slice_read_source_prob))
        if value is not None)
    corpus_dir = os.path.join(SCRATCH, f"corpus_s{seeds[0]}_n{len(seeds)}_{arm}")
    if os.path.isdir(corpus_dir):
        shutil.rmtree(corpus_dir)
    os.makedirs(corpus_dir, exist_ok=True)

    entries = mcp_session(seeds, knob_config)
    # The leaf-form vocabulary is derived from the emitter, once, and shared
    # (`unused_bits_census.derive_signal_kinds` is its single owner).
    gate_kinds, minters = census.derive_signal_kinds()
    leaf_kinds = gate_kinds | minters
    results = [attribute_one(entry, corpus_dir, leaf_kinds) for entry in entries]

    # THE FLOOR ASSERTS THE DENOMINATOR, NOT THE NUMERATOR — repaired at
    # `UNUSED-BITS-OF-SIGNAL.4a3a`, by the measurement that made a legitimate zero
    # reachable. It used to refuse ANY zero, on the sound reasoning that a broken
    # harness reports one; but `dynamic_decision_operand_prob` at `1.0` drives this
    # class to a real 0 of 43,436 declared signals, and a floor that cannot express
    # the treatment's success would have made the closing measurement unpublishable
    # by the very instrument the leaf's acceptance names.
    #
    # The discriminator is what a broken harness CANNOT produce: a corpus with
    # modules in it, signals declared, and verilator's own warnings parsed. A zero
    # numerator under a live denominator is a result; a zero numerator under a dead
    # denominator is the floor. This is `.1`'s own rule — assert the denominator —
    # turned on the instrument that taught it.
    verdict, message = classify_empty_class(results)
    if verdict == "floor":
        die(message)
    if verdict == "empty-but-live":
        sys.stdout.write(message + "\n")

    if args.json:
        print(json.dumps(
            {"seeds": seeds, "modules": results,
             KNOB: (args.decision_operand_prob if knob_config is not None else "default"),
             SLICE_KNOB: (args.slice_read_source_prob if knob_config is not None else "default")},
            indent=2, sort_keys=True))
    else:
        report(results, seeds, knob_label)
        # THE CORPUS STAYS. It is the exact text the IR described, so it is the only corpus
        # on which `unused_bits_census.py --corpus` can be run and its class split compared
        # with this attribution — a cross-check that costs nothing and is lost by cleaning up.
        print(f"\ndead-signal-attribution: corpus kept at "
              f"{os.path.relpath(corpus_dir, ROOT)} — cross-check with\n"
              f"dead-signal-attribution:   python3 scripts/unused_bits_census.py --corpus "
              f"{os.path.relpath(corpus_dir, ROOT)}")
    return EXIT_OK


if __name__ == "__main__":
    sys.exit(main())
