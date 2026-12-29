# The study tree — one folder per course, everything in it

The user wants the study material "well arranged, with course name" — not scattered across
`study/materials`, `knowledge/courses` and `study/assignments`. Keep one tree and keep it current.

```
~/Desktop/StudyBot/STUDY/
  README.md  README.pdf      what is inside, the rules the tree follows, totals
  INDEX.md   INDEX.pdf       generated from the tree, never hand-written from memory
  00_START_HERE/             documents only — nothing generated lives here
    00 - Deliverables and deadlines.pdf
    01 - Assignments workplan and references.pdf
    02 - Course-by-course briefing.pdf
    03 - Study material links.md
    04 - Progress snapshot (old).pdf
    05 - Tasks mentioned in recordings.md / .pdf
    06 - Video inventory.md / .pdf
  01_Behavioural_Interventions_DL/   …through 05_Transport_Modelling_DL/
  06_AGENT_WORK/             the automation and everything it produced
    automation/  controller.py, mark_run*.py, step.sh
    scripts/     extraction, deck build, PDF render, tree arrangement, task scanner
    logs/        marking.log, audit results, portal content tree, download logs, harness log
    database/    studybot.db, plan.json, session-plan.md, progress.md
    reports/     materials report, bundle sent to the contact, render checks
    screenshots/ proof captures (e.g. the expired-session sign-in page)
```

Keep `00_START_HERE` for documents a human reads and `06_AGENT_WORK` for machine artefacts — a
start-here folder that also holds a database and scripts stops being readable. **Credentials never
go into the tree**: no `cookies.json`, no tokens, no phone numbers, no `send_*.py` scripts that embed
a destination number.

Each course folder uses the same vocabulary, so the location of a thing is predictable without
looking:

| Subfolder | Contents |
|---|---|
| `guides/` | that course's study manual (rules, assessment, schedule) — convert a `.docx` manual to PDF so all five read the same way |
| `notes/` | one markdown note per topic, the actual study output |
| `text/` | text extracted from PDFs / pptx / audio transcripts — what notes are written from |
| `materials/` | the official downloads, **original Blackboard folder tree preserved** |
| `transcripts/` | whisper transcripts of recorded lectures |
| `audio/` | extracted lecture audio, for re-transcription |
| `files/` | individual files pulled from the portal during study |
| `assignment/` | only where graded work exists: brief, worked example, our draft, the deck |

Each course folder also gets a short `README.md` — course code, assessment weights, deadline, one
line on where the work stands, and the subfolder table. It is the first file opened inside a course,
so it answers "what is graded here" without opening the manual.

## Building it without duplicating gigabytes

Copy small files, **hard-link** anything ≥ 1 MB:

```python
size = os.path.getsize(src)
if size >= 1_000_000:
    try:
        os.link(src, dst)      # same inode, no extra disk, edits by rewrite stay local
        return
    except OSError:
        pass                       # different filesystem -> fall through to a copy
shutil.copy2(src, dst)
```

Two consequences to state to the user rather than discover:

- **`du -sh` on the new tree reports the whole size even though nothing was duplicated** — the same
  inodes are counted once per tree. Check `df -h /` before and after instead: free space must not
  move. Say "hard links, no extra disk", not "copied 3.8 GB".
- **Never delete or move the originals** in the same pass. The tree is a working view; keeping
  `study/materials` and `knowledge/courses` intact is what makes the reorganise reversible.

Prefix the course folders with numbers (`01_`…`05_`) so the order is the order the courses are worked
in, and name shared files with a numeric prefix (`00 - …`, `01 - …`) so they sort in reading order.

## Verify with counts, not by looking

A reorganise is the one task where silent data loss is easy, so reconcile before reporting:

```bash
# notes, materials and transcripts: source vs tree
ls knowledge/courses/*/notes/*.md            | wc -l    # source
ls STUDY/*/notes/*.md                        | wc -l    # tree
find study/materials -type f | wc -l                    # 81 for the five courses
find STUDY/*/materials -type f | wc -l                  # must match
ls transcripts/*.txt | wc -l                            # transcribed lectures
```

Report the pairs (127/127, 81/81, 6/6) — a bare file total invites the question of what was dropped.

**Totals do not prove a named file survived.** After any rebuild, check the specific artefacts you
expected by name — each course's briefs and worked example, the drafts, the deck — because a total
can stay correct while one 24 MB file silently disappears between the source and the tree. Hard links
make that easy to misread: `rmtree` of the copy drops one link and leaves the source intact, so the
bytes only vanish if something also removed the source. When a file has gone, say so, name where it
came from (the portal item), and re-fetch it; never quietly re-report the count as if nothing is
missing.

