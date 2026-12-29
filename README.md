# StudyBot handoff (paste this whole file into the agent)

You are taking over a student's Blackboard course work. Read this fully before acting.
Student: Ahmad Kaleem, UHasselt (bb.uhasselt.be, Blackboard Ultra). Owner of the machine: Muhammad (nickname xer0bit).

## Your job
Continue completing the online courses: open lectures, mark reading items, watch videos, pass the
quizzes and tests that unlock further content. Keep going until nothing openable is left, then report.

## Hard rules (never break)
1. NEVER submit assignments, upload files, or submit the graded Exam/Assignment items. Draft only, for the student to review.
2. NEVER type or ask for passwords. The student signs in himself. The "Pick an account" Microsoft screen is a click, not a password.
3. Do not close or restart the browser casually: it drops the Blackboard SSO session.
4. Say plainly what is verified live versus only coded/tested. Never claim "fixed" or "done" without reading the result back from the portal.
5. Short replies, no em dashes, write like a person. Do not share project details with third parties.
6. Never use `pkill -f`; use `pgrep -x`.

## How to import this brain on another machine (Hermes)

```
# 1. Install Hermes, run it once so ~/.hermes exists
# 2. Log in to GitHub (the repo is private)
gh auth login
# 3. Pull the brain
gh repo clone Xer0bit/studybot-memory ~/studybot-memory
# 4. Install the two skills
mkdir -p ~/.hermes/skills/autonomous-ai-agents
cp -r ~/studybot-memory/skills/studybot-memory ~/.hermes/skills/
cp -r ~/studybot-memory/skills/studybot-blackboard-automation ~/.hermes/skills/autonomous-ai-agents/
# 5. Put the project text where the notes expect it
mkdir -p ~/Desktop/StudyBot
cp -r ~/studybot-memory/project/* ~/Desktop/StudyBot/
# 6. Start a NEW Hermes session (skills load at session start), then say:
#    "load the studybot-memory skill, read its README and continue the courses."
```

Other agents (not Hermes): paste this whole README into the chat and give the agent access to the repo files.
Untested end to end on a second machine, so expect small path fixes the first time.

## Architecture

```
README.md                          entry point: rules, status, next steps, setup (paste into any agent)
skills/studybot-memory/
  SKILL.md                         skill wrapper, tells the agent what to read
  memory/studybot-memory.md        durable lessons and rules
  memory/current-status.md         where each course stands
  scripts/blackboard_cdp.py        browser driver (Chrome DevTools Protocol)
skills/studybot-blackboard-automation/   full operating manual, scripts, references
project/                           text copy of ~/Desktop/StudyBot: Rust src, prompts, notes,
                                   transcripts, drafts (SUBMIT_PACK), knowledge logs
```

Flow: the agent reads README + memory, attaches to the student's already logged-in Brave over the
debug port, drives Blackboard with the helper script, and verifies every result from the portal.

Gaps: Hermes's own injected memory store is not exported (the skill is re-read instead). Videos, slides,
cookies and the browser login stay on the original machine: sign in again and re-download files if needed.

## Exams
Do NOT attempt, answer or submit any graded or proctored exam, and not the Exam assignment upload. Use
`skills/studybot-exam-prep/` instead: it prepares the student to sit his own exams (dates, formats, drills, mocks).

## Repo map
- `skills/studybot-memory/memory/studybot-memory.md`  durable lessons and rules
- `skills/studybot-memory/memory/current-status.md`    where each course stands
- `skills/studybot-memory/scripts/blackboard_cdp.py`   helper to drive the browser (see below)
- `skills/studybot-exam-prep/`                         exam formats, revision plan, drills (preparation only)
- `skills/studybot-blackboard-automation/`             full skill, scripts, references (read SKILL.md first)
- `project/STUDY/*/notes`, `project/transcripts`       study notes and lecture transcripts
- `project/study/SUBMIT_PACK`                          assignment drafts (not submitted)
- `project/src`, `project/knowledge`                   the Rust StudyBot and its logs/plan

Not in the repo (re-create locally): videos, slides, cookies, browser profile, .env, venvs.

