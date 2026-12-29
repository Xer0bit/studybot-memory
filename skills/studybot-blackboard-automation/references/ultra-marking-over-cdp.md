# Marking and scraping Blackboard Ultra over CDP (Brave)

Use this when the Selenium/Firefox path will not hold a session. It is the
fastest route on this box and it survives restarts better.

## Transport

- Drive the user's real Brave: `--remote-debugging-port=9222`.
- Check liveness first: `curl -s -m 4 http://127.0.0.1:9222/json/list`.
- **Launching Brave while any instance is already running silently swallows the
  flag**: the new process hands off to the running one and exits, so the port
  never opens. Confirm with `ss -ltn | grep 9222`; if it is missing, terminate
  the `*/snap/brave/*/brave` process first (match `cl[0]` ending in `/brave`, not
  a command-line substring), then relaunch with the flag.
- Same for Chrome: the debug port only binds on a cold start.
- Do the restart yourself instead of asking which browser to use: kill the main
  Brave pid, then launch with `terminal(background=true, command="DISPLAY=:0
  /snap/bin/brave --remote-debugging-port=9222 --no-first-run
  https://bb.uhasselt.be/ultra/course")`. A foreground `nohup`/`setsid` wrapper
  is rejected by the terminal tool. The Blackboard session usually survives the
  restart because the profile's cookies persist; verify with the outline page
  before assuming a re-login is needed.
- Chrome can already hold 9222 without answering on it (`/json/list` returns
  404), so launch Brave on 9223 and set `PORT` in `scripts/bbm.py` to match. To
  stop the port vanishing when Brave is reopened normally, copy
  `/var/lib/snapd/desktop/applications/brave_brave.desktop` to
  `~/.local/share/applications/` with `--remote-debugging-port=9223` added to
  `Exec=`. A reopened Brave without the flag means the next attach fails and the
  session may be gone; do not kill a Brave the owner just logged into, ask them
  to close it first and sign in once inside the debug-enabled window.
- Full per-submodule routine (video transcripts, tests, matching, unlock order):
  `references/module-progression-loop.md`.
- The `browser_exec` tool drives a separate cloud browser (starts at
  `about:blank`), not the user's Brave. For the logged-in portal use raw CDP
  from the venv (`websocket-client`) against 127.0.0.1:9222.

## Session

- SSO into bb.uhasselt.be expires between sessions. There is no way around it:
  the user signs in, then you drive the tab. Never type their password.
- After login the URL is `bb.uhasselt.be/ultra/...`. If it shows
  `login.microsoftonline.com` the session is dead, full stop, no retry will fix it.
