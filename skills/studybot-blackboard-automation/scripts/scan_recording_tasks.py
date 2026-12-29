#!/usr/bin/env python3
"""Print every sentence in lecture transcripts that asks the student to do something.

Usage:
    python3 scan_recording_tasks.py <dir>        # dir may contain *.txt or <course>/transcripts/*.txt
    python3 scan_recording_tasks.py <dir> --all  # also print sentences with only weak cues

Exit code 0 even with no hits: "nothing said" is a valid finding. Read the hits against the course
study manual before calling any of them a task - recordings often describe the on-campus track.
"""
import glob
import os
import re
import sys

CUES = [
    ("assignment", r"\bassignment\b|\bpaper\b|\bportfolio\b|\bpresentation\b"),
    ("deadline", r"\bdeadline\b|\bdue\b|\bsubmit\b|\bupload\b|\bby (?:the )?(?:end of|next|friday|monday)\b"),
    ("groups", r"\bgroup\b|\bteam\b|\bpartner"),
    ("prepare", r"\bprepare\b|\bexercise\b|\bhomework\b|\bwork session\b|\bworksheet\b|\bworkbook\b"),
    ("read", r"\bread (?:the|this|chapter)|\bchapter \d|\bslides\b|\bmanual\b"),
    ("bring", r"\bbring\b|\bdownload\b|\binstall\b|\bopen (?:the|your)\b"),
    ("must", r"\byou (?:have|need|must|should)\b|\bmake sure\b|\bdon'?t forget\b|\bremember to\b"),
]


def sentences(text):
    text = re.sub(r"\s+", " ", text)
    return [p.strip() for p in re.split(r"(?<=[.!?])\s+", text) if len(p.strip()) > 25]


def transcripts(root):
    direct = sorted(glob.glob(os.path.join(root, "*.txt")))
    nested = sorted(glob.glob(os.path.join(root, "*", "transcripts", "*.txt")))
    return direct + nested


def main():
    root = sys.argv[1] if len(sys.argv) > 1 and not sys.argv[1].startswith("--") else "."
    files = transcripts(root)
    if not files:
        print(f"no transcripts under {root}")
        return
    total = 0
    for path in files:
        label = os.path.basename(os.path.dirname(os.path.dirname(path)))
        if label == os.path.basename(root):
            label = ""
        text = open(path, encoding="utf-8", errors="replace").read()
        hits = []
        for s in sentences(text):
            tags = [t for t, rx in CUES if re.search(rx, s, re.I)]
            if tags:
                hits.append((tags, s))
        total += len(hits)
        print(f"\n===== {(label + ' / ') if label else ''}{os.path.basename(path)} - {len(hits)} candidates")
        for tags, s in hits:
            print(f"  [{','.join(tags)}] {s[:300]}")
    print(f"\n{len(files)} transcripts, {total} candidate sentences")
    print("Next: check each hit against the course study manual before calling it a task.")


if __name__ == "__main__":
    main()
