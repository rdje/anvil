---
id: a-book-sentence-carries-its-own-explanation
title: A book sentence carries its own explanation — an identifier the reader cannot resolve belongs in a marked provenance region, not in the argument
answers:
  - "may the book cite a task-tree leaf id or a decision record number"
  - "where does provenance go in a book chapter"
  - "what is a provenance region in the mdbook"
  - "what form does a book provenance region take"
  - "may the book link to github"
  - "does a book chapter need the task trees to be understood"
  - "why does the book not cite UNUSED-BITS-OF-SIGNAL.3 in prose"
  - "does removing identifiers make book prose clear"
date: 2026-11-06
status: accepted
tags: [decision, docs, book, mdbook, explanation, provenance, owner-report, honest-limits]
evidence: docs/decisions/0046-book-never-links-outside-book-src.md (the ruling this one extends, including the rejection of absolute GitHub URLs as its option B); docs/tasks/BOOK-EXPLAINS-ITSELF.md (the measured class and the owner's report); book/src/by-construction.md (the worked example, with the region at its end); book/book.toml (git-repository-url is empty, the setting 0046's option B rests on)
reverify: "mkdir -p .cache/scratch; sed '/<!--provenance-->/,$d' book/src/by-construction.md > .cache/scratch/0128-prose.txt; echo prose-lines=$(wc -l < .cache/scratch/0128-prose.txt); echo ids-in-prose=$(grep -cE '[A-Z]{3,}[A-Z0-9-]*[.][0-9]|(^|[^0-9A-Za-z_.,/-])0[0-9]{3}([^0-9A-Za-z_-]|$)|github[.]com' .cache/scratch/0128-prose.txt); echo closing-fence=$(grep -cF '<!--/provenance-->' book/src/by-construction.md); rm -f .cache/scratch/0128-prose.txt   # EVERY LEG IS BEFORE THIS COMMENT. Expect ids-in-prose=0 over a prose-lines denominator in the hundreds, and closing-fence=1. Scope is the one repaired chapter. The whole-book count and its ratchet are BOOK-EXPLAINS-ITSELF.2's and this field does not stand in for them."
---

# 0128 — A book sentence carries its own explanation

- Date: `2026-11-06`
- Status: accepted
- Owning tree: `BOOK-EXPLAINS-ITSELF.1`
- Extends: [`0046`](0046-book-never-links-outside-book-src.md)

## Context

The owner reviews the book, not the code, and reported: *"I do not understand your findings."* A
census at `BOOK-EXPLAINS-ITSELF.0` then found that 16 of the book's 30 chapters lean on task-tree
leaf ids and decision-record numbers, which a book reader has no way to resolve.

`0046` settled the **form** of an outward reference: name a repo-root file in backticks, and never
link out of `book/src`. It did not ask whether the reference explains anything. A filename at least
names a file the reader can open. A leaf id is an index into a tracking system the book never
introduces, and a sentence that leans on one has handed its explanation to somewhere the reader
cannot go.

Repairing `by-construction.md` showed the class is wider than ids. That chapter held two absolute
GitHub links, which is the form `0046` rejected as its option B. `BOOK-LINK-TARGETS` does not see
them, because they do not escape `book/src` by path. It also held whole paragraphs of a finding's
history told in the first person of the repository: *"two earlier guesses in this paragraph were
wrong"*. That narrative reads naturally to whoever wrote it and answers nothing a reader asks.

## Decision

**Explanatory prose in `book/src` stands on its own.** A reader who has read no task tree and no
decision record must be able to tell what was found, what it means and what was decided.

**Provenance is kept and it moves.** Where a claim came from is worth having, so it goes in a marked
region at the end of the chapter, under a visible heading:

```markdown
## Provenance

<!--provenance-->
For maintainers. Nothing above depends on these references.

- The attribution: `SOME-TREE.3`, decision `0120`.
<!--/provenance-->
```

The fence is an HTML comment on its own line, so mdBook renders nothing for it. `ENUMERATION-PARITY`
fences use the same form, which also makes the region exact for the check `.2` adds.

**Three things leave the argument, and one stays.**

| in chapter prose | ruling | why |
| --- | --- | --- |
| a task-tree id, with or without a leaf (`SOME-TREE`, `SOME-TREE.3`) | provenance only | it resolves only inside the repository |
| a decision-record number (`0120`) | provenance only | same |
| an absolute link to the repository's host | not at all | `0046` option B |
| a source or script name (`src/gen/module.rs`) | stays | `0046`'s form: a reader can open it, and it is the thing being discussed |

**State the finding, not the journey.** Conclusion first, in the book's own vocabulary. A correction
to an earlier claim becomes the corrected claim. If the wrong version teaches something, say what it
teaches in terms of the subject, and leave the account of who believed it to the record.

**Plain dates stay.** *"Measured on 2026-08-30"* tells a reader how old a number is and needs nothing
resolved.

## Rejected alternatives

- **Define the ids in a glossary chapter.** That gives the reader a map to a tracking system they
  have no reason to use, and every sentence still hands its explanation away.
- **Keep ids inline but make them links to the host.** `0046` already refused this form, and the
  link would land the reader in a task file written for a different audience.
- **Delete the citations and stop there.** It shrinks the count and leaves the sentence that leaned
  on the citation no clearer. `.3`'s acceptance names this as the failure to watch for.

## Consequences

- `book/src/by-construction.md` is the worked example. Its findings section is rewritten and now
  ends in a provenance region.
- A count over the book can now tell a compliant citation from a breach, which is what lets `.2`
  ratchet it.
- Records and task files keep citing freely: they are read inside the repository, where these ids
  resolve.

## Honest limits

- **This removes a crutch. It cannot make prose clear.** A sentence that is unreadable without
  citing anything is invisible to every mechanism this tree installs. The only oracle for clarity is
  a reader, which is why this tree opened on a report and why the worked example went to two readers
  with no context. What they found is in the owning leaf, and it is the best evidence for this limit:
  the id-free draft still contradicted itself and still had a hole in one argument.
- **The rule's assumption is a judgement.** It holds that a reader is better served by a
  self-contained sentence plus an unobtrusive citation than by a sentence leaning on the citation.
  Nothing here measures that.
- **Not all prose is in scope.** `USER_GUIDE.md` is also read outside the repository, and this ruling
  does not reach it. Widening before the book's backlog drains would be scope invented, not found.
