#!/usr/bin/env bash
#
# scripts/check_markdown_tables.sh — the TABLE-RENDER-FIDELITY doctrine.
#
# DOCTRINE_ENFORCEMENT.md §4 (contract) / §10 (registry). Registered by
# OVERFLOW-DESTINATION-INSTRUMENTATION.7 on the defect .6 measured.
#
# WHAT IT CATCHES, AND WHY IT IS NOT A STYLE RULE. In a GFM table the row is split
# on unescaped `|` BEFORE inline parsing — so a code span gives a pipe no
# protection — and the spec then says cells beyond the header's column count are
# IGNORED. A row that over-splits therefore loses the tail of its content from
# EVERY rendered page while the source still shows it. Nothing marks the gap: the
# text is visible to the author, absent for the reader, and no size, link or
# spelling check can see it.
#
# THIS IS NOT A HYPOTHETICAL. Measured tree-wide at .6 over 243 tracked *.md
# (394 tables, 2,310 data rows): 36 malformed rows silently dropped 57,283
# rendered characters, including 5 cells that were a row's own link to its detail
# file. The worst single case — CODEBASE_ANALYSIS.md's 24,990-byte line, cited by
# three leaves and by decision 0040 as a SIZE exhibit — was dropping 97.0 % of
# itself. It was not too long to read; it was never rendered.
#
# WHY A NINTH DOCTRINE RATHER THAN AN ASSERTION INSIDE AN EXISTING ONE. The
# feedback_full_factorization rule forbids a SECOND registered mechanism for a job
# that already has one — which is why .3 put MEMORY.md's byte cap inside
# check_memory_architecture.sh rather than registering a doctrine of its own:
# MEMORY-ARCH already owned that file's size. Here no registered doctrine owns
# markdown WELL-FORMEDNESS. MEMORY-ARCH and README-GROWTH own the SIZE of two
# named files; ENUMERATION-PARITY owns declared list pairs; the rest own staging,
# paths and citations. The subject is unowned, the check is deterministic and
# repo-wide, so it registers as its own doctrine.
#
# WHY IT IS ESCAPE-AWARE AND FENCE-AWARE, both learned the hard way at .6:
#   * A naive `|` count flagged 8 rows in docs/TASK_TREE.md where 5 were real —
#     three used the correct `\|` idiom. A checker that cannot tell the escaped
#     form from the bare one reports something plausible instead of failing.
#   * The fact card .6 wrote DEMONSTRATES a broken row inside a ```markdown fence.
#     A fence-blind scan would make the documentation of the defect the gate's
#     first false positive.
#
# WHY ONLY "MORE CELLS THAN THE HEADER" FAILS. A row with FEWER cells is padded
# with empty cells by the spec: it may look untidy, but nothing is lost. This gate
# is about CONTENT LOSS, not tidiness, so it stays silent on short rows — a gate
# that also cried wolf on those would be argued with instead of obeyed.
#
# ── THE SECOND ASSERTION: A ROW THAT IS IN NO TABLE AT ALL ────────────────────
# Added by MARKDOWN-TABLE-CONTINUITY.4. The assertion above asks whether a row
# OVER-SPLITS — a row that IS in a table, carrying cells the renderer drops. This
# one asks the PRIOR question: is the row in a table at all?
#
# A GFM table ends at the FIRST LINE THAT IS NOT A ROW. A blank line ends it; so
# does any other block. Every `|`-line after that is not a row: it renders as a
# paragraph with the pipes VISIBLE, or — when the block it follows is a blockquote
# paragraph — LAZY CONTINUATION pulls it INTO the quote, so the content lands
# inside a quotation it was never part of. `mdbook build` exits 0 on both and
# GitHub renders both without complaint.
#
# MEASURED AT .1, and the headline is where it was found: 33 such rows across 4
# tracked *.md carrying 36,458 bytes that reach no rendered table — FIVE of them
# DOCTRINE_ENFORCEMENT.md §10's own live registry, so ten registered doctrines
# went in and five came out as literal pipe-text, three of those absorbed into a
# blockquote about negative controls. This very doctrine's row was one of the five
# that never reached a page.
#
# WHY IT IS AN ASSERTION HERE RATHER THAN AN ELEVENTH DOCTRINE, and the
# feedback_full_factorization test was applied rather than waved through — in the
# OPPOSITE direction to the header note above, which is the point. When this file
# was written no registered doctrine owned markdown well-formedness, so it
# registered on its own. It owns that subject NOW, and a row outside a table is a
# well-formedness defect found by a parser that is ALREADY walking every table in
# the tree to compute the header width. A second script would be a second
# mechanism for one job. This is the same call ENUMERATION-PARITY's pair 5 made
# (subject already owned ⇒ extend) rather than the one TABLE-RENDER-FIDELITY
# itself made (subject unowned ⇒ register).
#
# THE CONSEQUENCE OF THAT CALL IS PAID, NOT NOTED: scripts/markdown_table_-
# continuity_census.py — .1's locator, tracked three commits earlier — is DELETED
# here rather than kept beside this check. It implemented the same predicate, and
# decision 0033's preferred rung is to remove a copy (R1), not to keep it in sync
# forever. Nothing is lost: the failure output below prints the same file, line
# and byte figures the census printed.
#
# WHY THE ORPHAN SCAN IS `^\s{0,3}\|` WHERE THE TABLE SCAN IS `^\s*\|`. Four or
# more leading spaces is an INDENTED CODE BLOCK, so such a line is not a row and
# flagging it would cry wolf on a pseudo-table someone wrote as an example. The
# table-start scan is left as it was: widening a detector that already passes is
# how a gate's existing verdicts change without anyone deciding they should.
#
# A ROW INSIDE A BLOCKQUOTE (`> | a | b |`) IS OUT OF SCOPE, stated rather than
# discovered later (§9). Supporting it means re-implementing lazy-continuation
# stripping, and this assertion exists to find rows that ESCAPED a table, not to
# model quoted ones. Measured at .1: zero such rows exist in the tree.
#
# BOTH ASSERTIONS ARE NEGATIVE-CONTROLLED by scripts/control_markdown_tables.sh —
# a CONSTRUCTED FIXTURE (decision 0047 rung R1: no substitution to mis-apply, so
# the trap of a control that never ran cannot occur). It proves each fires on its
# own defect and, just as importantly, that both stay SILENT on the near-misses —
# a fenced pseudo-table, an indented one, a short row, an escaped pipe.
#
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "${ROOT}"

