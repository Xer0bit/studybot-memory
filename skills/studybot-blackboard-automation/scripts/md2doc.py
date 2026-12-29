#!/usr/bin/env python3
"""Build a submission-ready academic PDF: cover page, contents, running header,
Word-style tables, embedded figures, page numbers, APA hanging-indent references.

Use this instead of md2pdf_figs.py when the document has to look like something a
student actually handed in (cover, contents, header, ruled tables). md2pdf_figs.py
is still the right tool for a review copy that only needs text plus figures.

Run with the SYSTEM interpreter -- reportlab lives there, not in the Hermes venv:
    /usr/bin/python3 md2doc.py doc.md out.pdf /path/to/logo.png

Markdown subset: # ## ### headings, paragraphs, > blockquotes, - bullets,
pipe tables, ![caption](path) images resolved relative to the markdown file, a
literal line `:::pagebreak`, and a `TABLECAP: **Table N.** text` line which renders
as a numbered table caption above the table that follows it.

Front matter is the first `---` fenced block of `key: value` lines. Recognised
keys: university, faculty, programme, title, subtitle, course, student, studentid,
lecturer, date, location, wordcount. Missing keys are omitted from the cover table,
so a cover with only title+student still renders.

Set `plain: yes` in that block to skip the cover page and contents entirely and
render a title block at the top of page one instead. Use it whenever the brief caps
the page count (the STP reflection is three pages), because a cover plus contents
there consumes most of the allowance and the delivered file is over the limit.
"""
import re
import sys
from pathlib import Path

from reportlab.lib import colors
from reportlab.lib.enums import TA_CENTER, TA_JUSTIFY, TA_LEFT
from reportlab.lib.pagesizes import A4
from reportlab.lib.styles import ParagraphStyle
from reportlab.lib.units import mm
from reportlab.lib.utils import ImageReader
from reportlab.platypus import (BaseDocTemplate, Frame, Image, KeepTogether, PageBreak,
                                PageTemplate, Paragraph, Spacer, Table, TableStyle)

INK = colors.HexColor("#111111")
GREY = colors.HexColor("#555555")
LIGHT = colors.HexColor("#e8edf3")
BORDER = colors.HexColor("#8fa3b8")
ACCENT = colors.HexColor("#16324f")

SERIF, SERIF_B, SERIF_I = "Times-Roman", "Times-Bold", "Times-Italic"

BODY = ParagraphStyle("b", fontName=SERIF, fontSize=11, leading=16.5, alignment=TA_JUSTIFY,
                      textColor=INK, spaceAfter=8)
H1 = ParagraphStyle("h1", fontName=SERIF_B, fontSize=15, leading=19, textColor=INK,
                    spaceBefore=15, spaceAfter=7, alignment=TA_LEFT)
H2 = ParagraphStyle("h2", fontName=SERIF_B, fontSize=12.5, leading=16, textColor=INK,
                    spaceBefore=12, spaceAfter=5)
H3 = ParagraphStyle("h3", fontName=SERIF_I, fontSize=11.5, leading=15, spaceBefore=10, spaceAfter=4)
QUOTE = ParagraphStyle("q", parent=BODY, leftIndent=10 * mm, rightIndent=8 * mm, fontName=SERIF_I,
                       spaceBefore=4, spaceAfter=10)
BULLET = ParagraphStyle("bl", parent=BODY, leftIndent=6 * mm, bulletIndent=2 * mm, spaceAfter=3)
CAPTION = ParagraphStyle("cap", fontName=SERIF_I, fontSize=9, leading=12, textColor=GREY,
                         alignment=TA_LEFT, spaceBefore=3, spaceAfter=11)
# APA 7: first line flush left, continuation lines indented.
REF = ParagraphStyle("ref", fontName=SERIF, fontSize=10.5, leading=15, alignment=TA_LEFT,
                     textColor=INK, leftIndent=8 * mm, firstLineIndent=-8 * mm, spaceAfter=5)
