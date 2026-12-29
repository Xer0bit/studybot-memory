#!/usr/bin/env python3
"""Extract text from PDF / PPTX / PPT / DOCX course material into knowledge/courses/<slug>/text/.

Why: the study-note pipeline reads plain text, and every note must carry a
`Source: knowledge/courses/<slug>/text/<file>.txt` line that resolves. Output
file names mirror the original (`<name>.pdf.txt`) so that line is exact.

Usage:
    python3 extract_course_text.py [--materials DIR] [--courses DIR] [--only SUBSTR]

Idempotent: an existing output over 200 bytes is left alone, so re-runs only
pick up genuinely new files. Diagram-only decks come out under --min-words and
are reported as THIN instead of becoming a padded note.
"""
import argparse
import glob
import html
import os
import re
import subprocess
import zipfile


def slug(name):
    s = name.lower().replace("&", " and ")
    s = re.sub(r"[^a-z0-9]+", "-", s)
    return re.sub(r"-{2,}", "-", s).strip("-")


def pptx_text(path):
    out = []
    with zipfile.ZipFile(path) as z:
        slides = sorted(
            (n for n in z.namelist() if re.match(r"ppt/slides/slide\d+\.xml$", n)),
            key=lambda n: int(re.search(r"slide(\d+)\.xml", n).group(1)),
        )
        for i, s in enumerate(slides, 1):
            xml = z.read(s).decode("utf-8", "replace")
            runs = [re.sub(r"<[^>]+>", "", t).strip() for t in re.findall(r"<a:t>(.*?)</a:t>", xml, re.S)]
            body = "\n".join(t for t in runs if t)
            if body:
                out.append(f"\n--- slide {i} ---\n{body}")
    return "\n".join(out)


def docx_text(path):
    """Word manuals (study manuals are often .docx): one paragraph per line, cells separated."""
    with zipfile.ZipFile(path) as z:
        xml = z.read("word/document.xml").decode("utf-8", "replace")
    xml = re.sub(r"</w:p>", "\n", xml)
    xml = re.sub(r"</w:tc>", " | ", xml)
    text = re.sub(r"<[^>]+>", "", xml)
    text = html.unescape(text)
    text = re.sub(r"[ \t]+", " ", text)
    return re.sub(r"\n\s*\n+", "\n", text).strip()


def pdf_text(path):
    r = subprocess.run(["pdftotext", "-layout", path, "-"], capture_output=True, text=True)
    return r.stdout


def ppt_text(path):
    tmp = os.path.join(os.path.expanduser("~"), ".hermes/cache/scratch/pptconv")
    os.makedirs(tmp, exist_ok=True)
    subprocess.run(
        ["soffice", "--headless", "--convert-to", "pptx", "--outdir", tmp, path],
        capture_output=True, text=True, timeout=300,
    )
    cand = os.path.join(tmp, os.path.splitext(os.path.basename(path))[0] + ".pptx")
    if os.path.exists(cand):
        return pptx_text(cand)
    # last resort: printable runs straight out of the OLE container
    data = open(path, "rb").read()
    return "\n".join(m.decode("latin-1") for m in re.findall(rb"[\x20-\x7e]{25,}", data))


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--materials", default="/home/xer0bit/Desktop/StudyBot/study/materials")
    ap.add_argument("--courses", default="/home/xer0bit/Desktop/StudyBot/knowledge/courses")
    ap.add_argument("--only", default="", help="only course dirs containing this substring")
    ap.add_argument("--min-words", type=int, default=30)
    a = ap.parse_args()

    made = 0
    for src in sorted(glob.glob(os.path.join(a.materials, "*"))):
        name = os.path.basename(src)
        if not os.path.isdir(src) or (a.only and a.only.lower() not in name.lower()):
            continue
        dest = os.path.join(a.courses, slug(name), "text")
        os.makedirs(dest, exist_ok=True)
        for path in sorted(glob.glob(os.path.join(src, "**", "*"), recursive=True)):
            if not os.path.isfile(path):
                continue
            ext = os.path.splitext(path)[1].lower()
            out = os.path.join(dest, os.path.basename(path) + ".txt")
            if ext not in (".pdf", ".pptx", ".ppt", ".docx"):
                continue
            if os.path.exists(out) and os.path.getsize(out) > 200:
                continue
            try:
                if ext == ".pdf":
                    txt = pdf_text(path)
                elif ext == ".pptx":
                    txt = pptx_text(path)
                elif ext == ".docx":
                    txt = docx_text(path)
                else:
                    txt = ppt_text(path)
            except Exception as e:  # noqa: BLE001 - report and keep walking the tree
                print(f"FAIL {name}/{os.path.basename(path)}: {e}")
                continue
            words = len(txt.split())
            if words < a.min_words:
                print(f"THIN {slug(name)}/{os.path.basename(path)}: {words} words (diagram-only, skipped)")
                continue
            open(out, "w", encoding="utf-8").write(txt)
            print(f"{slug(name)}/{os.path.basename(path)} :: {words} words")
            made += 1
    print(f"extracted {made} files")


if __name__ == "__main__":
    main()
