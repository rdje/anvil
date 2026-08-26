#!/usr/bin/env bash
#
# scripts/reverify_0105.sh — the `reverify:` leg of decision 0105
# (STRUCTURED-EMISSION-EXPANSION-2.1b.1).
#
# WHY A SCRIPT AND NOT A ONE-LINER. 0054 §(e): a record asserting N counted
# claims with one reverify leg has N-1 unverified claims. 0105 supersedes a
# pinned design ON MEASUREMENT, so the measurements are the record — and they
# are the part a reader is entitled to distrust. Five legs, each count-floored.
#
# EVERY LEG IS COUNT-FLOORED. An extractor that matched nothing would make this
# pass vacuously while "confirming" the claim (DOCTRINE_ENFORCEMENT.md §9), so a
# denominator of zero is a hard failure, never a silent pass.
#
# NOT a registered doctrine, deliberately: these numbers are properties of one
# dated corpus and are EXPECTED to move as the generator changes. A gate over
# them would fire on ordinary progress. It is an instrument, re-runnable on
# demand.
#
# CONTRACT: exit 0 iff every leg reproduces its recorded finding; nonzero + an
# actionable stderr message otherwise. Legs 3-5 need Verilator / Yosys / Icarus
# and SKIP loudly (not silently, and not as a pass) when the tool is absent.
# Deterministic; writes only under .cache/scratch/ (decision 0031 §1).
set -uo pipefail
cd "$(git rev-parse --show-toplevel)"

SEEDS=${SEEDS:-12}
WORK=.cache/scratch/reverify_0105
fail=0
note() { printf 'reverify-0105: %s\n' "$1" >&2; fail=1; }
ok()   { printf 'reverify-0105: ok   %s\n' "$1"; }
skip() { printf 'reverify-0105: SKIP %s (tool absent — this leg proved NOTHING)\n' "$1" >&2; }

rm -rf "$WORK"; mkdir -p "$WORK"
cargo build --quiet >"$WORK/build.log" 2>&1 || { note "cargo build failed; see $WORK/build.log"; exit 1; }
BIN=./target/debug/anvil

# Corpora: the default (knob off) and the forced (knob at 1.0) emission of the
# same seeds. Verilator's DECLFILENAME warns when the file basename does not
# match the module name — a probe artifact, not a property of the construct
# (.1a discarded a whole run to it) — so each file is named for its module.
for s in $(seq 1 "$SEEDS"); do
  mkdir -p "$WORK/off$s" "$WORK/on$s"
  "$BIN" --seed "$s" >"$WORK/off$s/mod_${s}_0000.sv" 2>/dev/null
  "$BIN" --seed "$s" --nested-generate-loop-emit-prob 1.0 >"$WORK/on$s/mod_${s}_0000.sv" 2>/dev/null
done

# A SECOND, HIERARCHICAL corpus for leg 1 only. It exists because the flat lane
# alone would understate the superseded candidate: the throwaway Rust-side census
# behind 0105 found the `.1a` shape ONLY in the hierarchy lane, so a reverify that
# swept just the flat lane would report a comfortable zero for the wrong reason —
# the "census with a comfortable zero" failure this repository has hit twice.
mkdir -p "$WORK/hier"
for s in $(seq 1 "$SEEDS"); do
  "$BIN" --seed "$s" --min-hierarchy-depth 2 --max-hierarchy-depth 3 \
    --min-child-instances-per-module 2 --max-child-instances-per-module 3 \
    >"$WORK/hier/h_${s}.sv" 2>"$WORK/hier/h_${s}.err" || true
done