# Numbered table captions sit above the table, tighter than a figure caption.
TCAP = ParagraphStyle("tcap", fontName=SERIF, fontSize=8.8, leading=11.5, textColor=INK,
                      alignment=TA_LEFT, spaceBefore=8, spaceAfter=3.5)
CELL = ParagraphStyle("cell", fontName=SERIF, fontSize=8.6, leading=11, textColor=INK)
CELL_H = ParagraphStyle("cellh", fontName=SERIF_B, fontSize=8.6, leading=11, textColor=INK)


def inline(t):
    t = t.replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;")
    t = re.sub(r"\*\*(.+?)\*\*", r"<b>\1</b>", t)
    t = re.sub(r"(?<!\*)\*([^*]+?)\*(?!\*)", r"<i>\1</i>", t)
    return t


def read_front(lines):
    fm = {}
    if lines and lines[0].strip() == "---":
        i = 1
        while i < len(lines) and lines[i].strip() != "---":
            if ":" in lines[i]:
                k, v = lines[i].split(":", 1)
                fm[k.strip().lower()] = v.strip()
            i += 1
        return fm, lines[i + 1:]
    return fm, lines


def cover(fm, logo_path):
    st = [Spacer(1, 12 * mm)]
    if logo_path and Path(logo_path).exists():
        iw, ih = ImageReader(str(logo_path)).getSize()
        w = 52 * mm
        st.append(Image(str(logo_path), width=w, height=w * ih / iw))
        st.append(Spacer(1, 16 * mm))

    def line(txt, size=11, bold=False, space=2.5):
        return Paragraph(txt, ParagraphStyle("c", fontName=SERIF_B if bold else SERIF,
                                             fontSize=size, leading=size * 1.45,
                                             alignment=TA_LEFT, textColor=INK, spaceAfter=space))

    st.append(line(fm.get("university", ""), 12.5, True))
    st.append(line(fm.get("faculty", "")))
    st.append(line(fm.get("programme", "")))
    st.append(Spacer(1, 26 * mm))
    st.append(Paragraph(fm.get("title", ""), ParagraphStyle(
        "t", fontName=SERIF_B, fontSize=23, leading=28, textColor=ACCENT, spaceAfter=6)))
    if fm.get("subtitle"):
        st.append(Paragraph(fm["subtitle"], ParagraphStyle(
            "s", fontName=SERIF, fontSize=14, leading=19, textColor=INK, spaceAfter=4)))
    st.append(Spacer(1, 8 * mm))

    rows = [["Course", fm.get("course", "")],
            ["Student", fm.get("student", "")],
            ["Student number", fm.get("studentid", "")],
            ["Lecturer", fm.get("lecturer", "")],
            ["Submission date", fm.get("date", "")],
            ["Location", fm.get("location", "")],
            ["Word count", fm.get("wordcount", "")]]
    data = [[Paragraph(f"<b>{k}</b>", CELL), Paragraph(v, CELL)] for k, v in rows if v]
    if data:
        t = Table(data, colWidths=[38 * mm, 105 * mm])
        t.setStyle(TableStyle([
            ("VALIGN", (0, 0), (-1, -1), "TOP"),
            ("LINEBELOW", (0, 0), (-1, -2), 0.4, BORDER),
            ("BOTTOMPADDING", (0, 0), (-1, -1), 5),
            ("TOPPADDING", (0, 0), (-1, -1), 5),
        ]))
        st.append(t)
    st.append(PageBreak())
    return st


def contents(entries):
    st = [Paragraph("Contents", ParagraphStyle("tc", fontName=SERIF_B, fontSize=15,
                                               textColor=INK, spaceAfter=10))]
    for lvl, txt in entries:
        if lvl > 2:
            continue
        st.append(Paragraph(txt, ParagraphStyle(
            "to", fontName=SERIF_B if lvl == 1 else SERIF, fontSize=10.5, leading=15,
            leftIndent=(0 if lvl == 1 else 9) * mm, textColor=INK, spaceAfter=1.5)))
    st.append(PageBreak())
    return st


