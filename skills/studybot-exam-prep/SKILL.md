---
name: studybot-exam-prep
description: Prepare the student to pass his own closed-book exams.
version: 1.0.0
author: Muhammad Sameer (Xer0bit), Hermes Agent
license: MIT
platforms: [linux, macos]
metadata:
  hermes:
    tags: [exams, study, uhasselt, revision]
    related_skills: [studybot-memory, studybot-blackboard-automation]
---

# studybot-exam-prep

How to get Ahmad ready to sit and pass the real exams himself. This skill does NOT sit, answer or
submit any graded or proctored exam for him. That is cheating, it is the one thing the standing rules
forbid, and the exams are proctored. Everything here is preparation: notes, drills, timing, checklists.

## When to Use

- The user says "exams", "revise", "quiz me", "how do we attempt the exams", "exam plan".
- Don't use for: operating the exam page, answering live exam questions, or the graded Exam assignment upload.

## What the exams actually are (from the study manuals)

- Behavioural Interventions: written online closed-book MCQ exam, 30% of the grade, cut-off applies. Handbook chapters 1, 4, 5, 6 are compulsory. Portfolio 10% and presentation 55% are separate deliverables (15 Jan 5pm). Online programme completion 5%, pass/fail, mandatory.
- Sustainable Transportation Policy: paper 50%, critical reflection 10%, written exam 40%. Exam is closed-book multiple choice with a HIGHER cut-off; failing it means a retake.
- Transport Modelling: online closed-book exam, 100%, out of 20, pass at 10. Scientific calculator required (Texas Instruments or Casio). Second chance is the same format.
- Transport Infrastructure: written closed-book exam, 100%, multiple choice plus open questions, higher cut-off on the MCQ part. Online with proctoring.
- Intelligent Solutions in Transportation: format not confirmed in the notes. Read its study manual (`project/STUDY/02_*/text`) and ask the student before assuming.
- All written exams are online with proctoring. Check the exact date, tool rules and ID/room-scan rules in Blackboard and the timetable.

## Procedure

1. Confirm each exam date, duration and allowed tools from the study manual and timetable. Write them in one table for the student.
2. For each course, build a revision set from the existing notes: `project/STUDY/<course>/notes`, the cheat-sheet books, and `lecture transcripts`.
3. Generate practice questions per lecture from the notes in the course's own style (MCQ with 4 options, True/False, matching; calculation questions for Transport Modelling). Mix them; keep an answer key with the note section that supports each answer.
4. Run drills as a quiz with the student answering. Mark, then explain every wrong answer with the source line. Track weak topics in a running list.
5. Do two timed full mocks per course, closed book, at the real exam length. For Transport Modelling practise on the real calculator.
6. Final week: re-read the cheat sheet, redo only the weak-topic list, then stop. Sleep before the exam.
7. Exam day checklist (student does it himself): ID, charged laptop, stable internet, calculator if needed, quiet room, proctoring software tested the day before, notes out of reach.

Done when: every course has a dated plan, a question bank with sources, two timed mocks logged, and a weak-topic list under 10 items.

## Building the question bank (do this, it is the core of the skill)

- Read one note at a time from `project/STUDY/<course>/notes` (and `lecture transcripts`). Write 10-15 questions per note in the real exam style: 4-option MCQ, True/False with traps, matching, and for Transport Modelling worked calculations with a method answer.
- Every question gets: answer, one-line why, and the exact note + heading it came from. No source, no question.
- Calculations (Transport Modelling): solve each yourself twice and compare; show steps; keep numbers small enough for a scientific calculator.
- `scripts/make_quiz.py` exists as a cheap fallback that cuts cloze questions from bolded terms. Its output is rough (odd distractors); use it only to find key terms, never ship it as the question bank.
- Store banks in `banks/<course>.md` with the answer key at the end, then drill: ask one question at a time, student answers, you mark and explain.

## Question patterns seen in this course platform (for building realistic drills)

- Theory-to-example matching: "which model component does this scenario show" (TPB, HBM, PMT, SDT, implementation intentions, TTM, reflective-impulsive, habit loop).
- True/False with a negation or an absolute word ("always", "only", "no impact"): these are usually false.
- Matching intervention to the construct it targets (severity vs vulnerability, response efficacy vs self-efficacy, autonomy vs competence vs relatedness).
- Best answer is usually the option that ties a mechanism to a behaviour change, not the generic road-safety statement.

## Pitfalls

- The exam is a different thing from the Blackboard tests and evaluation questionnaires. Those were completion items; this is graded and supervised.
- Do not invent exam facts. Where a manual does not say, say "not confirmed".
- High cut-off MCQ papers punish guessing: teach the student to skip and return, not to guess blindly.
- Never log into the exam, open the proctored session, or type answers on his behalf.

## Verification

- A table exists with all five courses, date, format, weight, allowed tools, and source file.
- Each practice question cites the note it came from.