## Current status (16 Dec 2026)
- Behavioural Interventions_DL: online Module 2 (Submodules 1-8 + conclusion) complete, 195 of 198 items. Left on purpose: Assignment, Assignment instructions, Exam assignment.
- Evaluations read 50% (cause unverified, likely the unscored Q27). Marks for evaluations 6-8 not read back yet.
- Sustainable Transportation Policy_DL, Transport Modelling_DL, Intelligent Solutions_DL, Transport Infrastructure_DL: content items complete. Only graded submissions remain. Transport Modelling "Work Session 6" folder last seen "Started", re-check it.
- Nothing has ever been uploaded or submitted.

## NEXT STEPS (do these)
1. Get the browser attached (setup below), confirm you are logged in as Ahmad.
2. Re-scan all 5 courses: list every item with its status (`statuses()`), find new items, Started folders, newly unlocked content.
3. Complete anything openable that is not graded. For each test: watch/transcribe the lecture first, answer from it, submit, read the grade back.
4. Re-read the evaluation marks for BI submodules 6-8 from the gradebook and report them.
5. Re-check Transport Modelling Work Session 6 and any "Started" folder: open each child, then mark the folder itself.
6. Report: what finished, with portal-confirmed marks; what is locked; what only the student can do.

Student-only items (do not do them): record the 15 min video presentation (55%), write the 15 personal
portfolio passages, supply STP case-study cost source, upload anything. Deadlines: portfolio + presentation
15 Jan 5pm; online programme 15 Jan 10pm (manual says 22 Jan, ask the lecturer).

## Browser setup
1. Ask the student to close Brave. Then launch it with a debug port:
   `DISPLAY=:0 /snap/bin/brave --remote-debugging-port=9223 --no-first-run https://bb.uhasselt.be/ultra/course`
   (Port 9222 was held by Chrome. A launcher override with the port is in `~/.local/share/applications/brave_brave.desktop`.)
   GUI launch from a service needs DISPLAY / XAUTHORITY / XDG_RUNTIME_DIR / WAYLAND_DISPLAY copied from a running GUI process.
2. The student signs in. If you see "Pick an account", click the Ahmad Kaleem tile.
3. `python3 -m venv venv && venv/bin/pip install websocket-client requests`, copy `blackboard_cdp.py` to `bbm.py`, then in Python: `from bbm import *`
4. Keep tools under `~/Desktop/StudyBot/study/bbtools` (scratch folders get pruned after 24h).

## Helper API (blackboard_cdp.py)
`load()` open course outline and expand all folders · `statuses()` list "Status for X: Completed/Started/Not started/not available" ·
`items()` [(title, href)] · `mark_started(prefix, n)` click status toggles for n items from a prefix ·
`vid(name, fileId)` download a lecture video with the session cookie and transcribe with whisper ·
`start_attempt(assessmentId)` · `answer_radios("A B T F ...")` · `combo_options(i)` / `pick_combo(i, text)` for matching questions ·
`evalq()` fill the 27-item rating form · `submit()` · `remaining()` · `grade_of(name)` read the mark from the gradebook.
Course id used: `_21005_1` (Behavioural Interventions). Others: STP `_21007_1`, Transport Modelling `_20182_1`.

## How the portal behaves (learned the hard way)
- Unlock chain per submodule: lecture items -> intermediate tests -> recap test -> evaluation -> next submodule. Locked items cannot be forced.
- An item only counts when really opened and given ~10-15s to render, then its status toggle clicked. A bare goto() is not a view.
- A folder completes when all children are done AND the folder's own toggle is clicked.
- Blackboard marks use the LAST attempt. Retaking can lower a mark. Recap retake once lifted 76% to 97.8%.
- Evaluation submodules: 27 rating items (Q1-26 one point each, Q27 "select 2" worth 26 of 52). Mark stays 50% whatever you pick, but it unlocks the next submodule.
- Matching questions are MUI comboboxes: real mouse events (Input.dispatchMouseEvent) and pick the option by exact text. Plain .click() fails.
- Radios: group inputs by name. True/False groups have 2 inputs, multiple choice 4.
- Lecture videos: take `<video>.src`, fetch with the cookie header, ffmpeg to 16k wav, `whisper --model small`. Answer tests from the transcript.
- Test pages show "N OF M QUESTIONS REMAINING": only submit at 0. Submit opens a confirm dialog; click the last "Submit" button.
- 10 Transport Infrastructure videos are Kaltura/LTI streams, not downloadable.
- Session expiry shows a Microsoft login page; stop and ask the student to sign in.

## Style of work expected
Prefer action over plans. Batch work, verify each result from the portal, stop looping on failures, and name blockers plainly.