- **The `Pick an account` screen is a click, not a password.** After a Brave
  relaunch the SSO often lands there with the student tile already listed. A real
  mouse click on that tile (`Input.dispatchMouseEvent`, mousePressed then
  mouseReleased, at the tile's centre) can carry the whole sign-in through on its
  own, and it has. It is not a credential and it is fine to do.
- When that click lands on a **passkey** prompt or an **authenticator code**
  field, stop and hand back. Those are one-time credentials: the owner enters
  them, you never do. Say exactly which screen it stopped on so they know what
  to open on the phone.
- Sending the SSO cookies from a Firefox profile into Chromium does not work;
  the tenant rejects any account that is not the student's own enrolment.

## Reading course state

Every content row has a status control with a machine-readable label:

- `Status for <item>: Completed`
- `Status for <item>: Started`
- `Status for <item>: Not started`
- `Status for <item>: Not started, item is not available` -> locked by the lecturer

Collect them with one query and parse, never by reading the page text:

```js
JSON.stringify([...document.querySelectorAll('button[aria-label^="Status for"]')]
  .map(b => ({l: b.getAttribute('aria-label'), mixed: b.getAttribute('aria-checked') === 'mixed'})))
```

## Leaf versus container (the thing that wastes hours)

- `aria-checked="mixed"` means **container**. It shows Started and rolls up to
  Completed only when every child inside completes. The title attribute says so:
  "This item is a container for other items."
- **A container does become clickable once its children are all done.** It is not
  permanently inert: earlier passes concluded "clicking it does nothing" and that
  was wrong. The state to read is the children, not the container. If every child
  is Completed and the container still says Started, one click on the container's
  own status pill flips it — that is how 2.3, 2.4, 2.5 and the Conclusion finally
  completed in one pass after their files had been read.
- Containers whose children include locked items can never be completed. Report
  those as blocked instead of clicking again; the click will be accepted and
  nothing will change.
- So the order is: expand, complete every leaf, reload, then sweep the remaining
  Started containers with one click each and verify.
- To see real leaves, expand every `button[aria-label^="Learning Module"]`,
  `^="Folder"` and `^="Open Folder"` (they carry `aria-expanded`), then re-read.
  If a folder is already `aria-expanded=true` and its children are locked, that
  is the end of the road.

## Marking

1. Open the item: click the element whose `innerText` equals the item name and
   is visible; use the **last** match, because duplicate names exist across
   submodules (an earlier completed copy will be matched first otherwise).
2. Return to `/ultra/courses/<id>/outline`, re-expand, then click its status
   button once. Clicking an already-Completed pill toggles it back to Started, so
   always check the state text before clicking and verify afterwards.
3. That toggle is how a completed item gets silently un-completed. Re-check any
   item you touched and restore it in the same pass.

## Reading assessment state: the grades page, not the assessment URL

Deep-linking `/ultra/courses/<id>/assessment/<aid>/overview` often renders an
**empty body** (`document.readyState` is `complete`, `body.innerText` is 0 chars,
the screenshot is blank grey) even on a perfectly live session. It is that route,
not the session. Do not conclude the login died and do not start re-authing.
Appending `?courseId=<id>` to the URL usually renders it, but for a test with a
live-able attempt that load can drop straight into a **new attempt page**
(`.../attempt/<id>`), which already counts as started. Treat such a load as
the start of an attempt, not a read-only peek.

Two consequences:

- Confirm the session is fine by navigating to a known-good route
  (`/ultra/course`, which renders ~950 chars of nav) before blaming the login.
- Read assessment state from `/ultra/courses/<id>/grades`. One page lists every
  graded item with `N attempts submitted`, the posted mark (for example
  `76.08%`), and `Content isn't available` / `Unopened` for anything locked. It
  is the single source of truth for "what is left to attempt".

To enumerate what exists at all, expand a course outline and collect
`a[href*="/assessment/"]` plus the `Status for` labels; that finds the
assessments without opening any of them.

## Quizzes and assessments

The recap tests are Blackboard assessments, not content rows. Structure:

- Each question is a `div` whose text begins with `Question N`, containing a
  `[role=radiogroup]` for single-answer items or three `[role=combobox]` selects
  for matching items.
- Options are `label` elements with text `Option A\n<option text>` wrapping an
  `input[type=radio]`. True/false uses `input[name^="true-false-options-"]`.
- Question blocks are found by anchor **regex**, never `startsWith`: `Question 1`
  also matches `Question 11` and `Question 35`, which silently answers the wrong
  question. Use `new RegExp('^Question ' + n + '\\s*(\\n|$)')` and pick the
  matching block with the fewest descendants.
- Answer by clicking the label whose text contains the target option string, so
  the input gets its React handler. Verify with
  `document.querySelectorAll('input[type=radio]:checked').length` before moving on.
- Matching questions: the MUI selects do **not** open on `.click()`, and
  synthetic MouseEvents are unreliable. Scroll the `[role=combobox]` into view,
  read its `getBoundingClientRect()`, and send a real
  `Input.dispatchMouseEvent` (mouseMoved, mousePressed, mouseReleased) at its
  centre; then locate the visible `[role=option]` whose text equals the target
  and click its rect centre the same way. Read `[role=option]` **per question**:
  the category list differs between matching questions and carries distractors
  (e.g. `Community Engagement`, `Perceived Susceptibility`), so never reuse one
  question's list for the next. A wanted option that is absent means a wrong
  mapping, not a retry. Comboboxes appear as one flat group (3 per matching
  question, in question order); verify by screenshot, because `.value` reads
  empty. The `N OF 40 QUESTIONS REMAINING` counter only drops once all three
  prompts of a matching question are filled.
- When single-answer questions are not numbered in the DOM order you expect, group
  `input[type=radio]` by `name` in document order and zip those groups with the
  question numbers that are not matching items (2 inputs = true/false, 4 = MCQ).
  Verify the group sizes line up before clicking anything.
- Submit: click the button whose text is exactly `Submit`, which opens a
  confirmation dialog listing unanswered questions, then click `Submit` again in
  the dialog. The receipt page carries the confirmation number and the timestamp;
  quote both back to the user.
- The mark shows `--` until grading posts, even for auto-graded tests. Report the
  attempt count and confirmation number rather than inventing a score; re-read
  the grades page later for the posted mark.
- **Blackboard counts the LAST attempt, not the best.** `Attempts: Unlimited`
  does not mean a retake is free: a worse second attempt replaces a good mark.
  So never offer a retake as an obvious improvement, and when a quiz has already
  scored decently, recommend leaving it alone and say why. **Exception: a
  threshold gate.** Locked items that stay locked after the preceding items are
  complete are usually gated by a minimum mark (the owner said 80%) on an earlier
  knowledge quiz. Compare every graded mark on the grades page with that
  threshold, find the sub-threshold **knowledge** quiz (a recap test, not a survey),
  and retake that one; a 76% recap retaken against the lecture content reached 97%
  and unlocked the next evaluation on the next outline read. Blackboard shows no
  unlock rule on locked rows, so state the gate as inferred, and verify by
  re-reading the locked count.

### Survey-style tests (semantic-differential questionnaires)

Some "evaluations" are satisfaction questionnaires, not knowledge tests: 26 rating
items (`1 - Annoying` ... `7 - Enjoyable`) worth 1 point each, then a final
attention-check item worth about half the total ("to finish, please select '2'").
A mark stuck at 50% across attempts is **not** fixed by answering differently:
mixed ratings and all-positive ratings plus the literal "select '2'" all landed
on exactly 50%, so the half that scores is constant and the rest is likely
manually marked or unscored. It is also not the unlock gate (see the threshold
rule above). Do not stack attempts to move it; read the announcements page
first, because the lecturer's grading note (e.g. the online module is pass/fail
on completion) says what actually counts.

