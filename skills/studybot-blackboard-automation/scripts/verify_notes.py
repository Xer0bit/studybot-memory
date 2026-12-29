#!/usr/bin/env python3
"""Verify StudyBot study notes: every note cites a real source file, keeps the required
headings, quotes the source, links only to notes that exist, and is not a stub.

Run after any worker or fan-out writes notes; a worker's "written and verified" is a
self-report, this is the check.

    python3 verify_notes.py [--root /home/xer0bit/Desktop/StudyBot] [--min-words 250]

Exit code 0 means every note passed. Non-zero means at least one failed; details on stdout.
"""
import argparse
import glob
import os
import re
import sys

REQUIRED_HEADINGS = ["## Summary", "## Key ideas", "## Review"]
SOURCE_RE = re.compile(r"^Source:\s*(\S.*)$", re.M)
LINK_RE = re.compile(r"\[\[([^\]]+)\]\]")


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--root", default="/home/xer0bit/Desktop/StudyBot")
    ap.add_argument("--min-words", type=int, default=250)
    args = ap.parse_args()

    base = os.path.join(args.root, "knowledge", "courses")
    if not os.path.isdir(base):
        print(f"no courses directory under {base}", file=sys.stderr)
        return 2

    notes = sorted(glob.glob(os.path.join(base, "*", "notes", "*.md")))
    slugs = {os.path.splitext(os.path.basename(p))[0] for p in notes}

    failures = []
    per_course = {}
    total_words = 0
    for path in notes:
        course = path.split(os.sep + "courses" + os.sep)[1].split(os.sep)[0]
        text = open(path, encoding="utf-8", errors="replace").read()
        words = len(text.split())
        total_words += words
        n, w = per_course.get(course, (0, 0))
        per_course[course] = (n + 1, w + words)

        problems = []
        missing = [h for h in REQUIRED_HEADINGS if h not in text]
        if missing:
            problems.append("missing " + ", ".join(missing))

        m = SOURCE_RE.search(text)
        if not m:
            problems.append("no Source: line")
        else:
            src = m.group(1).strip().strip("*")
            # a note may legitimately cite two transcripts separated by ' and '
            first = re.split(r"\s+and\s+", src)[0].strip()
            if not os.path.exists(os.path.join(args.root, first)):
                problems.append(f"source not found: {first[:70]}")

        head = "\n".join(text.splitlines()[:12])
        if not any(line.lstrip().startswith("> ") for line in head.splitlines()):
            problems.append("no verbatim quote near the top")

        broken = [l.split("|")[0].strip() for l in LINK_RE.findall(text)
                  if l.split("|")[0].strip() not in slugs]
        if broken:
            problems.append("broken links: " + ", ".join(broken[:4]))

        if words < args.min_words:
            problems.append(f"stub ({words} words)")

        if problems:
            failures.append((os.path.relpath(path, args.root), problems))

    print(f"notes: {len(notes)} | words: {total_words}")
    for course, (n, w) in sorted(per_course.items()):
        print(f"  {course:52} {n:3} notes {w:6} words")

    if failures:
        print(f"\nFAILED {len(failures)}:")
        for path, problems in failures:
            print(f"  {path}")
            for p in problems:
                print(f"     - {p}")
        return 1

    print("\nall notes pass")
    return 0


if __name__ == "__main__":
    sys.exit(main())