note() { printf '[md-tables] %s\n' "$1" >&2; }
ok()   { printf '[md-tables] ok: %s\n' "$1" >&2; }

# Tracked *.md only: untracked scratch files are not part of the rendered docs,
# and a gate must run after `git add` to see newly staged content.
mapfile -t FILES < <(git ls-files '*.md')

if [ "${#FILES[@]}" -eq 0 ]; then
  note "FAIL: no tracked *.md found — the check would pass vacuously."
  exit 1
fi

report="$(perl -CSD - "${FILES[@]}" <<'PERL'
use strict; use warnings;

# Count the separators GFM would honour: a `|` preceded by an ODD number of
# backslashes is escaped and is content, not a cell boundary.
sub seps {
  my $s = shift; my $n = 0;
  for my $i (0 .. length($s) - 1) {
    next unless substr($s, $i, 1) eq '|';
    my $b = 0; my $j = $i - 1;
    $b++, $j-- while $j >= 0 && substr($s, $j, 1) eq "\\";
    $n++ unless $b % 2;
  }
  return $n;
}

my ($files, $tables, $rows, $bad) = (0, 0, 0, 0);
my ($orph, $orph_bytes) = (0, 0);
for my $f (@ARGV) {
  open my $fh, '<:encoding(UTF-8)', $f or next;
  my @L = <$fh>; close $fh; chomp @L; $files++;

  # Mark fenced code blocks; a table drawn inside one is an example, not a table.
  my @fence = (0) x scalar(@L); my $in = 0;
  for my $i (0 .. $#L) {
    if ($L[$i] =~ /^\s*(```|~~~)/) { $in = !$in; $fence[$i] = 1; next }
    $fence[$i] = $in;
  }

  # Which lines genuinely belong to a table — header, delimiter and rows. Filled
  # by the same walk that computes the header width, so the two assertions can
  # never disagree about where a table starts and stops.
  my @intbl = (0) x scalar(@L);

  for (my $i = 0; $i <= $#L; $i++) {
    next if $fence[$i];
    next unless $L[$i] =~ /^\s*\|/
             && defined $L[$i+1] && !$fence[$i+1]
             && $L[$i+1] =~ /^\s*\|[\s:-]*-{2,}/;
    my $hdr = seps($L[$i]); $tables++;
    $intbl[$i] = $intbl[$i+1] = 1;
    my $k = $i + 2;
    while (defined $L[$k] && !$fence[$k] && $L[$k] =~ /^\s*\|/) {
      $rows++; $intbl[$k] = 1;
      my $n = seps($L[$k]);
      if ($n > $hdr) {
        $bad++;
        my @c = split /(?<!\\)\|/, $L[$k], -1; shift @c; pop @c;
        my $drop = 0;
        for my $q ($hdr - 1 .. $#c) { $drop += length($c[$q]) if $q >= 0 }
        printf "BAD\t%s\t%d\t%d\t%d\t%d\n", $f, $k + 1, $n - $hdr, $hdr - 1, $drop;
      }
      $k++;
    }
    $i = $k - 1;
  }

  # A line that reads as a table row and is in no table. `^\s{0,3}` and not
  # `^\s*`: four leading spaces make an indented code block, not a row.
  for my $i (0 .. $#L) {
    next if $fence[$i] || $intbl[$i];
    next unless $L[$i] =~ /^\s{0,3}\|/;
    $orph++; $orph_bytes += length($L[$i]);
    my $t = $L[$i]; $t =~ s/^\s+//; $t = substr($t, 0, 64);
    printf "ORPH\t%s\t%d\t%d\t%s\n", $f, $i + 1, length($L[$i]), $t;
  }
}
printf "SUM\t%d\t%d\t%d\t%d\t%d\t%d\n", $files, $tables, $rows, $bad, $orph, $orph_bytes;
PERL
)"

summary="$(printf '%s\n' "${report}" | awk -F'\t' '$1=="SUM"{print $2, $3, $4, $5, $6, $7}')"
read -r n_files n_tables n_rows n_bad n_orph n_orph_bytes <<<"${summary}"

if [ -z "${n_orph_bytes:-}" ]; then
  note "FAIL: the scanner produced no summary line — treat as a broken gate, not a pass."
  exit 1
fi

if [ "${n_orph}" -ne 0 ]; then
  printf '%s\n' "${report}" | awk -F'\t' '$1=="ORPH"{
    printf "[md-tables] FAIL: %s:%s reads as a table row but is in NO table — %s bytes reach no page.  %s\n", $2, $3, $4, $5 > "/dev/stderr" }'
  note ""
  note "  A GFM table ends at the FIRST LINE THAT IS NOT A ROW — a blank line ends it,"
  note "  and so does any other block. Every | line after that renders as a paragraph"
  note "  with the pipes VISIBLE; and if the block it follows is a blockquote paragraph,"
  note "  lazy continuation pulls it INTO the quote. mdbook build exits 0 on both."
  note ""
  note "  Fix: make the rows contiguous. Read the source first — the two candidate"
  note "  repairs look identical and are not. Check the PIPE ARITHMETIC: a row above"
  note "  that does not close plus an orphan that DOES is ONE ROW that was split, and"
  note "  the repair is a REJOIN. Otherwise a block was pasted into the table and the"
  note "  repair is to MOVE it out. Getting this backwards relocates the defect."
  note ""
  note "  Then prove BOTH surfaces: the word multiset unchanged against HEAD, and the"
  note "  rendered <tr> count going up by exactly the number of rows repaired."
  note ""
  note '  A row inside a ``` fence, or indented 4+ spaces, is an example and is silent.'
  note ""
  note "  Scanned ${n_files} tracked *.md, ${n_tables} tables, ${n_rows} data rows;"
  note "  ${n_orph} orphaned row(s) carrying ${n_orph_bytes} bytes."
  note "TABLE-RENDER-FIDELITY breached — commit blocked. See"
  note "docs/tasks/MARKDOWN-TABLE-CONTINUITY.md (.1 measured it, .4 gated it)"
  note "and docs/knowledge/gfm-table-ends-at-the-first-non-row-line.md."
  exit 1
fi

if [ "${n_bad}" -ne 0 ]; then
  printf '%s\n' "${report}" | awk -F'\t' '$1=="BAD"{
    printf "[md-tables] FAIL: %s:%s has %s cell(s) past the header'"'"'s %s column(s) — %s rendered characters are DROPPED.\n", $2, $3, $4, $5, $6 > "/dev/stderr" }'
  note ""
  note "  A GFM table row splits on every UNESCAPED | — including inside a code span —"
  note "  and the spec IGNORES cells past the header's column count. That content is in"
  note "  the source and absent from every rendered page."
  note ""
  note "  Fix: escape the pipe that belongs to the cell's text as \\| (one backslash)."
  note "  Do NOT widen the header to absorb the split, and do NOT delete the text."
  note "  A row with FEWER cells than the header is fine — the spec pads it, nothing is lost."
  note ""
  note "  Scanned ${n_files} tracked *.md, ${n_tables} tables, ${n_rows} data rows."
  note "TABLE-RENDER-FIDELITY breached — commit blocked. See"
  note "docs/tasks/OVERFLOW-DESTINATION-INSTRUMENTATION.md (.6 measured it, .7 gated it)"
  note "and docs/knowledge/gfm-table-unescaped-pipe-drops-content.md."
  exit 1
fi

ok "${n_rows} data rows across ${n_tables} tables in ${n_files} tracked *.md render every cell, and no line outside a table reads as a row"
exit 0
