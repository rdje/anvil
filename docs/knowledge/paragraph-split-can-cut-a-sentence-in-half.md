---
id: paragraph-split-can-cut-a-sentence-in-half
title: A paragraph splitter that breaks **before** the sentence-final token cuts a sentence in half — and every instrument in the kit either cannot see it or **rewards** it
answers:
  - "my rendered paragraph starts mid-sentence"
  - "a book paragraph ends with a dangling word and the next one starts lowercase"
  - "the word-identity proof passed but the prose is broken"
  - "how do I check a whitespace-only book edit did not split a sentence"
  - "why did the prose census not catch a bad paragraph break"
  - "is a smaller worst-block number always an improvement"
  - "what proof is missing when I insert blank lines into markdown"
  - "mdbook build exits 0 on a paragraph break inside a sentence"
date: 2026-08-02
status: current
tags: [mdbook, markdown, book, live-doc, evidence, gate-quality, gotcha]
evidence: docs/tasks/BOOK-PARAGRAPH-BLOBS.md (`.3b` Findings — the four breaks `.1` shipped, and the 4-of-2,181 census that bounded them); git show df7bc6e -- book/src/architecture.md (the four `+` hunks that introduced them)
reverify: "python3 scripts/reverify_paragraph_split.py; echo leg-exit=$?; python3 scripts/reverify_paragraph_split.py --self-test; echo selftest-exit=$?   # EVERY LEG IS BEFORE THIS COMMENT, because a reverify: is ONE LINE and a shell comment runs to end of line — this card was the worst instance of that in the corpus and the repair is applied to it first. WHAT WAS BROKEN, MEASURED AT REVERIFY-EXECUTABILITY.6a BEFORE ANY EDIT: this field held the whole program inline as python3 - <<PY plus eleven literal backslash-n on one line, so the heredoc NEVER TERMINATED — pasted verbatim it consumed stdin, printed NOTHING and exited 0, where the card says it prints breaks inside a sentence: N. It is the sharpest form of the class: it does not crash, it SUCCEEDS at doing nothing. It could not have run even with a terminator: its character class was escaped for a YAML unescape no consumer here performs (.1s finding). AMENDED 2026-08-28 by REVERIFY-EXECUTABILITY.6b on the 0030 precedent, non-silently per 0056; this card prose is UNTOUCHED. THE PROMOTED PRODUCER IMPLEMENTS THIS CARD OWN SENTENCE, and restoring it changed the answer: the inline regex tested only sentence-final PUNCTUATION on the before-line, where the card names five alternatives — punctuation, table row, heading, fence, list marker — and it had no fence rule, so de-inerted as written it reports 56 hits: Rust and SystemVerilog inside code blocks, plus every ### Reproducing it heading. With the card own predicate it reports 0. DATED OBSERVATION, never an expectation (0114): 0 of 2,255 breaks across 30 chapters on 2026-08-28, beside the card own 4 of 2,181 measured at BOOK-PARAGRAPH-BLOBS.3b and repaired at .3c — the DENOMINATOR grows with the book and the STABLE CLAIM is the numerator being small and bounded, never the ratio. Read S7 and S8 of the self-test, not S1: S7 requires the fence rule to be load-bearing and S8 requires a heading to end a block, which are the two halves the inline form had lost."
---

**Splitting a wall-of-text paragraph is a whitespace edit, so it feels safe. It is not.** In
hard-wrapped source the sentence boundary you want to break at is almost never at a line
boundary, so a splitter must choose *which* line break to promote to a blank line — and choosing
the one **before** the sentence-final token leaves the rendered book with a paragraph that ends
mid-clause and a next paragraph that starts mid-clause:

```markdown
840/0 pass-fail in Verilator plus both repo-owned Yosys      <- paragraph ends here

modes). That report banks wrapper exact / reuse / …          <- next paragraph starts here
```

`BOOK-PARAGRAPH-BLOBS.1` shipped **four** of these in `book/src/architecture.md` (`df7bc6e`) —
`Yosys` / `modes).` once and `downstream tool` / `bank.` three times.

**Why nothing caught it — this is the part worth remembering.** The kit that leaf carried had four
instruments, and the defect is invisible to all four:

| Instrument | Verdict on a sentence cut in half | Why |
| --- | --- | --- |
| `prove_words_unchanged.py` | **passes** | a newline and a blank line both normalize to one space, so the word sequence is untouched |
| `book_list_signature.py` | **passes** | it watches `<li>` structure; these were `<p>` |
| `mdbook build` | **exit 0** | two paragraphs are perfectly legal markdown |
| `book_prose_census.py` | **improves** | the block got *smaller*, which is the number the leaf was trying to move |

The fourth row is the trap. **A splitter's own success metric goes up when it cuts a sentence in
half**, because worst-block size and oversized mass both fall. An instrument that rewards the
defect it should catch is worse than one that is merely blind to it.

**The check that does see it** is a source-level predicate, not a rendered one: at every blank line,
the text before must *end* a sentence (sentence-final punctuation, a table row, a heading, a fence, a
list marker) or the text after must *begin* one (capital, digit, code span, markdown marker). Run over
the whole book it gives a denominator — **4 of 2,181 breaks**, all four in one chapter — which is what
turns "the splitter has a bug" into a bounded, closable finding.

**2026-12-07 diagnostic correction.** On the same book, the previous scanner flagged six of
3,463 boundaries and the corrected scanner flagged zero. Every old hit was followed by a
standalone HTML comment that annotated the immediately following code fence. The scanner now
recognizes that form as a block start. Its paired fixture confirms that a comment followed by
prose leaves the boundary flagged. This remains an on-demand diagnostic and its findings call
for review of the rendered paragraph.

**The repair is not to delete the break.** Rejoining the sentence puts the wall of text back. Move the
break to the true sentence boundary — `…downstream tool bank.` ⟶ blank ⟶ `It also proves…` — which
preserves the word sequence (so the word proof still passes) *and* the paragraph split.

Related: [[matched-mutation-is-not-the-intended-mutation]] (a control's carrier must be checked
against the rendered artifact), and [[practice-survives-as-a-by-product-not-by-a-gate]] — nothing an
author is forced to do reports that a paragraph now begins mid-sentence.
