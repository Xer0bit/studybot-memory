# Finding the tasks a lecturer states inside a recording

Students lose marks on things said only in a video: "form your groups", "the session is moved to
next week", "your presentation is due", "read the full study manual", "only the ANS scratch paper is
permitted". The transcript makes these findable in seconds — but a recording is not authoritative on
its own, so the workflow has two columns: what the recording says, and what the course document says.

## Procedure

1. **Get a transcript first** (`references/lecture-transcription.md`). Never listen through a video
   to find tasks; whisper runs ~8x realtime and the text is searchable afterwards.
2. **Scan, don't read.** `scripts/scan_recording_tasks.py <dir>` prints every sentence carrying a
task cue, tagged by cue class, per file. Point it at the transcripts folder of the course tree
   (`STUDY/<NN>_Course>/transcripts`) or at a flat directory.
3. **Reconcile every hit against that course's study manual** — `text/` already holds the manual's
text if the extraction step ran. Three outcomes, and all three are worth writing down:
   - manual agrees → a real task; give it an owner, a date and a place in `assignment/`;
   - manual contradicts → the recording is describing the other track (see below); record both;
   - manual silent → treat as advice ("read the manual", "no textbook, slides are key"), not a task.
4. **Write the findings into `_00_shared/` as a quoted register**, one block per course, each item
   quoting the sentence and naming the transcript file it came from. A future reader must be able to
   check you without re-running anything.
5. **Keep a video inventory beside it**: per course, which lectures exist as files, which are
   Kaltura/LTI-only, and which have transcripts. That table is what stops "all lectures covered"
   from being said when most are still players.

## Cue classes that actually fire

| Cue | What it catches |
|---|---|
| assignment · paper · portfolio · presentation | deliverables announced verbally |
| deadline · due · submit · upload · by <day> | dates, submission portals |
| group · team · partner | group formation, seating, contribution rules |
| prepare · exercise · work session · worksheet · workbook | what to bring to a session |
| read · chapter · slides · manual | pre-reading, where the real content lives |
| bring · download · install · open | tools and materials for the next session |
| you have/need/must/should · make sure · don't forget · remember to | imperatives wrapped in speech |

Class recordings are informal: the same cue set also fires on "you have to play with my life to
reach the bus stop". Expect noise — the reconciliation step is the filter, not the regex.

## The track trap — the one that costs real work

The Intelligent Solutions distance-learning course opens with a course video that says the
presentation must be submitted, and gives a date. The study manual splits the cohorts explicitly:
regular students are scored on class interaction 10% + presentation 20% + practical 10% + written
exam 60%, while distance-learning students are scored on a written evaluation during the teaching
period 50% + a written exam 50% — **no presentation at all**.

Generalise it: any recording that mixes audiences (a campus lecture recorded for DL students, an
intro that reuses last year's slides, a step-by-step walkthrough of "the assignment") can import
requirements that do not exist in the student's track or year. The manual wins; quote both and let
the student see the conflict instead of choosing silently.

## Deliverable

`_00_shared/05 - Tasks mentioned in recordings.md` (+ PDF) holds the register, and
`_00_shared/06 - Video inventory.md` holds coverage. Both are generated from files on disk, never
from memory of a video.
