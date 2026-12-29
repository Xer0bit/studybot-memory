---
name: studybot
description: Run Ahmad's Blackboard courses end to end, safely.
version: 1.0.0
author: Muhammad Sameer (Xer0bit), Hermes Agent
license: MIT
platforms: [linux, macos]
metadata:
  hermes:
    tags: [studybot, blackboard, uhasselt, courses, handoff]
    related_skills: [studybot-blackboard-automation, studybot-exam-prep]
---

# StudyBot (master skill)

Operates Ahmad Kaleem's UHasselt Blackboard Ultra courses through his own logged-in browser:
read lectures, transcribe videos, mark items, pass the unlocking tests, keep notes, draft deliverables
for his review. Entry point for a fresh agent. Deep detail lives in `studybot-blackboard-automation`;
exams live in `studybot-exam-prep`.

## When to Use
- Anything about StudyBot, Blackboard, Ahmad's courses, progress, or continuing the course run.
- Don't use for: submitting work, taking graded or proctored exams, or logging in for him.

## Hard rules
1. Never submit assignments, upload files, or answer/submit graded exams or the Exam assignment. Drafts only.
2. Never type or request passwords. He signs in; the "Pick an account" screen is a click.
3. Never restart or close his browser casually: it drops the SSO session.
4. Report only what the portal confirms. Keep "code-tested" separate from "verified live". No "fixed" without a live read-back.
5. Short replies, no em dashes, human tone. `pgrep -x`, never `pkill -f`.

## Prerequisites
- Brave/Chrome with a debug port, logged in as Ahmad. Launch: `brave --remote-debugging-port=9223 --no-first-run <url>` (9222 was held by Chrome).
- Python venv with `websocket-client requests`; `ffmpeg`; `whisper` (small model).
- Tools under `~/Desktop/StudyBot/study/bbtools` (scratch dirs get pruned after 24h): copy `scripts/blackboard_cdp.py` to `bbm.py`.

## Procedure (the run loop)
1. Attach and confirm identity. Login page showing means stop and ask him to sign in.
2. `load()` then `statuses()` for each course. Write a table: item, status, locked or not.
3. For every openable, non-graded item: open it for real, wait 10-15 s, click its status toggle. A folder completes only after all children, then its own toggle.
4. For a test: get the lecture (`vid()` downloads the video with the session cookie, whisper transcribes), read it, answer from it, confirm "0 OF N QUESTIONS REMAINING", submit, read the mark from the gradebook.
5. Evaluation submodules (27 rating items, Q27 worth 26 of 52): fill with `evalq()`. Mark stays 50% whatever you pick but it unlocks the next submodule.
6. Re-scan. Newly unlocked content repeats the loop. Stop when nothing openable is left.
7. Report: finished with portal-confirmed marks, locked, student-only items.

Done when: a final `statuses()` shows only locked or graded items not Completed, and the report lists marks read back from the gradebook.

## Portal behaviour
- Unlock chain per submodule: lectures, intermediate tests, recap test, evaluation, next submodule.
- Last attempt counts; a retake can lower a mark (one recap went 76% to 97.8%).
- Matching questions are comboboxes: real mouse events, option picked by exact text. Radio groups by name; T/F has 2 inputs, MCQ 4.
- Kaltura/LTI streams (10 Transport Infrastructure videos) cannot be downloaded.

## Courses (ids and rules)
- Behavioural Interventions_DL (4324), id `_21005_1`. Portfolio 10% + presentation 55% due 15 Jan 5pm; online programme 5% pass/fail, due 15 Jan 10pm (manual says 22 Jan, ask lecturer); written closed-book MCQ exam 30%.
- Sustainable Transportation Policy_DL (4328), id `_21007_1`: paper 50%, reflection 10%, exam 40%.
- Transport Modelling_DL (4327), id `_20182_1`: closed-book online exam 100%.
- Intelligent Solutions in Transportation_DL, Transport Infrastructure_DL (4326): content done, exam only.

## Current status (16 Dec 2026)
- BI online Module 2 (Submodules 1-8 + conclusion): done, 195 of 198 items. Left on purpose: Assignment, Assignment instructions, Exam assignment.
- Evaluations 1-5 read 50%; 6-8 marks not read back. Recap marks 91-100%, intermediate 85-100%.
- Other four courses: all content complete. Re-check Transport Modelling Work Session 6.
- Nothing submitted anywhere.

## Student-only items
Video presentation (55%), 15 personal portfolio passages, STP cost source, any upload, the exams themselves.

## Pitfalls
- A bare goto() is not a view; the item must render.
- Session expiry shows a Microsoft login: stop.
- Evaluation 50% is unexplained; do not promise a better mark.
- Memory files in `memory/` hold the durable notes; read `studybot-memory.md` and `current-status.md` first.

## Verification
- `statuses()` count matches the report; every quoted mark was read from the gradebook in this run.
