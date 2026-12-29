#!/usr/bin/env python3
"""Scan lecture transcripts for things the professor asks the students to do."""
import glob, os, re

TR = "/home/xer0bit/Desktop/StudyBot/transcripts"
CUES = [
    ("assignment", r"\bassignment\b|\bpaper\b|\bportfolio\b|\bpresentation\b"),
    ("deadline", r"\bdeadline\b|\bdue\b|\bby (?:the )?(?:end of|next|friday|monday)\b|\bsubmit\b|\bupload\b"),
    ("groups", r"\bgroup\b|\bteam\b|\bpartner"),
    ("prepare", r"\bprepare\b|\bdo the exercise\b|\bhomework\b|\bwork session\b|\bworksheet\b|\bworkbook\b"),
    ("read", r"\bread (?:the|this|chapter)|chapter \d|\bscripture\b|\bleture notes\b"),
    ("bring", r"\bbring\b|\bdownload\b|\binstall\b|\bopen (?:the|your)\b"),
    ("must", r"\byou (?:have|need|must|should)\b|\bmake sure\b|\bdon'?t forget\b|\bremember to\b"),
]

def sentences(text):
    text = re.sub(r"\s+", " ", text)
    parts = re.split(r"(?<=[.!?])\s+", text)
    return [p.strip() for p in parts if len(p.strip()) > 25]

for path in sorted(glob.glob(TR + "/*.txt")):
    name = os.path.basename(path)
    text = open(path, encoding="utf-8", errors="replace").read()
    hits = []
    for s in sentences(text):
        tags = [tag for tag, rx in CUES if re.search(rx, s, re.I)]
        if tags:
            hits.append((tags, s))
    print(f"\n===== {name} — {len(hits)} candidate sentences")
    for tags, s in hits[:14]:
        print(f"  [{','.join(tags)}] {s[:260]}")
