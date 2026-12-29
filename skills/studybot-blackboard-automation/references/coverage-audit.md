# Coverage audit — is the material and the revision set actually complete?

Used when the user asks "is anything missing?", before shipping a revision set, and whenever a
course's material feels thin. The failure this prevents is the one where every check agrees with
every other check while a whole lecture sits on the portal, never downloaded.

## Order of authority

1. **The course's own study manual** — its "overview of study activities" table lists every lecture
   and work session the course promises, with the week each becomes available. The only document
   that knows what *should* exist.
2. **The portal outline** — `STUDY/<NN>_<Course>/outline.json` (title, href, status per item) and the
   REST `contents` walk. Knows what *does* exist right now.
3. **`text/`** — what was actually extracted. An `x-bb-file` href in the outline with no matching
   file in `materials/` or `text/` is a download that never happened.
4. **`notes/`** — derived from `text/`, so it can only report on what was downloaded.
5. **cards / visual guide** — derived from `notes/`. Same blindness, one level further out.

A diff between any two levels at or below 3 is a self-consistency check, not a coverage check.
Compare levels 1 and 2 against level 3.

## Procedure

```bash
cd ~/Desktop/StudyBot/STUDY
# what the course promises
for f in 0*/text/*anual*.txt; do echo "== $f"; grep -nE "Lecture [0-9]|Work Session [0-9]|[0-9]+ (theory )?lectures" "$f"; done
# what the portal has (only the courses that were dumped)
for f in 0*/outline.json; do echo "== $f"; /usr/bin/python3 -c \
  'import json,sys;[print(" ",i.get("title"),i.get("href","")) for i in json.load(open(sys.argv[1]))]' "$f"; done
# what was downloaded
for d in 0*/; do echo "== $d"; find "$d/materials" -type f | sed 's|.*/||' | sort; done
```

Then classify each promised item:

- **on disk and noted** — done.
- **promised, release week passed, absent from disk** — a real gap: pull it in, transcribe, note, card
  it, rebuild the affected book and the combined one.
- **promised, release week in the future** — not a gap. Say so with the week, or the user reads it as
  running late.

## What each UHasselt course promises (sanity anchors)

- **Behavioural Interventions** — step 1/2/3 videos (the matrices and objective wording exist only in
  the video), study manual, PRECEDE-PROCEED deck, handbook chapters 1, 4, 5, 6, the social-cognition
  paper, and the eight-submodule online module (5%).
- **Intelligent Solutions** — course intro recording, lectures 1–4 as downloadable files (`IST_Les2/3/4`
  are `x-bb-file` items, so they download fine; there is no video-only excuse), detector decks and
  workbooks, ATIS, the Bologna case, the business-case paper, the manual.
- **Sustainable Transportation Policy** — lectures 1–3, CATWOE / STEEP / scenario planning / CANVAS
  self-study decks, study manual, and a Literature folder (TUT-POL 2018, urban transport in Latin
  America, two scenario-planning papers, Osterwalder) that is **for citing in the 50% paper, not for
  cards** — leave it unextracted and say why.
- **Transport Infrastructure** — nine lectures (1–5 Pirdavani, 5–8 Peters, 9 Pirdavani) plus a
  responsive Q&A. The manual's table is the authority; the slide PDFs arrive week by week.
- **Transport Modelling** — nine theory lectures and six work sessions, book chapters 1, 2, 4, 5, 6,
  10, TAZ guidance, manual. The work sessions carry the published solutions, which are the actual exam
  practice: a course with every lecture noted and no work-session note is not done.

## Tooling pitfalls that make an audit lie

- **Card counting:** `grep -c '^## T'` also matches `## TOP TRAPS`. Anchor on `^## T[0-9]+ ·`.
- **`Source:` auditing:** never split the line on commas — book chapter filenames contain them.
  Substring-match basenames against the concatenated notes text.
- **Figure auditing:** strip whitespace and commas from both sides before comparing, or decimal commas
  and thousands separators produce false misses in bulk.
- **Empty dumps:** `knowledge/remote/marks*.json|txt` can sit at 0 bytes or `[]` after a controller
  restart. An empty dump is no data, never "nothing left"; fall back to the outline JSONs and the
  `text/` listing.
- **Duplicate sources are not gaps:** a `.ppt` and its `.pptx`/`.txt` twin, a student workbook and its
  solved twin, a briefing deck already covered by a lecture note — one topic, not three missing notes.
  State which ones you treated as duplicates before calling them covered.

## Report shape the user wants

Four labelled blocks, no percentages: *what I verified* (each with the count and how it was counted),
*real gaps* (released material missing, with what it affects), *minor* (hygiene that does not change the
deliverable), *not gaps* (with the reason). Then one line offering to close the gaps. He has been
burned by confident summaries, so the verification block is what makes the gap list trustworthy —
keep it even when it is longer than the gaps.