# Per-topic visual study guides (PDF)

How the revision documents in `STUDY/<NN>_<Course>/<NN> - visual study notes.pdf` are built: one
cover, then one page per topic, produced from the markdown notes and nothing else.

## Why this shape

The user asked for material that is *easy to study*: a plain explanation, something visual, and what
matters for the exam, per topic. Markdown notes are the working source; the PDF is the artefact.
Never present a `.md` as the deliverable.

## Page anatomy (all six, every page)

1. **Number + title** — `07 · <topic title>`, plus `topic 7 of 33` so progress is visible.
2. **Takeaway bar** — amber strip carrying the single most important sentence (the note's first key
   idea). This is what you read the night before.
3. **"In plain words"** — the note's summary, then 3-4 further key ideas as bullets. Trim, do not
   paraphrase loosely: the wording is what the student will reproduce.
4. **"Say it precisely"** — definitions in a tinted right-hand box, so a page can be self-tested by
   covering the left column.
5. **"Numbers to quote"** — formulas, thresholds, values pulled from the note's `Formulas and rules`
   and `Numbers and facts mentioned` sections. This is the part examiners actually mark.
6. **Idea map** — the topic in a filled centre box with 2-6 sat ellite chips, drawn with reportlab
   primitives (`roundRect`, `line`, `drawCentredString`); no image files, no matplotlib dependency.
7. **"Check yourself"** — 3-4 questions from the note's `Review` section.

The cover carries: how to use the pages, what that course rewards (one line, from its manual), and a
two-column contents list of every topic.

## Extraction rules (these caused real defects)

- **Section regex must tolerate either bullet style.** Some notes write `- question`, others
  `1. question`; parse with `^(?:-|\d+[.)])\s+` or the self-test silently disappears from every page
  of that course.
- **Skip stubs by body length, not by summary length.** Strip the title, `Source:`, blockquote and
  heading lines, then keep the note only if what remains is over ~400 characters. Filtering on the
  `Summary` string drops notes that put everything in `Key ideas` or `Examples`.
- **Prettify slug titles.** A note without an `# H1` yields `course-organisation-and-assessment`;
  detect an all-lowercase slug and title-case it before printing.
- **Map non-Latin-1 glyphs to ASCII.** reportlab's base-14 fonts have no `² ³ √ ≤ ≥ → − β λ μ ∑ ×`;
  they print as empty boxes while text extraction looks fine. Translate before drawing
  (`²`→`^2`, `√`→`sqrt`, `<=`, `->`, `-`, `beta`, `lambda`, `mu`, `sum`, `x`) and strip anything
  else outside ASCII.

## Layout and overflow

- One page per topic is a hard constraint: cap the summary (~700 chars), 4 bullets, 3 definitions,
  4 numbers, 3 questions, and give the map 44 mm of height. Anything longer spills a fragment onto
  the next page.
- Trust the artefact, not the code: after building, `pdfinfo` page count must equal `1 + topics` for
  every course, and two or three rendered pages must be looked at — layout problems do not appear in
  extracted text.
- Truncation is visible, so truncate deliberately: `textwrap.shorten(..., placeholder="...")` on
  bullet and chip text, and never on a formula that a student must reproduce.

## Regenerating

```bash
~/.hermes/cache/scratch/pdfvenv/bin/python 06_AGENT_WORK/scripts/build_visual_guides.py
```

The generator reads notes from `STUDY/<course>/notes/` when they are still there, and falls back to
`06_AGENT_WORK/sources_md/<course>/notes/` once the tree has been made PDF-first — keep both paths
working, because the fallback is the normal state after a PDF-first pass.
