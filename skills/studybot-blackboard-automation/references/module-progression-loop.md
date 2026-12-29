# Working a Blackboard module end to end (lectures, tests, unlocks)

Use when the owner says "complete the module / keep going" on a learning-module
course whose submodules unlock one after another. Helper: `scripts/bbm.py`
(copy it to a durable folder such as `~/Desktop/StudyBot/study/bbtools/`, never
leave it in the pruned scratch dir; it needs a venv with `websocket-client` and
`requests`).

## Order of play per submodule (N.1 intro, N.2 model, N.3 relevance, N.4 interventions, N.5 conclusion, recap, evaluation)

1. `load()` the outline (expands every module/folder), list items with `items()`
   (links) and `statuses()` (pills). New items appear only after the previous
   section's test is submitted, so re-list after every submit.
2. Lecture items are `file/<id>` pages holding a `<video>`; its `src` is under
   `/bbcswebdav/`. `vid(name, fid)` downloads it with the session cookies (curl
   `-H Cookie`), extracts audio with ffmpeg (16 kHz mono) and transcribes with the
   StudyBot venv's `whisper --model small`. Videos are 1-4 minutes. Do not save the
   cookie string to disk.
3. Mark each video leaf Completed with `mark_started(prefix, n)`: it clicks the
   status pill at an **index** range, only when the label ends in `Started`.
   Opening the page turns the pill to Started; one more click completes it.
4. Open the section test with `start_attempt(assessment_id)`, dump
   `document.body.innerText` to a file, read it, then decide every answer from the
   transcript before clicking anything.
5. Single-answer items: `answer_radios("A B T F ...")`. It zips radio groups (by
   `name`, document order) with your answer string; `T`/`F` pick index 0/1, letters
   pick `ABCD`. Two-option letter questions (Reflective vs Impulsive) work too.
6. Matching items: matching questions sit in the DOM in their own order (the
   numbers shown, e.g. 16, 20, 17, are not sequential) and comboboxes come 3 per
   question. Call `combo_options(i)` for each group's first combobox to read the
   category list, then `pick_combo(i, exact_text)` for all 3 prompts. Prompts are
   listed in the innerText dump in the same order as the comboboxes. The category
   list differs per question; some lack the obvious answer, so pick the closest
   remaining category and use each category once.
7. Check `remaining()` reads `0 OF N` before `submit()` (the counter can lag one
   question; re-open the attempt if it shows 1 left). `submit()` clicks Submit, then
   the last Submit in the dialog. Confirm with `grade_of(<name>)` from the grades
   page.
8. Conclusion video, recap test (30-50 questions, mixed radio + matching), then
   the evaluation questionnaire (`evalq()`), then reload: the next submodule's
   items appear and the evaluation unlocks it.

## Pitfalls

- Duplicate item names across submodules ("Relevance for policy makers and
  practitioners in road safety", "Introduction") make a prefix match hit the
  **first** copy (an earlier, already Completed submodule) and leave the real item
  Started. Select pills by their index inside the current submodule, and at the end
  re-scan for `Started` rows and click those leaves, then their parents.
- Do not re-click a Completed pill: it toggles back to Started.
- Evaluation questionnaires (27 rating items, last one worth ~26 points) mark 50%
  every time and still unlock the next submodule, so submit one clean attempt and
  move on (see `ultra-marking-over-cdp.md`, survey-style tests).
- A recap test below the owner's threshold is the thing to retake when a section
  stays locked after its prerequisites are done; retaking against the lecture
  content raised 76% to 98%.
- A skipped or ambiguous "which component" item (the question stem uses a
  different wording than the lecture) costs a point at most; pick by the lecture's
  own definitions and keep the same reading for similar items.
- Assignment, assignment instructions and exam-assignment rows stay Started; they
  are submissions, never touched.
- The learning-module rows alone count: finish with the status list showing only
  those three non-Completed rows.
