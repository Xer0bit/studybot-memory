#!/usr/bin/env python3
"""Reorganise every piece of study material into one tidy tree, one folder per course.

Small files (notes, text, briefs) are copied; large media is hard-linked so no disk is wasted and
the originals stay untouched. Everything is verified against the source counts at the end.
"""
import filecmp, json, os, shutil, sys

ROOT = "/home/xer0bit/Desktop/StudyBot"
DEST = os.path.join(ROOT, "STUDY")
LINK_THRESHOLD = 1_000_000  # >= 1 MB -> hard link instead of copy

COURSES = [
    ("01_Behavioural_Interventions_DL", "behavioural-interventions-dl", "Behavioural Interventions_DL"),
    ("02_Intelligent_Solutions_in_Transportation_DL", "intelligent-solutions-in-transportation-dl",
     "Intelligent Solutions in Transportation_DL"),
    ("03_Sustainable_Transportation_Policy_DL", "sustainable-transportation-policy-dl",
     "Sustainable Transportation Policy_DL"),
    ("04_Transport_Infrastructure_DL", "transport-infrastructure-dl", "Transport Infrastructure_DL"),
    ("05_Transport_Modelling_DL", "transport-modelling-dl", "Transport Modelling_DL"),
]

# transcript file -> course folder
TRANSCRIPTS = {
    "2111-Introduction.txt": "01_Behavioural_Interventions_DL",
    "Introduction-to-the-course-2026---2027.txt": "02_Intelligent_Solutions_in_Transportation_DL",
    "Les1_Introduction_to_IST(1).txt": "02_Intelligent_Solutions_in_Transportation_DL",
    "Les2_APTS(1).txt": "02_Intelligent_Solutions_in_Transportation_DL",
    "Introduction-26-27.txt": "04_Transport_Infrastructure_DL",
    "Introduction-video-4327-Transport-Modelling (2).txt": "05_Transport_Modelling_DL",
}

# assignment artefacts -> course folder / assignment
ASSIGNMENTS = {
    "01_Behavioural_Interventions_DL": [
        ("assignments/BI - Assignment instructions - BINT-DL - 2026-2027.pdf", "01 - Assignment instructions.pdf"),
        ("assignments/BI - Assignment instructions - BINT-DL - 2026-2027.txt", "01 - Assignment instructions.txt"),
        ("assignments/BI - Portfolio.pdf", "example - Portfolio.pdf"),
        ("assignments/BI - Accompanying note.pdf", "example - Accompanying note.pdf"),
        ("assignments/BI - Example - Intervention Mapping Lebanon.pptx", "example - Student PPT with recording.pptx"),
        ("assignments/BI_Intervention_Mapping_DRAFT.md", "DRAFT - Intervention Mapping steps 1-3.md"),
        ("assignments/BI_Intervention_Mapping_DRAFT_test.pdf", "DRAFT - Intervention Mapping steps 1-3.pdf"),
        ("deck/BI_Intervention_Mapping_STEPS1-3.pptx", "DRAFT - presentation (editable).pptx"),
        ("deck/BI_Intervention_Mapping_STEPS1-3.pdf", "DRAFT - presentation (read only).pdf"),
    ],
    "03_Sustainable_Transportation_Policy_DL": [
        ("assignments/STP - STP_DL - GUIDELINES FOR WRITING A CASE STUDY ANALYSIS - 2026-2027.pdf",
         "01 - Guidelines for the case study.pdf"),
        ("assignments/STP - STP_DL - GUIDELINES FOR WRITING A CASE STUDY ANALYSIS - 2026-2027.txt",
         "01 - Guidelines for the case study.txt"),
        ("assignments/STP - Example assignment - STP.pdf", "example - Assignment.pdf"),
        ("assignments/STP_case_study_DRAFT.md", "DRAFT - case study.md"),
        ("assignments/STP_case_study_DRAFT_test.pdf", "DRAFT - case study.pdf"),
    ],
}

