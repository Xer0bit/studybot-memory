#!/usr/bin/env python3
"""Extract text from PDFs / PPTX / PPT study material into knowledge/courses/<course>/text/."""
import os, re, sys, zipfile, subprocess, glob

MAT = "/home/xer0bit/Desktop/StudyBot/study/materials"
COURSES = "/home/xer0bit/Desktop/StudyBot/knowledge/courses"

MAP = {
    "Transport Infrastructure_DL": "transport-infrastructure-dl",
    "Intelligent Solutions in Transportation_DL": "intelligent-solutions-in-transportation-dl",
    "Transport Modelling_DL": "transport-modelling-dl",
    "Behavioural Interventions_DL": "behavioural-interventions-dl",
}

SKIP_DIRS = {"Archive.zip"}

def pptx_text(path):
    out = []
    with zipfile.ZipFile(path) as z:
        slides = sorted(
            [n for n in z.namelist() if re.match(r"ppt/slides/slide\d+\.xml$", n)],
            key=lambda n: int(re.search(r"slide(\d+)\.xml", n).group(1)),
        )
        for i, s in enumerate(slides, 1):
            xml = z.read(s).decode("utf-8", "replace")
            texts = re.findall(r"<a:t>(.*?)</a:t>", xml, re.S)
            texts = [re.sub(r"<[^>]+>", "", t) for t in texts]
            body = "\n".join(t.strip() for t in texts if t.strip())
            if body:
                out.append(f"\n--- slide {i} ---\n{body}")
    return "\n".join(out)

def pdf_text(path):
    r = subprocess.run(["pdftotext", "-layout", path, "-"], capture_output=True, text=True)
    return r.stdout

def ppt_text(path, dest_txt):
    tmp = "/home/xer0bit/.hermes/cache/scratch/pptconv"
    os.makedirs(tmp, exist_ok=True)
    subprocess.run(["soffice", "--headless", "--convert-to", "pptx", "--outdir", tmp, path],
                   capture_output=True, text=True, timeout=180)
    cand = os.path.join(tmp, os.path.splitext(os.path.basename(path))[0] + ".pptx")
    if os.path.exists(cand):
        return pptx_text(cand)
    # fallback: raw strings from the OLE binary
    data = open(path, "rb").read()
    parts = re.findall(rb"[\x20-\x7e]{25,}", data)
    return "\n".join(p.decode("latin-1") for p in parts)

def main():
    made = []
    for src_course, dest_slug in MAP.items():
        src_root = os.path.join(MAT, src_course)
        dest = os.path.join(COURSES, dest_slug, "text")
        os.makedirs(dest, exist_ok=True)
        for path in sorted(glob.glob(os.path.join(src_root, "**", "*"), recursive=True)):
            if not os.path.isfile(path):
                continue
            ext = os.path.splitext(path)[1].lower()
            base = os.path.basename(path)
            if ext not in (".pdf", ".pptx", ".ppt", ".docx"):
                continue
            out = os.path.join(dest, base + ".txt")
            if os.path.exists(out) and os.path.getsize(out) > 200:
                continue
            try:
                if ext == ".pdf":
                    txt = pdf_text(path)
                elif ext in (".pptx",):
                    txt = pptx_text(path)
                elif ext == ".ppt":
                    txt = ppt_text(path, out)
                else:
                    continue
            except Exception as e:
                print(f"FAIL {base}: {e}")
                continue
            words = len(txt.split())
            if words < 30:
                print(f"THIN {dest_slug}/{base}: {words} words")
                continue
            open(out, "w", encoding="utf-8").write(txt)
            made.append((dest_slug, base, words))
    for d, b, w in made:
        print(f"{d} :: {b} :: {w} words")
    print(f"\nextracted {len(made)} files")

if __name__ == "__main__":
    main()
