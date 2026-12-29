#!/usr/bin/env python3
"""Arrange the whole study folder: courses, guides, assignments, the agent's own work and logs.

In-place and additive: nothing is deleted, server-side credentials are never copied.
"""
import json, os, shutil

ROOT = "/home/xer0bit/Desktop/StudyBot"
S = os.path.join(ROOT, "STUDY")
SHARED = os.path.join(S, "_00_shared")
START = os.path.join(S, "00_START_HERE")
WORK = os.path.join(S, "06_AGENT_WORK")
REMOTE = os.path.join(ROOT, "knowledge", "remote")
SCRATCH = "/home/xer0bit/.hermes/cache/scratch"

COURSES = [
    ("01_Behavioural_Interventions_DL", "Behavioural Interventions_DL",
     "Behavioural Interventions_DL - Study Manual - 2026-2027.pdf"),
    ("02_Intelligent_Solutions_in_Transportation_DL", "Intelligent Solutions in Transportation_DL",
     "Study Manual_IST(1).docx"),
    ("03_Sustainable_Transportation_Policy_DL", "Sustainable Transportation Policy_DL",
     "Sustainable Transportation Policy_DL - Study Manual - 2026-2027.pdf"),
    ("04_Transport_Infrastructure_DL", "Transport Infrastructure_DL",
     "4326 Transport infrastructure_DL_Study manual 26-27.pdf"),
    ("05_Transport_Modelling_DL", "Transport Modelling_DL",
     "Study Manual_16092026_DL.pdf"),
]

COURSE_META = {
    "01_Behavioural_Interventions_DL": dict(
        code="4324-2627", deadline="15 January 2027, 17:00 (online module 22:00)",
        assess="Video presentation 55% · portfolio 10% · online module 5% · written exam 30%",
        state="Steps 1-3 drafted; PRECEDE-PROCEED figure, local numbers, slides and portfolio still open"),
    "02_Intelligent_Solutions_in_Transportation_DL": dict(
        code="4329-2627", deadline="two closed-book written evaluations (teaching period + exam period)",
        assess="Written evaluation during teaching period 50% · written exam 50%",
        state="22 notes; lectures 3-5 and work sessions 3-4 not yet transcribed"),
    "03_Sustainable_Transportation_Policy_DL": dict(
        code="4328-2627", deadline="20 January 2027, 17:00 (paper and AI reflection)",
        assess="Case-study paper 50% · AI reflection 10% · written exam 40%",
        state="Paper drafted through all four sections; cost figures and citation set still open"),
    "04_Transport_Infrastructure_DL": dict(
        code="4326-2627", deadline="exam period (written, closed book)",
        assess="Written closed-book exam 100%, MCQ with higher cut-off + open questions",
        state="9 notes; lectures 6 and 7 only just marked, no notes yet"),
    "05_Transport_Modelling_DL": dict(
        code="4327-2627", deadline="exam period (online, closed book)",
        assess="Online closed-book exam 100%, pass at 10/20, scientific calculator",
        state="14 notes covering four lectures, work sessions and six book chapters"),
}

SCRIPT_FILES = [
    "extract_study_text.py", "reorganise_study.py", "reorganise_phase2.py", "arrange_all.py",
    "md_to_pdf.py", "build_deck.py", "deck_figures.py", "deck_model_fig.py",
    "build_workplan.py", "build_briefing2.py", "scan_tasks.py",
]
AUTOMATION_FILES = ["controller.py", "mark_run.py", "mark_run2.py", "mark_run3.py", "step.sh"]
LOG_FILES = ["marking.log", "marking-result.json", "final-audit.json", "audit-now.json",
             "marks-all.json", "marks-bi.txt", "portal-state.json", "my-courses.json",
             "portal-ids.json"]


def cp(src, dst, link_big=True):
    if not os.path.exists(src):
        return False
    os.makedirs(os.path.dirname(dst), exist_ok=True)
    if os.path.exists(dst):
        os.remove(dst)
    try:
        if link_big and os.path.getsize(src) >= 1_000_000:
            os.link(src, dst)
            return True
    except OSError:
        pass
    shutil.copy2(src, dst)
    return True