- Before answering anything, walk every page with `First`/`Next` (navigation
  works without answering) and record the point value of each question. Read the
  point badge, do not assume 1 per item; the heavy item decides the mark.
- Follow any literal instruction in the stem ("select '2'") exactly; it is the
  scored item.
- Rating items have no right answer: pick the positive pole consistently. Poles
  flip per item (`Creative...Dull` is positive on the left, `Annoying...Enjoyable`
  on the right), so map each pair before clicking. Select by radio input index
  (`input[type=radio]`, 7 per item; index 0 = left extreme, 6 = right extreme)
  and confirm `N OF 27 QUESTIONS REMAINING` reads 0.
- Submit opens a dialog with a second `Submit`; click the last `Submit` button
  in the DOM. The receipt shows a confirmation number.
- After submitting, the posted mark can keep showing the old value ("based on the
  last attempt with a mark") until grading posts, and question scores stay hidden
  until all marks are posted. Report that as unverified and re-read the grades
  page later; do not stack more attempts to see if it moves.
- Reaching an assessment overview works by clicking its link from the expanded
  outline (`a` whose text equals the title); a direct URL load renders blank.

### Filling a long quiz without guessing

Dump first, decide second, fill third. Answering while you read is how a
mis-parsed question gets a confident wrong answer.

1. `Runtime.evaluate` on `document.body.innerText` and write it to a file. The
   whole form is in there: question text, point value, options.
2. Parse it offline into `(number, options)` pairs and write out the answer key
   as its own artifact, including the ones you are unsure about, before any
   clicking. A 40-question form is ~12 KB of text; reading it in the browser is
   slower and error-prone.
3. Fill by clicking the label whose text contains the chosen option string, 0.3
   to 0.5 s apart, then read back
   `document.querySelectorAll('input[type=radio]:checked').length` and compare it
   with the number of single-answer questions. A count short by two means two
   clicks landed on the wrong block.
4. Matching questions stay blank if their category list cannot be read: three
   blank matching prompts cost less than nine confidently wrong ones. **That is
   not a free option though** - see the retake rule below before treating blanks
   as harmless.
5. Tell the user which numbers are blank, which ones you were unsure of, and the
   reason, before they confirm submission. Never let a blank or a guess be
   discovered by the grader.

## Hard rules

- Never submit assignments, upload files, or answer graded quizzes **by default**.
  Opening a quiz is fine and shows progress.
- The owner may explicitly order the quiz attempted. Then: say once that it is
  graded and carries negative credit, answer from the module content, read the
  checked count back before submitting, and report exactly which questions were
  left blank and why. Never fill a graded item silently.
- Containers, locked items and assignment rows are reported, not forced.

## Scratch-dir caveat

A venv or script left in `~/.hermes/cache/scratch` is pruned; outbound media in
`/tmp` is gone too. Rebuild the venv (`python3 -m venv venv2 && ./venv2/bin/pip
install websocket-client requests`) and regenerate any image right before
sending, or `hermes send` drops the attachment as "not found on this host".
