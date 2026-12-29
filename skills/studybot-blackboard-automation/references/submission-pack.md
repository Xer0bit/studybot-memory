# The submission pack: assembling deliverables for review

Use when the ask is to prepare coursework for review rather than just draft it:
"prepare the assignment", "collect them all", "where do I check them", "make
them look like real university files".

The output is one folder the owner can open and walk through, not a pile of
files in `study/assignments/` with session-specific names.

## Layout

```
study/SUBMIT_PACK/
  <Name> - <Course> <doc>.docx      editable master (track changes, comments)
  <Name> - <Course> <doc>.pdf       rendered, verified page count
  <Name> - <Course> <doc>.md        plain source for fast retyping
  figures/                          the model and data figures, PNG
  REVIEW.md                         status index: what is due, what is missing
  WHAT_TO_CHECK.md                  line-level checklist for the owner
  REFERENCE_KEY.md                  citation slots mapped to real sources
```

Name every file with the student's first and last name: the BI brief demands it
explicitly, and STP uses `Name_STP-DL_2026-2027`.

## Canonical version first

`study/assignments/` accumulates `_final`, `_v3`, `_human`, `_DRAFT_v2`. Before
copying anything, pick one per deliverable by newest mtime that also matches the
brief's format rules, and say which one won. Two versions of the same document
in the pack is worse than a slightly older one.

## REVIEW.md

One table: deliverable, course, weight, deadline, status. Then the file list with
page and word counts, then "what is still missing and only you can supply it",
then the order to work in, then an honest assessment of which draft is strong and
which is thin. Read the deadlines out of the course's own study documents rather
than restating them from memory.

## WHAT_TO_CHECK.md

This is what the owner actually uses, so make it line-addressed:

- grep the markdown for every placeholder and list the **line numbers**
  (`grep -n "\[ref\]" file.md | cut -d: -f1`), grouped by what they are
- one bullet per defect class, naming the section it lands in
- the order to fix them, and why that order (personal reflection while the work
  is still fresh, then mechanical citations, then data, then the recording)

## REFERENCE_KEY.md

Every citation slot in a determinants/importance table gets a source that
carries the specific argument, plus a ready APA 7 entry. Two rules:

- theory papers support "this determinant matters"; they never support "speeds
  here are 62 km/h", so any factual claim about the city or the dataset cites
  the data source instead
- never invent a source to fill a slot. Say which slot is unmapped and leave it
  visible. A fabricated reference costs more than a gap.

## What stays the owner's

State it plainly in REVIEW.md, not just in chat: the recording, the personal
reflection passages, any city-specific numbers, and cost figures. A pack that
looks complete is more dangerous than one that names its holes.

## Page limits are per document

Check each rendered PDF against its own brief before calling the pack done. A
portfolio capped at 2–4 pages and a reflection capped at 3 cannot carry cover
plus contents; drop the TOC for short documents (the docx skill's
`references/academic-report-layout.md` has the per-document opt-out). Report an
overage in pages rather than shipping it quietly.
