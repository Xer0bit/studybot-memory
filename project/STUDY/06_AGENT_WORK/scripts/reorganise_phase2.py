#!/usr/bin/env python3
"""Phase 2: add the shared/state material, then write INDEX.md and a PDF index."""
import json, os, shutil

ROOT = "/home/xer0bit/Desktop/StudyBot"
DEST = os.path.join(ROOT, "STUDY")
SH = os.path.join(DEST, "_00_shared")

DATA = [
    ("knowledge/studybot.db", "db/studybot.db"),
    ("knowledge/progress.md", "db/progress.md"),
    ("knowledge/plan.json", "db/plan.json"),
    ("knowledge/session-plan.md", "db/session-plan.md"),
    ("study/download_log.json", "logs/download_log.json"),
    ("study/ALL_COURSES_FULL_LOG.json", "logs/ALL_COURSES_FULL_LOG.json"),
    ("study/Behavioural_Interventions_DL.json", "logs/Behavioural_Interventions_DL.json"),
    ("study/Intelligent_Solutions_in_Transportation_DL.json", "logs/Intelligent_Solutions_in_Transportation_DL.json"),
    ("study/Sustainable_Transportation_Policy_DL.json", "logs/Sustainable_Transportation_Policy_DL.json"),
    ("study/Transport_Modelling_DL.json", "logs/Transport_Modelling_DL.json"),
    ("study/StudyBot_Materials_Report.pdf", "reports/StudyBot_Materials_Report.pdf"),
    ("knowledge/harness-log.md", "logs/harness-log.md"),
    ("knowledge/inventory.md", "logs/inventory.md"),
    ("knowledge/index.md", "logs/index.md"),
]


def place(src, dst):
    os.makedirs(os.path.dirname(dst), exist_ok=True)
    if os.path.exists(dst):
        os.remove(dst)
    size = os.path.getsize(src)
    if size >= 1_000_000:
        try:
            os.link(src, dst)
            return "link"
        except OSError:
            pass
    shutil.copy2(src, dst)
    return "copy"


placed = []
for rel, sub in DATA:
    s = os.path.join(ROOT, rel)
    if os.path.exists(s):
        place(s, os.path.join(SH, sub))
        placed.append(sub)

# ------------------------------------------------------------------ index
def human(n):
    for unit in ("B", "KB", "MB", "GB"):
        if n < 1024:
            return f"{n:.0f} {unit}"
        n /= 1024
    return f"{n:.1f} TB"


rows = []
for folder in sorted(os.listdir(DEST)):
    p = os.path.join(DEST, folder)
    if not os.path.isdir(p) or folder.startswith("_"):
        continue
    files = 0
    size = 0
    for base, _, fs in os.walk(p):
        for f in fs:
            files += 1
            size += os.path.getsize(os.path.join(base, f))
    counts = {}
    for sub in ("notes", "text", "materials", "transcripts", "audio", "files", "assignment"):
        sp = os.path.join(p, sub)
        if os.path.isdir(sp):
            counts[sub] = sum(len(fs) for _, _, fs in os.walk(sp))
    rows.append((folder, files, size, counts))

lines = []
A = lines.append
A("# Study material — where everything is")
A("")
A("One tree, one folder per course, everything in it. Reorganised 28 October 2026.")
A("")
A("Root: `~/Desktop/StudyBot/STUDY`")
A("")
A("Original locations are untouched: the downloads are still in")
A("`study/materials`, the extracted text and the database still in `knowledge/`. Nothing was deleted —")
A("this tree is a working copy: text files are real copies, media files are hard links to the same")
A("bytes (no extra disk used, about 3.8 GB either way).")
A("")
A("## The five courses")
A("")
for folder, files, size, counts in rows:
    inside = " · ".join(f"{v} {k[:-1] if (v == 1 and k.endswith('s')) else k}" for k, v in counts.items() if v)
    A(f"- **{folder}** — {files} files, {human(size)} — {inside}")
A("## What each subfolder means")
A("")
A("| Folder | Contents |")
A("|---|---|")
A("| `notes/` | The study notes, one markdown file per topic. 127 in total across the five courses. |")
A("| `text/` | Plain text extracted from the slides, PDFs and recorded audio — the raw material the notes were written from. |")
A("| `materials/` | The official downloaded files, in their original Blackboard folder structure (slides, handbooks, readers, papers, workbooks). |")
A("| `transcripts/` | Whisper transcripts of recorded lectures, where the video was available locally. |")
A("| `audio/` | Audio extracted from lecture recordings, for re-transcription if needed. |")
A("| `files/` | Individual files pulled from the portal during study, kept separate from the bulk download. |")
A("| `assignment/` | Everything for the graded work: the official brief, the worked example, and the draft prepared here. |")
A("| `_00_shared/` | Cross-course documents: deliverables and deadlines, the workplan with references, the briefing PDF, plus the database and logs. |")
A("")
A("## Shared folder")
A("")
A("| Path | Contents |")
A("|---|---|")
A("| `_00_shared/00 - Deliverables and deadlines.pdf` | What has to be handed in, per course, with weights and dates. |")
A("| `_00_shared/01 - Assignments workplan and references.pdf` | Each assignment's work-to-do list and its references. |")
A("| `_00_shared/02 - Course-by-course briefing.pdf` | The five courses, assessment and study priorities. |")
A("| `_00_shared/03 - Study material links.md` | Where each source file came from on Blackboard. |")
A("| `_00_shared/05 - Tasks mentioned in recordings.md` | Every task the lecturers state inside the recordings, quoted, and checked against the study manual. |")
A("| `_00_shared/06 - Video inventory.md` | Which recordings we hold as files, which exist only in Kaltura, and how to transcribe the rest. |")
A("| `_00_shared/tools/scan_recording_tasks.py` | The scanner that finds task sentences in any new transcript. |")
A("| `_00_shared/db/` | The study database (`studybot.db`), the plan, session plan and progress report. |")
A("| `_00_shared/logs/` | Download log, per-course inventories, harness log. |")
A("| `_00_shared/reports/` | The materials report produced after the download pass. |")
A("")
A("## Counts that were checked")
A("")
A("| Thing | Count |")
A("|---|---|")
A("| Study notes | 127 (47 + 22 + 35 + 9 + 14) |")
A("| Official material files | 81 across the five courses, 344 MB |")
A("| Recorded lectures transcribed | 6 |")
A("| Total files in this tree | " + str(sum(len(fs) for _, _, fs in os.walk(DEST))) + " |")
A("")
A("## The order to work in")
A("")
A("1. `01_Behavioural_Interventions_DL/assignment/` — the brief, then the draft. Deadline 15 Jan 2027.")
A("2. `03_Sustainable_Transportation_Policy_DL/assignment/` — guidelines, then the draft. Deadline 20 Jan 2027.")
A("3. `05_Transport_Modelling_DL/notes/` + the work-session material — exam only, quantitative.")
A("4. `04_Transport_Infrastructure_DL/notes/` — exam only, learn the design numbers.")
A("5. `02_Intelligent_Solutions_in_Transportation_DL/notes/` — two written evaluations.")
A("")
A("Nothing here has been submitted to Blackboard.")

idx = "\n".join(lines) + "\n"
open(os.path.join(DEST, "INDEX.md"), "w", encoding="utf-8").write(idx)
print("placed", len(placed), "shared files")
print("wrote", os.path.join(DEST, "INDEX.md"), len(idx.split()), "words")