def build(md, out, logo=None):
    base = Path(md).resolve().parent
    lines = Path(md).read_text(encoding="utf-8").splitlines()
    fm, lines = read_front(lines)

    entries = []
    for ln in lines:
        s = ln.strip()
        if s.startswith("## "):
            entries.append((2, s[3:]))
        elif s.startswith("# "):
            entries.append((1, s[2:]))

    plain = str(fm.get("plain", "")).lower() in ("yes", "true", "1")
    if plain:
        # A page-capped document (a 3-page reflection, say) cannot afford a cover
        # AND a contents page, since they consume most of the budget. A title
        # block on page one keeps the delivered page count equal to the real one.
        head = []
        for k in ("title", "subtitle", "student", "studentid", "course"):
            if fm.get(k):
                head.append(Paragraph(inline(fm[k]), ParagraphStyle(
                    "ph",
                    fontName=SERIF_B if k == "title" else SERIF,
                    fontSize=15 if k == "title" else 10,
                    leading=19 if k == "title" else 13,
                    textColor=ACCENT if k == "title" else INK,
                    spaceAfter=4 if k == "title" else 1.5)))
        head.append(Spacer(1, 5 * mm))
        story = head
    else:
        story = cover(fm, logo) + contents(entries)
    i, in_refs = 0, False

    while i < len(lines):
        s = lines[i].strip()
        if not s:
            i += 1
            continue
        if s == ":::pagebreak":
            story.append(PageBreak()); i += 1; continue

        m = re.fullmatch(r"!\[([^\]]*)\]\(([^)]+)\)", s)
        if m:
            cap, src = m.group(1), m.group(2)
            p = base / src
            if p.exists():
                iw, ih = ImageReader(str(p)).getSize()
                w = min(150 * mm, iw * 0.26)
                story.append(KeepTogether([Spacer(1, 2 * mm),
                                           Image(str(p), width=w, height=w * ih / iw),
                                           Paragraph(inline(cap), CAPTION)]))
            else:
                story.append(Paragraph(f"[missing: {src}]", CAPTION))
            i += 1; continue

        if s.startswith("### "):
            story.append(Paragraph(inline(s[4:]), H3)); i += 1; continue
        if s.startswith("## "):
            story.append(Paragraph(inline(s[3:]), H2)); i += 1; continue
        if s.startswith("# "):
            in_refs = s[2:].strip().lower().startswith("references")
            story.append(Paragraph(inline(s[2:]), H1)); i += 1; continue
        if s.startswith("TABLECAP:"):
            story.append(Paragraph(inline(s[len("TABLECAP:"):].strip()), TCAP))
            i += 1; continue
        if re.fullmatch(r"-{3,}", s):
            i += 1; continue

        if s.startswith(">"):
            buf = []
            while i < len(lines) and lines[i].strip().startswith(">"):
                buf.append(lines[i].strip().lstrip(">").strip()); i += 1
            story.append(Paragraph(inline(" ".join(buf)), QUOTE)); continue

        if s.startswith("|") and i + 1 < len(lines) and set(lines[i + 1].strip()) <= set("|-: "):
            blk = []
            while i < len(lines) and lines[i].strip().startswith("|"):
                blk.append(lines[i]); i += 1
            rows = []
            for ln in blk:
                cells = [c.strip() for c in ln.strip().strip("|").split("|")]
                if all(re.fullmatch(r":?-{2,}:?", c) for c in cells if c):
                    continue
                rows.append(cells)
            if rows:
                n = max(len(r) for r in rows)
                rows = [r + [""] * (n - len(r)) for r in rows]
                data = [[Paragraph(inline(c), CELL_H if ri == 0 else CELL) for c in r]
                        for ri, r in enumerate(rows)]
                # Column widths. Two rules learned the hard way:
                #  1. a column narrower than its longest word breaks that word mid-glyph
                #     (a header reading "Determinan / t"), so every column gets a floor
                #     derived from its longest unbreakable word;
                #  2. the widths must sum to exactly the frame width. Re-applying a floor
                #     AFTER rescaling can leave the table wider than the page, and reportlab
                #     then loops instead of erroring, so the build hangs with no output.
                AVAIL = 150 * mm
                lens, mins = [], []
                for c in range(n):
                    vals = [len(rows[r][c]) for r in range(len(rows))]
                    lens.append(max(6, sum(vals) / len(vals)) ** 0.75)
                    longest = max((len(w) for r in rows for w in r[c].split()), default=6)
                    mins.append(max(11 * mm, min(longest * 1.6 * mm, AVAIL / n * 1.6)))
                if sum(mins) >= AVAIL * 0.95:
                    colw = [AVAIL / n] * n
                else:
                    spare = AVAIL - sum(mins)
                    tw = sum(lens)
                    colw = [mins[c] + spare * lens[c] / tw for c in range(n)]
                colw = [w * AVAIL / sum(colw) for w in colw]
                t = Table(data, colWidths=colw, repeatRows=1)
                t.setStyle(TableStyle([
                    ("BACKGROUND", (0, 0), (-1, 0), LIGHT),
                    ("GRID", (0, 0), (-1, -1), 0.5, BORDER),
                    ("VALIGN", (0, 0), (-1, -1), "TOP"),
                    ("LEFTPADDING", (0, 0), (-1, -1), 4),
                    ("RIGHTPADDING", (0, 0), (-1, -1), 4),
                    ("TOPPADDING", (0, 0), (-1, -1), 3),
                    ("BOTTOMPADDING", (0, 0), (-1, -1), 3),
                ]))
                story.append(t); story.append(Spacer(1, 5 * mm))
            continue

        if re.match(r"^- ", s):
            while i < len(lines) and re.match(r"^- ", lines[i].strip()):
                story.append(Paragraph(inline(lines[i].strip()[2:]), BULLET, bulletText="•")); i += 1
            story.append(Spacer(1, 2 * mm)); continue

        buf = [s]; i += 1
        while i < len(lines) and lines[i].strip() and not re.match(
                r"^(#{1,3} |\| |-{3,}|>|!\[|- |:::pagebreak)", lines[i].strip()):
            buf.append(lines[i].strip()); i += 1
        story.append(Paragraph(inline(" ".join(buf)), REF if in_refs else BODY))

    doc = BaseDocTemplate(str(out), pagesize=A4, leftMargin=26 * mm, rightMargin=26 * mm,
                          topMargin=24 * mm, bottomMargin=22 * mm,
                          title=fm.get("title", ""), author=fm.get("student", ""))
    frame = Frame(doc.leftMargin, doc.bottomMargin, doc.width, doc.height, id="f")
    who = f"{fm.get('student','')} · {fm.get('studentid','')} · {fm.get('course','')}"

    def paper(canv, d):
        canv.saveState()
        if d.page > 1:
            canv.setFont(SERIF, 8.5); canv.setFillColor(GREY)
            canv.drawString(doc.leftMargin, A4[1] - 15 * mm, who)
            canv.setStrokeColor(BORDER); canv.setLineWidth(0.4)
            canv.line(doc.leftMargin, A4[1] - 17 * mm, A4[0] - doc.rightMargin, A4[1] - 17 * mm)
            canv.setFont(SERIF, 9)
            canv.drawCentredString(A4[0] / 2, 13 * mm, str(d.page))
        canv.restoreState()

    doc.addPageTemplates([PageTemplate(id="p", frames=[frame], onPage=paper)])
    doc.build(story)
    return out


if __name__ == "__main__":
    print("PDF:", build(sys.argv[1], sys.argv[2], sys.argv[3] if len(sys.argv) > 3 else None))