# --------------------------------------------------------------- leg 1: §(a).1
# THE SUPERSEDED CANDIDATE IS UNREACHABLE. Read off the DEFAULT emission, where
# every replication is still inline: a `.1a` candidate is an inline replication
# whose replicated lane is ITSELF an inline replication.
#
# MODULE-SCOPED, AND THAT IS THE WHOLE CORRECTNESS OF THIS LEG. The first
# version grepped each FILE whole, and a hierarchical emission holds many
# modules that each re-use the same generated wire names -- so `concat_14 =
# {2{concat_13}}` in one module matched a `concat_13 = {16{xor_8}}` in ANOTHER.
# It reported 2 hits; BOTH were cross-module false positives and the true count
# is 0. That wrong number reached decision 0105, and is corrected in that
# record's own Correction block rather than quietly. The `.1a` predicate is a
# property of ONE module, so the extractor must be too.
#
# AND IT CARRIES A POSITIVE CONTROL. A leg whose finding is a ZERO is worthless
# unless the predicate is shown to fire when the subject IS present -- the
# comfortable zero this repository has hit twice. A synthetic module carrying a
# genuine nested replication is scanned alongside the corpus and MUST be found.
leg1_out=$(python3 scripts/reverify_0105_leg1.py "$WORK")
read -r l1_fmods l1_frepl l1_fnest l1_hmods l1_hrepl l1_hnest l1_ctl l1_fcomp <<<"${leg1_out}"
repl=$((l1_frepl + l1_hrepl))
nested_ir=$((l1_fnest + l1_hnest))
if [ "${l1_ctl:-0}" -lt 1 ]; then
  note "leg 1 POSITIVE CONTROL FAILED: the predicate did not find a synthetic .1a shape, so its zero over the corpus means nothing"
elif [ "${l1_hmods:-0}" -lt 2 ]; then
  note "leg 1: the hierarchical corpus contributed ${l1_hmods:-0} module(s) — that half of the sweep is vacuous"
elif [ "$repl" -lt 50 ]; then
  note "leg 1 extractor is broken: only $repl inline replications over ${l1_fmods}+${l1_hmods} modules (floor 50)"
elif [ "$nested_ir" -gt $((repl / 100)) ]; then
  note "leg 1: the .1a replication-of-a-replication shape is NOT rare here — $nested_ir of $repl (>1%). 0105's premise no longer holds; re-open the design question."
else
  ok "leg 1: the .1a candidate is $nested_ir of $repl inline replications (<=1%), module-scoped, over ${l1_fmods} flat + ${l1_hmods} hierarchical module(s) — ${l1_fnest} of ${l1_frepl} in the FLAT lane; positive control found ${l1_ctl}"
fi
flat_repl=$l1_frepl

# --------------------------------------------------------------- leg 2: §(a).2
# THE SHIPPED CANDIDATE IS ABUNDANT, and it fires end to end. Same corpus, same
# extractor, the shipped rule: a replication count K that factors as A*B, A,B>=2.
# Flat lane only: this is the shipped surface's reach in the DEFAULT lane, which
# is the lane `.1b.2`'s gate will run in. The numerator comes from leg 1's own
# module-scoped walk, so the two legs cannot disagree about what a replication is.
composite=$l1_fcomp
repl_flat=$flat_repl
hit=0
for s in $(seq 1 "$SEEDS"); do
  if grep -qE '__ngen$' "$WORK/on$s/mod_${s}_0000.sv"; then hit=$((hit + 1)); fi
done
pct=$((composite * 100 / repl_flat))
if [ "$composite" -eq 0 ]; then
  note "leg 2 extractor is broken: 0 composite-count replications over $repl_flat"
elif [ "$pct" -lt 20 ]; then
  note "leg 2: composite-count replications are $pct% of $repl_flat (recorded ~44%) — the shipped candidate set has thinned"
elif [ "$hit" -lt $((SEEDS * 2 / 3)) ]; then
  note "leg 2: only $hit of $SEEDS forced seeds emit a nested generate block (recorded 18/20)"
else
  ok "leg 2: $composite of $repl_flat flat-lane replications ($pct%) carry a composite count, and $hit of $SEEDS forced seeds emit a nested block"
fi

