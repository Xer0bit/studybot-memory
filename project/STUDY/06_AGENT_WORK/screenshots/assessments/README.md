# Assessment capture — what was collected and what is blocked

Collected 2026-11-19, portal session live (Ahmad Kaleem).

## Screenshots — `06_AGENT_WORK/screenshots/assessments/`

| File | Shows |
|---|---|
| `BI_02_content_expanded.png` | BI course content expanded, all folders, status ticks, 11 completed / 4 started |
| `BI_03_assignment_folder.png` | BI assignment area |
| `IST_content.png` | IST course content, progress bar |
| `STP_content.png` | STP course content, 17 completed / 2 started, Evaluation visible |
| `TI_content.png` | TI course content, progress bar |
| `TM_content.png` | TM course content, progress bar |

**Limitation, measured not assumed:** Blackboard Ultra renders the outline in a virtualised list that
repaints identically after `scrollTop` is set — a second screenshot of the same page comes back
byte-identical. Page zoom (`document.body.style.zoom`) also breaks the layout, collapsing the content
area to blank. So each screenshot captures one viewport's worth of rows (~10) and the rest of a long
course cannot be scrolled into frame from the automation. The complete item list with statuses is
therefore kept as data instead: `knowledge/remote/full_tree_snapshot.json`.

## Example assignment files — `01_Behavioural_Interventions_DL/materials/Assignment examples/`

These are the lecturer's own worked examples, which the brief tells students to follow:

| File | Size | Note |
|---|---|---|
| `Intervention Mapping for Road Crashes in Lebanon - with recording.pptx` | 24 MB | **This is the file that went missing on 28 October and could not be re-fetched then. Recovered.** |
| `Portfolio.pdf` | 161 KB | Worked example of the 2–4 page portfolio |
| `Accompanying note.pdf` | 900 KB | Worked example of the third deliverable |

## Videos — blocked, with the reason proven

The lecture recordings are `resource/x-bb-bltiplacement-KalturaMediaGallery` items. Checked directly:
the REST API returns the item with **empty `body`, empty `body.url`, and no `contentHandler.url`** —
there is no media URL, manifest or attachment behind it. The only way to the media is to launch the
LTI, which hands off to an external Kaltura/CloudFront domain.

The Firefox controller refuses any URL outside `bb.uhasselt.be` by design, so it will not follow that
launch. That refusal is a safety rule and is not being bypassed.

Jev scored the four capture strategies within 0.01 of each other (student records 0.50, screen-record
the player 0.49, fetch manifests 0.44, audio-only 0.25) — i.e. no confident route, which matches the
API finding: there is no file to fetch.

**Viable route if you want the videos:** the automation Firefox is already signed in on the desktop.
Playing a lecture in that window and screen-recording it with `ffmpeg -f x11grab` would work, at
roughly real time per lecture (nine TI lectures plus IST and TM sets — several hours of processing).
Alternatively, download them from the Kaltura gallery yourself in a normal browser and drop the files
in `STUDY/<course>/materials/`, and the existing Whisper pipeline turns each into a searchable
transcript at about 8× realtime.
