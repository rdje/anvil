---
id: verilator-declfilename-on-fixed-filename-dumps
title: `verilator -Wall` always fails `DECLFILENAME` on a fixed-filename dump — pass `-Wno-DECLFILENAME`; it is a filename artifact, not a generator defect
answers:
  - "why does verilator -Wall report DECLFILENAME on generated RTL"
  - "is a DECLFILENAME warning a generator bug"
  - "what verilator flags should a fixed-filename dump use"
  - "how do I lint a generated module written to a fixed path"
date: 2026-07-30
status: current
tags: [verilator, downstream, lint, gotcha, false-positive]
reverify: "command -v verilator >/dev/null || { echo declfilename=CANNOT-LOOK-no-verilator; exit 2; }; mkdir -p .cache/scratch && cargo run --quiet --release -- --seed 42 > .cache/scratch/declfilename-dump.sv && echo bare-declfilename=$(verilator --lint-only -Wall .cache/scratch/declfilename-dump.sv 2>&1 | grep -c DECLFILENAME) suppressed-declfilename=$(verilator --lint-only -Wall -Wno-DECLFILENAME .cache/scratch/declfilename-dump.sv 2>&1 | grep -c DECLFILENAME)   # AMENDED 2026-08-29 by REVERIFY-EXECUTABILITY.16 per 0056; this card's prose is UNTOUCHED. TWO DEFECTS, and the second is the one worth reading. ONE, the replaced command linted generated/mod_42_0000.sv, which NO LEG OF IT CREATED -- an UNSTATED precondition on README's quick-start corpus, so on a clean clone a reader got %Error: cannot find file. Found by EXECUTION at .3a, not by a predicate. TWO, IT WAS LINTING THE WRONG THING ANYWAY: that file is an --out corpus artifact whose NAME MATCHES ITS MODULE, so it could never have tripped DECLFILENAME -- the command could not have exercised this card's claim even with the corpus present. The field now BUILDS ITS OWN fixed-filename dump, which is what the claim is about. READ THE TWO COUNTS, NOT AN EXIT CODE: bare-declfilename must be NON-ZERO and suppressed-declfilename must be 0. LEG 1 IS LEG 2'S CONTROL -- without it, a run where verilator emitted nothing at all would satisfy leg 2. THE EXIT CODE IS DELIBERATELY NOT THE VERDICT, measured rather than assumed: the dump also carries UNUSEDSIGNAL, so verilator exits 1 in BOTH directions and -Wno-DECLFILENAME does not make -Wall clean; it removes exactly one artifact. DATED OBSERVATION per 0114: on 2026-08-29 this read bare 3, suppressed 0."
evidence: docs/tasks/VOLUME-DATA-LOCALITY.md; docs/tasks/STRUCTURED-EMISSION-EXPANSION.md (repeated probe invocations)
---

`DECLFILENAME` fires when a module's name does not match its containing file's name. Any probe
that writes generated RTL to a **fixed** filename (`dump.sv`, `probe.sv`, a sandbox scratch path)
therefore trips it on every run, regardless of what the generator emitted.

**Pass `-Wno-DECLFILENAME` for fixed-filename probes.** It is an artifact of where the file was
written, not a property of the RTL.

This matters because of ANVIL's standing rule that **a downstream tool rejecting a generated file
is a generator bug**. That rule is only useful if the warning set is free of filename artifacts —
otherwise the one warning that *is* a real defect arrives in a bucket everybody has learned to
ignore. Corpus runs written under `--out` use per-module filenames and do not need the flag.