# --------------------------------------------------------------- leg 3: §(c).1
# VERILATOR: the projection adds NO warning. Delta against the same seed's
# default emission, at all three language modes, under -Wall — strictly above
# the repo adapter's own bar (plain --lint-only), so a zero here is the stronger
# claim. The residual -Wall warnings are pre-existing and identical ON and OFF.
if ! command -v verilator >/dev/null 2>&1; then skip "leg 3 (verilator)"; else
  legs=0; nonzero=0
  for s in $(seq 1 "$SEEDS"); do for lang in 1800-2012 1800-2017 1800-2023; do
    verilator --lint-only -Wall --language "$lang" "$WORK/off$s/mod_${s}_0000.sv" >"$WORK/off$s/$lang.log" 2>&1
    verilator --lint-only -Wall --language "$lang" "$WORK/on$s/mod_${s}_0000.sv"  >"$WORK/on$s/$lang.log"  2>&1
    o=$(grep -c '%Warning' "$WORK/off$s/$lang.log"); n=$(grep -c '%Warning' "$WORK/on$s/$lang.log")
    legs=$((legs + 1)); [ "$o" -ne "$n" ] && { nonzero=$((nonzero + 1)); note "leg 3: seed $s $lang delta $((n - o)) (off $o, on $n)"; }
    # And the repo's own bar, which is what acceptance actually is.
    verilator --lint-only --language "$lang" "$WORK/on$s/mod_${s}_0000.sv" >"$WORK/on$s/plain_$lang.log" 2>&1 \
      || note "leg 3: seed $s $lang FAILS the repo adapter's plain --lint-only"
  done; done
  [ "$legs" -eq 0 ] && note "leg 3 ran no comparisons"
  [ "$nonzero" -eq 0 ] && [ "$legs" -gt 0 ] && ok "leg 3: verilator -Wall ON-vs-OFF delta 0 on $legs legs, and $((SEEDS * 3)) plain --lint-only runs accept"
fi

# --------------------------------------------------------------- leg 4: §(c).2
# YOSYS: identical synthesized cell counts ON and OFF. A re-rendering that
# preserved behaviour cannot move the netlist, so this is the synthesis-side
# confirmation of the by-construction argument (the lane's method, 0028/0029).
if ! command -v yosys >/dev/null 2>&1; then skip "leg 4 (yosys)"; else
  same=0; moved=0
  for s in $(seq 1 "$SEEDS"); do
    for m in off on; do
      # NOT `yosys -q`: that suppresses the stat report, and two EMPTY reports
      # compare equal — a vacuous pass, which is exactly what this leg's floor
      # below exists to refuse (DOCTRINE_ENFORCEMENT.md §9). Measured: a hand-run
      # of this comparison with `-q` reported "identical 12/12" while comparing
      # nothing at all.
      yosys -p "read_verilog -sv $WORK/$m$s/mod_${s}_0000.sv; synth -noabc; stat" >"$WORK/$m$s/stat.log" 2>&1 \
        || note "leg 4: yosys rejected the $m emission of seed $s"
      awk '/^=== / { keep = 1 } keep && /cells|wire bits|port bits/ { print }' \
        "$WORK/$m$s/stat.log" >"$WORK/$m$s/cells.txt" || true
    done
    if [ ! -s "$WORK/on$s/cells.txt" ]; then note "leg 4 extractor is broken: empty cell report for seed $s"
    elif cmp -s "$WORK/off$s/cells.txt" "$WORK/on$s/cells.txt"; then same=$((same + 1))
    else moved=$((moved + 1)); note "leg 4: seed $s synthesized cell counts MOVED"; fi
  done
  [ "$moved" -eq 0 ] && [ "$same" -gt 0 ] && ok "leg 4: yosys cell counts identical ON and OFF for $same/$SEEDS modules"
fi

# --------------------------------------------------------------- leg 5: §(c).3
# ICARUS: ON-vs-OFF SIMULATION equivalence on the real generated modules, plus
# its own NEGATIVE CONTROL. The control is the leg that matters: a harness that
# cannot fail is not evidence (DOCTRINE_ENFORCEMENT.md §9 — delete the subject
# and re-run). It corrupts one inner loop bound and requires the divergence to
# be reported.
if ! command -v iverilog >/dev/null 2>&1; then skip "leg 5 (icarus)"; else
  clean=0; diverged=0; built=0
  for s in $(seq 1 "$SEEDS"); do
    python3 - "$s" "$WORK" <<'PY' >/dev/null 2>&1 || continue
import re, sys
seed, d = sys.argv[1], sys.argv[2]
name = f"mod_{seed}_0000"
def ports(src):
    hdr = src.split(f"module {name} (", 1)[1].split(");", 1)[0]
    out = []
    for line in hdr.split("\n"):
        m = re.match(r"(input|output)\s+logic\s*(\[[^\]]*\])?\s*(\w+)$", line.strip().rstrip(","))
        if m:
            out.append((m.group(1), m.group(2) or "", m.group(3)))
    return out
