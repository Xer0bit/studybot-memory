# Driving Blackboard (bb.uhasselt.be) over CDP in Brave

- Attach only works if Brave was launched with --remote-debugging-port. A normally reopened Brave has no port; check `ss -ltnp | grep 922`. Chrome may squat 9222 without answering, so use 9223 for Brave.
- Relaunch via terminal(background=true): `DISPLAY=:0 /snap/bin/brave --remote-debugging-port=9223 --no-first-run <url>`. Never use nohup/setsid wrappers in foreground.
- Killing/relaunching Brave usually drops the Microsoft SSO session (needs face/PIN/key, cannot be automated). Ask the user to log in once in the launched window and not reopen Brave afterwards.
- The scratch dir (~/.hermes/cache/scratch) is pruned; keep tooling in ~/Desktop/StudyBot/study/bbtools (bbm.py helpers + venv with websocket-client, requests).
- Outline page: expand Learning Module/Folder buttons, then read button[aria-label^="Status for"]; clicking a Started status marks it Completed. Locked items say "item is not available".
- Lecture videos: <video> src under /bbcswebdav, download with browser cookies via curl, ffmpeg to wav, StudyBot/.venv whisper --model small for transcripts.
- Quiz UI: radios via input[type=radio] grouped by name; matching questions are MUI comboboxes needing real mouse events (Input.dispatchMouseEvent); submit needs two clicks (Submit, then dialog Submit). Verify on the grades page, not the dialog.
- BI course (_21005_1): Evaluation submodule N questionnaires always grade 50% regardless of answers (26/52, Q27 worth 26 pts unscored) yet still unlock the next submodule. Intermediate/recap tests are knowledge tests: transcribe videos first, then answer.
