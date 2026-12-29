#!/usr/bin/env python3
"""Print every sentence in the lecture transcripts that asks the student to do something.

Usage:
    python3 scan_recording_tasks.py            # scan every course's transcripts/
    python3 scan_recording_tasks.py 02         # only folders starting with 02

Read the hits against the course study manual: recordings often describe the on-campus variant.
"""
import glob
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))  # .../_00_shared/tools/../../..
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


def main():
    prefix = sys.argv[1] if len(sys.argv) > 1 else ""
    files = sorted(glob.glob(os.path.join(ROOT, prefix + "*", "transcripts", "*.txt")))
    if not files:
        print("no transcripts found under", ROOT)
        return
    for path in files:
        course = os.path.basename(os.path.dirname(os.path.dirname(path)))
        text = open(path, encoding="utf-8", errors="replace").read()
        hits = [(tags, s) for s in sentences(text)
                for tags in [[t for t, rx in CUES if re.search(rx, s, re.I)]] if tags]
        print(f"\n===== {course} / {os.path.basename(path)} — {len(hits)} candidates")
        for tags, s in hits:
            print(f"  [{','.join(tags)}] {s[:300]}")


if __name__ == "__main__":
    main()
