# Authoring study notes from course material

One note per source document, in `knowledge/courses/<slug>/notes/`, written
from the extracted text in `knowledge/courses/<slug>/text/`. Worked example:
the UHasselt transport courses reached 88 notes / ~50k words this way, at
500–1000 words per note.

## Note format (fixed — match it exactly)

```markdown
# <specific title, not the filename>

Source: knowledge/courses/<slug>/text/<original-name>.txt

> <one verbatim sentence from the source>

## Summary

<2-4 sentences: what this source covers and its central argument>

## Key ideas

- one idea per bullet, specific and technical, no filler

## Definitions

- **Term:** one-line definition drawn from the source

## Formulas and rules

- the actual equations / thresholds / standards with symbol meanings
  (omit the heading only if the source genuinely has none)

## Connects to

- [[other-note-slug]] - one line on the relation

## Review

- 3-5 questions answerable from the note alone
```

File name is a kebab-case slug of the title. Cross-links use `[[slug]]` and
must resolve to a real file in the same course. Diagram-only content becomes
an explicit `Gaps: ...` line — never invented prose.

## Fan-out prompt skeleton (one worker per course)

State all of this in the child's context; children know nothing:

- absolute `text/` paths plus word counts, and the absolute `notes/` output dir
- the format block above, verbatim
- "write ONLY from the extracted text; never invent facts, numbers or formulas;
  mark diagram-only slides with a `Gaps:` line"
- per-note length band (500–900; big readings/chapters up to 1000–1200)
- which notes already exist and must not be touched
- "before writing, check the existing notes for this topic: the same deck is often re-posted under a
  different lesson number (`Les2`/`Les3`), so a 'new' lesson can be a near-verbatim duplicate. If it
  is, report `skipped as duplicate of <slug>` instead of writing a second copy — but read it first,
  because a duplicated deck frequently carries one genuinely new section, and that section still
  needs its own note scoped to just the new material"
- expected note count, and "report absolute paths and word counts"

Ask for ~14 notes per worker at most; a 20k-word book chapter is condensed to
its modelling logic, assumptions and equations, not summarised page by page.

## Verification (run before reporting the batch)

```python
import glob, os, re
for f in glob.glob(f"{base}/*/notes/*.md"):
    t = open(f, encoding="utf-8", errors="replace").read()
    heads = [h for h in ("## Summary", "## Key ideas", "## Review") if h in t]
    src = re.search(r"^Source:\s*(\S.*)$", t, re.M)
    ok_src = src and os.path.exists(os.path.join(ROOT, src.group(1).strip()))
    quote = any(l.strip().startswith("> ") for l in t.splitlines()[:8])
    if len(heads) < 3 or not ok_src or not quote:
        print("BAD", f, heads, ok_src, quote)
```

Then spot-check substance, not just shape: pick 2–3 distinctive numbers or
terms from the note and grep them in its source text (e.g. sight-triangle
150/50 m, a case-study euro figure, a meta-analysis percentage). A note that
passes the shape check but fails the number check is fabricated — delete it
and redo that source.

Expect pre-existing notes from earlier sessions to fail the `Source:` check
when they cite a portal URL instead of a `text/` file. Those are legacy, not
regressions: report the new batch separately and leave them alone unless asked
otherwise.
