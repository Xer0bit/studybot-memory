# Turning lecture recordings into module notes

Use when the owner says "keep going with the course", "complete the modules",
or "write notes from the lectures". The transcripts already exist (see the
transcription path in SKILL.md); this is the writing half.

## Where the notes go

One file per **module**, named after the module, in the course's own folder:

```
STUDY/01_Behavioural_Interventions_DL/notes/Step 2 - outcomes and objectives.md
STUDY/03_Sustainable_Transportation_Policy_DL/notes/CATWOE.md
```

`notes/` is empty in every course until this is done, so "which module is next"
is answered by listing the folder, not by guessing. Write the BI steps in order
(intro, PRECEDE-PROCEED, Step 1, Step 2, Step 3); for STP write one file per
framework deck (CATWOE, STEEP, scenario planning, business model canvas, induced
demand, AI in academics).

## Structure that makes the notes useful

A summary of the recording is worth very little; the assignment is what the
owner is graded on. Every file follows the same five parts:

1. **Header line**: course and code, source file name and word count, and what
   the module is for.
2. **The tool or concept**, defined in the lecturer's own terms.
3. **The worked case the lecturer actually used**, with its numbers. This is the
   highest-value content because the assignment mirrors it: Copenhagen cycling
   for CATWOE, the Elizabeth Line for STEEP, Uber for the business model canvas,
   the child-restraint case for Intervention Mapping, 20-to-24-year-old Flemish
   males for problem statements.
4. **How to use it in the deliverable**: what the brief demands, item by item,
   and the shape of the answer (four performance objectives, three matrices,
   two scenarios, nine canvas blocks).
5. **Where students lose marks**, phrased as a prohibition.

Keep table-heavy content in markdown tables and keep the lecturer's phrasing for
definitions, since exam questions are written by the same person.

## Reading budget

Transcripts run from a few hundred to fourteen thousand words. Read in two
passes rather than one full read: the opening third carries the framing and the
worked example, the closing fifth carries the assignment requirements and the
marking warnings. The middle is usually elaboration you can skip once the two
ends are understood. For a 13,000-word lecture that is two `read_file` calls, not
five.

## What not to do

- Do not paraphrase a lecture into generic study-guide prose. If a file could
  have been written without the recording, it is not notes, it is filler.
- Do not invent citations or numbers the lecturer did not give; mark the gap.
- Do not produce notes for a module whose content is still locked on the portal.
  Say it is locked and why.
