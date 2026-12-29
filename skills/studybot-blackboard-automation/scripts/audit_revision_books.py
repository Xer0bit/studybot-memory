#!/usr/bin/env python3
"""Audit the revision PDFs in STUDY/ against their markdown sources.

Run from ~/Desktop/StudyBot/STUDY (reportlab/pypdf not needed):

    /usr/bin/python3 06_AGENT_WORK/scripts/audit_revision_books.py

Checks, per course book (STUDY/<NN>_<Course>/<NN> - cheat sheet book.pdf):

1. every `## T<nn> · title` card in 06_AGENT_WORK/cheatsheets/<course>.md appears in the PDF
2. pdfinfo page count == 2 + ceil(cards / 2)
3. every figure in the NUMBERS TO QUOTE section appears in that course's text/*.txt
   (whitespace and commas normalised on both sides)

And for the combined book: every card title appears in it.

Exit code 1 if anything is wrong, so it can be wired into a build step.
"""
import glob
import os
import re
import subprocess
import sys
import unicodedata

CARD_RE = re.compile(r"^## T\d+ \u00b7\s*(.+)$")

def run(*cmd):
    return subprocess.run(cmd, capture_output=True, text=True).stdout

def flatten(s):
    return re.sub(r"\s+", " ", s)

def norm(s):
    s = unicodedata.normalize("NFKD", s).replace("\u00a0", " ")
    return re.sub(r"[\s,]", "", s)

def pdf_text(path, first=None, last=None):
    cmd = ["pdftotext", "-layout"]
    if first:
        cmd += ["-f", str(first)]
    if last:
        cmd += ["-l", str(last)]
    return run(*cmd + [path, "-"])

def pdf_pages(path):
    info = run("pdfinfo", path)
    m = re.search(r"^Pages:\s+(\d+)", info, re.M)
    return int(m.group(1)) if m else -1

def cards_of(md_path):
    titles = []
    for line in open(md_path, errors="ignore"):
        m = CARD_RE.match(line.strip())
        if m:
            titles.append(m.group(1).strip())
    return titles

def figures_of(md_path):
    text = open(md_path, errors="ignore").read()
    if "## NUMBERS TO QUOTE" not in text:
        return []
    sec = text.split("## NUMBERS TO QUOTE", 1)[1].split("## TOP TRAPS", 1)[0]
    out = []
    for line in sec.splitlines():
        for m in re.findall(r"\d[\d.,]*", line):
            n = norm(m).strip(".")
            if len(re.sub(r"\D", "", n)) >= 2:
                out.append(n)
    return sorted(set(out))

def main():
    problems = []
    combined_titles = []

    for course in sorted(glob.glob("0[1-9]_*/")):
        course = course.rstrip("/")
        num = course[:2]
        md = os.path.join("06_AGENT_WORK", "cheatsheets", course + ".md")
        pdf = glob.glob(os.path.join(course, "*cheat*book.pdf"))
        pdf = pdf[0] if pdf else None
        if not (os.path.exists(md) and pdf):
            problems.append(f"{course}: missing md or pdf (md={os.path.exists(md)}, pdf={pdf})")
            continue

        titles = cards_of(md)
        combined_titles += titles
        body = flatten(pdf_text(pdf))
        dropped = [t for t in titles if flatten(t) not in body]
        pages = pdf_pages(pdf)
        expect = 2 + (len(titles) + 1) // 2
        print(f"=== {course}")
        print(f"    cards {len(titles):3d}   pages {pages} (expected {expect})")
        if pages != expect:
            problems.append(f"{course}: {pages} pages, expected {expect}")
        for t in dropped:
            problems.append(f"{course}: card not in PDF -> {t}")

        corpus = norm("".join(
            open(f, errors="ignore").read() for f in glob.glob(os.path.join(course, "text", "*.txt"))
        ))
        figs = figures_of(md)
        missing = [f for f in figs if f not in corpus]
        print(f"    figures {len(figs):3d}   not found in text/ {len(missing)}")
        if missing:
            print("      " + ", ".join(missing[:25]))
            problems.append(f"{course}: {len(missing)} figures absent from its own text/")

    combined = glob.glob("*ALL COURSES*cheat*.pdf") or glob.glob("00*cheat*.pdf")
    if combined and combined_titles:
        body = flatten(pdf_text(combined[0]))
        missing = [t for t in combined_titles if flatten(t) not in body]
        print(f"=== {os.path.basename(combined[0])}")
        print(f"    pages {pdf_pages(combined[0])}   cards expected {len(combined_titles)}")
        for t in missing:
            problems.append(f"combined book: card not in PDF -> {t}")

    print()
    if problems:
        print("FAIL")
        for p in problems:
            print("  -", p)
        return 1
    print("OK - every card is in its book, page math holds, every figure traces to text/")
    return 0

if __name__ == "__main__":
    sys.exit(main())