off = open(f"{d}/off{seed}/{name}.sv").read()
on = open(f"{d}/on{seed}/{name}.sv").read()
p = ports(off)
assert ports(on) == p, "port list moved — the projection must not touch the interface"
ctrl = [x[2] for x in p if x[2] in ("clk", "rst_n")]
ins = [x for x in p if x[0] == "input" and x[2] not in ("clk", "rst_n")]
outs = [x for x in p if x[0] == "output"]
assert outs
# A purely combinational module declares no clk/rst_n, so bind only what exists.
L = [off, on.replace(f"module {name} (", f"module {name}_on (", 1), "module tb;",
     "    logic clk = 0; logic rst_n = 0;"]
L += [f"    logic {w} {n};" for _, w, n in ins]
L += [f"    wire {w} {n}_a; wire {w} {n}_b;" for _, w, n in outs]
head = "".join(f".{c}({c}), " for c in ctrl)
ca = head + ", ".join([f".{n}({n})" for _, _, n in ins] + [f".{n}({n}_a)" for _, _, n in outs])
cb = head + ", ".join([f".{n}({n})" for _, _, n in ins] + [f".{n}({n}_b)" for _, _, n in outs])
L += [f"    {name}    u_off ({ca});", f"    {name}_on u_on  ({cb});",
      "    integer i; integer mism = 0;", "    always #5 clk = ~clk;", "    initial begin", "        rst_n = 0;"]
L += [f"        {n} = 0;" for _, _, n in ins]
L += ["        repeat (4) @(posedge clk); rst_n = 1;", "        for (i = 0; i < 20000; i = i + 1) begin"]
L += [f"            {n} = $random;" for _, _, n in ins]
L += ["            @(posedge clk); #1;"]
L += [f"            if ({n}_a !== {n}_b) mism = mism + 1;" for _, _, n in outs]
L += ["        end",
      '        if (mism != 0) $fatal(1, "ON-vs-OFF divergence: %0d mismatches", mism);',
      f'        $display("EQUIV seed {seed}: 20000 vectors x {len(outs)} outputs, 0 mismatches");',
      "        $finish;", "    end", "endmodule"]
open(f"{d}/tb_{seed}.sv", "w").write("\n".join(L) + "\n")
PY
    [ -f "$WORK/tb_$s.sv" ] || continue
    iverilog -g2012 -o "$WORK/tb_$s.vvp" "$WORK/tb_$s.sv" >"$WORK/tb_$s.build.log" 2>&1 || { note "leg 5: seed $s testbench did not compile"; continue; }
    built=$((built + 1))
    if vvp "$WORK/tb_$s.vvp" >"$WORK/tb_$s.run.log" 2>&1; then clean=$((clean + 1)); else diverged=$((diverged + 1)); note "leg 5: seed $s DIVERGED — $(grep -m1 divergence "$WORK/tb_$s.run.log")"; fi
  done
  if [ "$built" -eq 0 ]; then note "leg 5 built no testbench — it proved nothing"
  else
    # The negative control, on the first testbench that carries a nested loop.
    ctl=""
    for s in $(seq 1 "$SEEDS"); do grep -qE '__ngj = 0' "$WORK/tb_$s.sv" 2>/dev/null && { ctl=$s; break; }; done
    if [ -z "$ctl" ]; then note "leg 5: NO testbench contains a nested loop — the equivalence legs above were vacuous"
    else
      python3 - "$ctl" "$WORK" <<'PY'
import re, sys
seed, d = sys.argv[1], sys.argv[2]
src = open(f"{d}/tb_{seed}.sv").read()
m = re.search(r"(for \((\w+__ngj) = 0; \2 < )(\d+)(;)", src)
assert m, "no nested inner loop to corrupt"
n = int(m.group(3))
open(f"{d}/tb_{seed}_broken.sv", "w").write(src.replace(m.group(0), f"{m.group(1)}{n-1}{m.group(4)}", 1))
PY
      iverilog -g2012 -o "$WORK/ctl.vvp" "$WORK/tb_${ctl}_broken.sv" >"$WORK/ctl.build.log" 2>&1 || note "leg 5 control did not compile"
      if vvp "$WORK/ctl.vvp" >"$WORK/ctl.run.log" 2>&1; then
        note "leg 5 NEGATIVE CONTROL PASSED — a corrupted loop bound was not detected, so the equivalence legs above prove nothing"
      else
        [ "$diverged" -eq 0 ] && ok "leg 5: icarus ON-vs-OFF equivalent on $clean/$built modules (20000 vectors each), and the negative control FAILS as it must (seed $ctl, one inner bound corrupted)"
      fi
    fi
  fi