def main():
    # 1. shared folder becomes the numbered start-here folder
    if os.path.isdir(SHARED) and not os.path.isdir(START):
        os.rename(SHARED, START)

    # 2. agent work tree
    for sub in ("automation", "scripts", "logs", "database", "screenshots", "reports"):
        os.makedirs(os.path.join(WORK, sub), exist_ok=True)

    for f in AUTOMATION_FILES:
        cp(os.path.join(REMOTE, f), os.path.join(WORK, "automation", f), False)
    for f in LOG_FILES:
        cp(os.path.join(REMOTE, f), os.path.join(WORK, "logs", f), False)
    for f in SCRIPT_FILES:
        cp(os.path.join(SCRATCH, f), os.path.join(WORK, "scripts", f), False)
    for src, dst in [
        ("knowledge/studybot.db", "database/studybot.db"),
        ("knowledge/plan.json", "database/plan.json"),
        ("knowledge/session-plan.md", "database/session-plan.md"),
        ("knowledge/progress.md", "database/progress.md"),
        ("knowledge/harness-log.md", "logs/harness-log.md"),
        ("study/download_log.json", "logs/download_log.json"),
        ("study/ALL_COURSES_FULL_LOG.json", "logs/ALL_COURSES_FULL_LOG.json"),
        ("study/StudyBot_Materials_Report.pdf", "reports/StudyBot_Materials_Report.pdf"),
        ("study/StudyBot_Study_Material_2026-10-28.zip", "reports/bundle sent to Ahmad.zip"),
        ("study/signin-page.png", "screenshots/portal sign-in blocker.png"),
        ("study/deck/render/BI_Intervention_Mapping_STEPS1-3.pdf", "reports/presentation render check.pdf"),
    ]:
        cp(os.path.join(ROOT, src), os.path.join(WORK, dst))

    # 3. guides per course + course README
    for folder, matname, manual in COURSES:
        cdir = os.path.join(S, folder)
        gdir = os.path.join(cdir, "guides")
        os.makedirs(gdir, exist_ok=True)
        for base, _, files in os.walk(os.path.join(cdir, "materials")):
            for f in files:
                if f == manual:
                    cp(os.path.join(base, f), os.path.join(gdir, "Study manual - " + f))
        meta = COURSE_META[folder]
        readme = [
            f"# {matname}  ({meta['code']})",
            "",
            f"**Assessment**  {meta['assess']}",
            "",
            f"**Deadline**  {meta['deadline']}",
            "",
            f"**Where it stands**  {meta['state']}",
            "",
            "## Folders",
            "",
            "| Folder | Contents |",
            "|---|---|",
            "| `guides/` | The course study manual (rules, assessment, schedule). Start here. |",
            "| `notes/` | The study notes written from the material. |",
            "| `text/` | Raw text extracted from slides, PDFs and audio. |",
            "| `materials/` | The official downloads, in Blackboard's own folder structure. |",
            "| `transcripts/` | Transcripts of recorded lectures. |",
            "| `audio/` | Lecture audio, for re-transcription. |",
            "| `files/` | Individual files pulled from the portal. |",
            "| `assignment/` | Only where graded work exists: brief, example, and the draft. |",
            "",
            "Nothing in this folder has been submitted to Blackboard.",
        ]
        if not os.path.isdir(os.path.join(cdir, "assignment")):
            readme.append("")
            readme.append("_No assignment for this course — it is assessed by examination only._")
        open(os.path.join(cdir, "README.md"), "w", encoding="utf-8").write("\n".join(readme) + "\n")

    # 4. root README
    counts = {}
    for folder in sorted(os.listdir(S)):
        p = os.path.join(S, folder)
        if os.path.isdir(p):
            n = sum(len(fs) for _, _, fs in os.walk(p))
            b = sum(os.path.getsize(os.path.join(b, f)) for b, _, fs in os.walk(p) for f in fs)
            counts[folder] = (n, b)
    lines = [
        "# STUDY — the whole study folder",
        "",
        "One place for everything: the five courses, their guides, the notes, the assignments and the",
        "agent's own working files. Arranged 28 October 2026.",
        "",
        "## Read these three first",
        "",
        "1. `00_START_HERE/00 - Deliverables and deadlines.pdf` — what is graded and when.",
        "2. `00_START_HERE/01 - Assignments workplan and references.pdf` — what to do for each assignment.",
        "3. `00_START_HERE/INDEX.pdf` — the map of this folder, folder by folder.",
        "",
        "## Top level",
        "",
        "| Folder | What is in it | Files | Size |",
        "|---|---|---|---|",
    ]
    for folder, (n, b) in counts.items():
        desc = {
            "00_START_HERE": "Deadlines, workplan, briefing, tasks found in recordings, video inventory, index",
            "06_AGENT_WORK": "The automation, its scripts, logs, the database and the reports it produced",
        }.get(folder, "One course: guides, notes, text, materials, transcripts, assignment")
        lines.append(f"| `{folder}` | {desc} | {n} | {b/2**30:.2f} GiB |")
    lines += [
        "",
        "## Rules this folder follows",
        "",
        "- Original downloads are untouched in `study/materials` and `knowledge/`; this tree is the",
        "  working arrangement, with media hard-linked so it costs no extra disk.",
        "- Server credentials are never copied here — no cookies, no session tokens.",
        "- Nothing has been submitted to Blackboard, and nothing will be without an explicit instruction.",
        "- Every course folder has the same seven subfolders, so the same path means the same thing everywhere.",
    ]
    open(os.path.join(S, "README.md"), "w", encoding="utf-8").write("\n".join(lines) + "\n")

    print(json.dumps({k: {"files": v[0], "GiB": round(v[1] / 2**30, 2)} for k, v in counts.items()}, indent=1))
    print("\nagent work:", sum(len(fs) for _, _, fs in os.walk(WORK)), "files")
    print("guides:", sum(1 for b, _, fs in os.walk(S) for f in fs if b.endswith("/guides")))


if __name__ == "__main__":
    main()