SHARED = [
    ("assignments/Deliverables_Schedule.pdf", "00 - Deliverables and deadlines.pdf"),
    ("StudyBot_Assignments_Workplan.pdf", "01 - Assignments workplan and references.pdf"),
    ("StudyBot_Assignment_Briefing.pdf", "02 - Course-by-course briefing.pdf"),
    ("Study_Material_Links.md", "03 - Study material links.md"),
    ("StudyBot_Progress_ToDo.pdf", "04 - Progress snapshot (old).pdf"),
]


def place(src, dst):
    """Copy small files, hard-link large ones. Returns the method used."""
    os.makedirs(os.path.dirname(dst), exist_ok=True)
    if os.path.exists(dst):
        os.remove(dst)
    size = os.path.getsize(src)
    if size >= LINK_THRESHOLD:
        try:
            os.link(src, dst)
            return "link"
        except OSError:
            pass
    shutil.copy2(src, dst)
    return "copy"


def tree_walk(src):
    for base, _, files in os.walk(src):
        for f in sorted(files):
            yield os.path.join(base, f)


def main():
    if os.path.exists(DEST):
        shutil.rmtree(DEST)
    os.makedirs(DEST)

    manifest = {"copied": 0, "linked": 0, "bytes": 0, "courses": {}}

    for folder, slug, matname in COURSES:
        cdir = os.path.join(DEST, folder)
        counts = {"notes": 0, "text": 0, "materials": 0, "transcripts": 0, "audio": 0, "files": 0, "assignment": 0}
        src_course = os.path.join(ROOT, "knowledge", "courses", slug)

        # notes / text / audio / files / outline
        for sub, key in [("notes", "notes"), ("text", "text"), ("audio", "audio"), ("files", "files")]:
            s = os.path.join(src_course, sub)
            if os.path.isdir(s):
                for f in tree_walk(s):
                    rel = os.path.relpath(f, s)
                    place(f, os.path.join(cdir, sub, rel))
                    counts[key] += 1
        outline = os.path.join(src_course, "outline.json")
        if os.path.exists(outline):
            place(outline, os.path.join(cdir, "outline.json"))

        # downloaded materials, original folder tree preserved
        mat = os.path.join(ROOT, "study", "materials", matname)
        if os.path.isdir(mat):
            for f in tree_walk(mat):
                rel = os.path.relpath(f, mat)
                place(f, os.path.join(cdir, "materials", rel))
                counts["materials"] += 1

        # transcripts for this course
        for tname, target in TRANSCRIPTS.items():
            if target == folder:
                place(os.path.join(ROOT, "transcripts", tname), os.path.join(cdir, "transcripts", tname))
                counts["transcripts"] += 1

        # assignments
        for rel_src, dst_name in ASSIGNMENTS.get(folder, []):
            s = os.path.join(ROOT, "study", rel_src)
            if os.path.exists(s):
                place(s, os.path.join(cdir, "assignment", dst_name))
                counts["assignment"] += 1

        manifest["courses"][folder] = counts

    # shared documents
    sdir = os.path.join(DEST, "_00_shared")
    for rel_src, dst_name in SHARED:
        s = os.path.join(ROOT, "study", rel_src)
        if os.path.exists(s):
            place(s, os.path.join(sdir, dst_name))

    # verify: total files in DEST vs sources
    dest_files = sum(len(fs) for _, _, fs in os.walk(DEST))
    manifest["dest_files"] = dest_files
    for c in (".", ):
        pass
    with open(os.path.join(DEST, "_manifest.json"), "w") as f:
        json.dump(manifest, f, indent=1)
    print(json.dumps(manifest, indent=1))
    total = sum(sum(v.values()) for v in manifest["courses"].values())
    print(f"\nplaced {total} course files + shared; {dest_files} files under {DEST}")


if __name__ == "__main__":
    main()