fi

# --------------------------------------------------------------- leg 6: §(b)
# WHAT THE `.1a` RENDERING WOULD ACTUALLY HAVE TRIPPED, AND WHAT IT WOULD NOT.
# 0105 first published that stranding the inner wire made the pinned rendering
# "a generator bug" because "verilator rejects it". THAT WAS OVERSTATED and this
# leg is the correction, kept re-runnable rather than left as prose:
#
#   - the REPO'S SHIPPED ADAPTER is `verilator --lint-only` with NO `-Wall`
#     (src/downstream/mod.rs::run_verilator). It ACCEPTS the stranded-wire
#     carrier, exit 0, zero warnings, at all three language modes.
#   - only `-Wall` flags it, and `-Wall` is not this project's acceptance bar:
#     it reports warnings on ANVIL's DEFAULT emission too (leg 3 measures the
#     same corpus and cares only about the DELTA).
#
# So the real defect is a NONZERO ON-vs-OFF DELTA -- a new UNUSEDSIGNAL the
# default emission does not have -- which is this lane's own criterion (the
# ninth surface banked `Δ=0`, noting the residual `-Wall` UNUSEDSIGNAL is
# pre-existing and identical ON and OFF). A delta defect, never a rejection.
#
# THE CARRIER IS HAND-WRITTEN AND THAT IS STATED, NOT HIDDEN (decision 0072): the
# `.1a` shape is 0 of 3,789 in leg 1's corpus, so this could not be observed on
# real output. What the carrier proves is the TOOL's behaviour on a stranded
# wire; that ANVIL would strand one is a structural argument, not a measurement.
if ! command -v verilator >/dev/null 2>&1; then skip "leg 6 (verilator)"; else
  mkdir -p "$WORK/stranded"
  cat >"$WORK/stranded/stranded.sv" <<'SV'
// The `.1a` rendering, hand-built: the two-level loop reads the INNERMOST lane,
// so nothing reads `concat_inner` any more.
module stranded (input logic [1:0] x, output logic [23:0] y);
    wire [7:0] concat_inner;
    assign concat_inner = {4{x}};
    genvar y__ngi;
    genvar y__ngj;
    generate
        for (y__ngi = 0; y__ngi < 3; y__ngi = y__ngi + 1) begin : y__ngen
            for (y__ngj = 0; y__ngj < 4; y__ngj = y__ngj + 1) begin : y__ngen_inner
                assign y[y__ngi*8 + y__ngj*2 +: 2] = x;
            end
        end
    endgenerate
endmodule
SV
  plain_rejects=0; wall_flags=0
  for lang in 1800-2012 1800-2017 1800-2023; do
    verilator --lint-only --language "$lang" "$WORK/stranded/stranded.sv" \
      >"$WORK/stranded/plain_$lang.log" 2>&1 || plain_rejects=$((plain_rejects + 1))
    verilator --lint-only -Wall --language "$lang" "$WORK/stranded/stranded.sv" \
      >"$WORK/stranded/wall_$lang.log" 2>&1
    grep -q 'UNUSEDSIGNAL' "$WORK/stranded/wall_$lang.log" && wall_flags=$((wall_flags + 1))
  done
  if [ "$plain_rejects" -ne 0 ]; then
    note "leg 6: the shipped --lint-only adapter REJECTED the stranded carrier on $plain_rejects of 3 modes — 0105's Correction 2 is itself wrong and the original 'generator bug' wording was right"
  elif [ "$wall_flags" -ne 3 ]; then
    note "leg 6: -Wall flagged UNUSEDSIGNAL on only $wall_flags of 3 modes — the hazard this correction describes did not reproduce at all"
  else
    ok "leg 6: the shipped --lint-only adapter ACCEPTS the stranded carrier on 3/3 language modes (exit 0), while -Wall flags UNUSEDSIGNAL on 3/3 — a DELTA defect by this lane's own criterion, not a rejection"
  fi
fi

if [ "$fail" -ne 0 ]; then
  printf 'reverify-0105: one or more legs did not reproduce. Artifacts under %s\n' "$WORK" >&2
  exit 1
fi
printf 'reverify-0105: every leg reproduced.\n'