## Relaxing an already-built tree: arrange in place, never rebuild

When the tree only needs to *grow* (a new section, a renamed folder, extra documents), move things:
`os.rename` for a rename, copy-then-`rmtree` only on the emptied source. Starting with
`shutil.rmtree(DEST)` to re-derive it is how hand-written files die.

- **Merge, then delete the source.** Renaming `_00_shared/db` → `06_AGENT_WORK/database` leaves *two*
solid folders when you copy instead of merging; a final `ls` then shows `db/` and `database/` with the
same four files. Walk the old folder, place each file where it belongs, then remove the old one — and
re-list the parent afterwards to prove no stray sibling survived.
- **Regenerate every count-bearing document last.** The `README`/`INDEX` written by an earlier pass
still holds the old numbers (a start-here folder reporting 24 files when it holds 9). After the final
move, rewrite those documents from the tree itself, then render their PDFs — never carry numbers over
from the previous run.
- **Re-run the counted comparison after the arrival, not before.** Moving sections around does not
change `notes`/`materials` totals; re-running the three source-vs-tree counts plus a named list of
shared documents is what catches a merge that dropped a folder.

## Re-running the reorganise without losing anything

The rebuild script is the one thing here that can destroy material, because the honest first line is
`shutil.rmtree(DEST)`. Three rules make a re-run safe:

- **Assert every source path exists; never `if os.path.exists(s): place(...)`.** A path that is
  silently skipped is how four shared documents went missing while the run still printed
  "placed 14 shared files" and exited 0 — the list had `study/` prefixed twice (`study/` + 
  `study/File.pdf`) so those entries resolved to nothing. Resolve, assert, then copy; abort on the
  first miss.
- **Treat authored files as outside the generated area.** The index, the task register, the video
  inventory and the `tools/` scripts are written by hand, not derived from a source directory, so a
  rebuild that wipes the tree deletes them. Either move them to a sibling folder the generator never
  touches, or make the rebuild per-course and idempotent instead of a full rmtree.
- **Verify the shared folder too, not only the three counted categories.** `notes`, `materials` and
  `transcripts` matching source counts says nothing about `_00_shared`, which is exactly where the
  loss happened. List the expected shared documents by name and check each one is present and non-zero
  before reporting counts.

## Generate the index from the tree

Walk the tree in python, sum files and bytes per course, and emit `INDEX.md` from those numbers; do
not type the counts. Then render it with the `pdf` skill's `scripts/md_to_pdf.py`, look at page 1,
and fix the markdown until it reads cleanly.

Markdown trap: the renderer joins consecutive non-empty lines into one paragraph, so a per-course
block written as a heading line followed by an indented detail line collapses into a single run-on.
Use **one bullet per course** with everything on that line instead:

```markdown
- **01_Behavioural_Interventions_DL** — 95 files, 2 GB — 47 notes · 17 text · 12 materials · 1 transcript · 4 audio · 5 files · 8 assignment
```

A 4-column table of long folder names also breaks: the first column is forced wide enough to
hyphenate `..._Tran sportation_DL`. Bullets avoid both problems.

## PDF-first finish — the state the user actually wants

Markdown is the working source, never the deliverable. Once the content is written, finish the tree
in one pass:

1. Render every hand-written document to PDF: course READMEs, the index, the task register, the video
   inventory, briefings, drafts. `scripts/md_to_pdf.py` in the `pdf` skill does headings, bullets,
   quotes and pipe tables.
2. Move every `.md` into `06_AGENT_WORK/sources_md/<course>/…`, mirroring the tree, so regeneration
   still works and the visible folders stay PDF-only.
3. Point generators at the archive: the visual-guide builder must read `sources_md/<course>/notes/`
   when `STUDY/<course>/notes/` no longer holds markdown, or it silently produces zero topics.
4. Verify with `find . -name '*.md' -not -path './06_AGENT_WORK/sources_md/*' | wc -l` returning 0,
   then regenerate `README.pdf` and `INDEX.pdf` so their numbers describe the PDF-first tree.

## What the user reads first

`INDEX.pdf` page 1 must answer, without scrolling: what the five folders are, what each subfolder
means, the checked counts, and the order to work in. Put the two live assignments at the top of the
"order to work in" list with their deadlines, and close with the standing line that nothing has been
submitted to Blackboard.
