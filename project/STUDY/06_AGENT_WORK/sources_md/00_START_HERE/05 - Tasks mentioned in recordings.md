# Tasks the lecturers mention inside the recordings

Built by scanning the six transcripts we have, sentence by sentence, for cues like "assignment",
"deadline", "submit", "make sure", "groups", "work session", "read", "bring". Every line below is
quoted from a transcript that is on disk — nothing is inferred. Where the recording contradicts the
study manual, both are stated.

## 02 — Intelligent Solutions in Transportation_DL

**Course introduction video** (`transcripts/Introduction-to-the-course-2026---2027.txt`)
- "Your presentation should be submitted by 26th October." and "Distance learning students may
  submit a presentation with voiceover, while regular students can present live in class."
  → **Careful: this is the on-campus track.** The IST study manual splits them explicitly: regular
  students have oral evaluation 30% (class interaction 10% + presentation 20%), practical 10%,
  written exam 60%; distance learning has written evaluation during the teaching period 50% +
  written exam 50%. No presentation exists for the DL track. The video mixes both audiences.

**Lecture 1, recorded** (`transcripts/Les1_Introduction_to_IST(1).txt`)
- "assignment related questions, please email … first" — all practical and assignment questions go
  to the course assistant, not the professor.
- "There is no textbook so the slides are the key, just focus on the lecture slides, class notes,
  discussions … practical sessions."
- In-class exercise: "each person or each group should talk about one phenomenon inside this
  picture" — a group present their phenomenon in the next session.

**Lecture 2, recorded** (`transcripts/Les2_APTS(1).txt`)
- "this is a work session, it will be rescheduled for this week, somewhere this week or next week."
- "please make sure that you guys already have your groups."
- "when you sit in the class, especially in the work session, try to sit in your groups."
- "I'm going to upload them [the slides] right after the lecture" — slides are not available before
  a lecture, so pre-reading has to come from the manual and the readings.

## 04 — Transport Infrastructure_DL

**Course introduction video** (`transcripts/Introduction-26-27.txt`)
- "Make sure to read the full study manual on Blackboard." — the presentation is only an overview.
- Exam: online, digital scratch paper inside the ANS platform only; "any other form of scratch paper
  is not permitted". Deadline and procedure for submitting questions: in the study manual.

## 05 — Transport Modelling_DL

**Course introduction video** (`transcripts/Introduction-video-4327-Transport-Modelling (2).txt`)
- "We strongly encourage you to read the study manual at the start of the semester, as it contains
  key details about objectives, schedules, and assessment requirements."
- No task beyond that: the course is exam-only, and the transcript names the four-step model as the
  spine (generation, distribution, modal split, assignment).

## 01 — Behavioural Interventions_DL

**Module introduction video** (`transcripts/2111-Introduction.txt`)
- No task stated. It describes the module: eight submodules, from reasoned behaviour formation
  through the psychological models.
- Trap worth recording: the Step 1–3 recordings walk through "the assignment" of last year's
  on-campus students. The written brief says to ignore those practicalities — the PDF instructions
  are the authority.

## How to find more, next time

1. Any new recording goes to `transcripts/`, then run:
   `python3 _00_shared/tools/scan_recording_tasks.py`
   It prints every sentence carrying a task cue, per transcript, so nothing has to be listened to
   twice.
2. Compare each hit against the course's study manual (each course folder has its text under
   `text/`). Recordings routinely describe the on-campus variant — IST above is the proof.
3. Anything that survives both checks goes into that course's `assignment/` folder as a task note.
4. Lectures that exist only as Kaltura players (see `06 - Video inventory.md`) have to be opened once
   to expose their entry, then transcribed like the others.
