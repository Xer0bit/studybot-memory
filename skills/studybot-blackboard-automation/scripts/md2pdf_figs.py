#!/usr/bin/env python3
"""Render a small markdown subset to PDF with EMBEDDED images and pipe tables.

Why this exists next to the pdf skill's md_to_pdf.py: that script handles headings,
bullets, blockquotes and pipe tables but has no image support at all, so every
`![Figure 1](fig/x.png)` line renders as nothing and the deliverable ships without
its figures. For a graded document the figures carry the argument, so they must be
on the page. No pandoc / weasyprint on this host either, so reportlab it is.

Supports: # ## ### headings, paragraphs, > blockquotes, - bullets, pipe tables,
![caption](path) images resolved relative to the markdown file, **bold**, *italic*.

Run with the SYSTEM interpreter (reportlab 5 lives there, not in the hermes venv):
    /usr/bin/python3 md2pdf_figs.py in.md out.pdf "Document Title"

Figure numbering lives in the CAPTION text, never baked into the image: the chart's
own matplotlib title cannot be renumbered when the document order changes, and a
chart titled "Figure 2" sitting under a caption that says "Figure 1" is the kind of
defect a marker notices immediately.
"""
import re
import sys
from pathlib import Path

from reportlab.lib import colors
from reportlab.lib.enums import TA_JUSTIFY, TA_LEFT
from reportlab.lib.pagesizes import A4
from reportlab.lib.styles import ParagraphStyle
from reportlab.lib.units import mm
from reportlab.platypus import (BaseDocTemplate, Frame, Image, KeepTogether, PageTemplate,
                                Paragraph, Spacer, Table, TableStyle)

INK = colors.HexColor("#1a1a1a")
GREY = colors.HexColor("#5a5a5a")
RULE = colors.HexColor("#c8ccd2")
HEAD = colors.HexColor("#16324f")

BODY = ParagraphStyle("body", fontName="Times-Roman", fontSize=10.5, leading=15.2,
                      alignment=TA_JUSTIFY, textColor=INK, spaceAfter=7)
H1 = ParagraphStyle("h1", fontName="Times-Bold", fontSize=17, leading=21, textColor=HEAD,
                    spaceAfter=4)
H2 = ParagraphStyle("h2", fontName="Times-Bold", fontSize=13, leading=16, textColor=HEAD,
                    spaceBefore=13, spaceAfter=5)
H3 = ParagraphStyle("h3", fontName="Times-BoldItalic", fontSize=11, leading=14, textColor=HEAD,
                    spaceBefore=10, spaceAfter=4)
QUOTE = ParagraphStyle("quote", parent=BODY, leftIndent=9 * mm, rightIndent=6 * mm,
                       fontName="Times-Italic", borderPadding=4, spaceBefore=3, spaceAfter=9)
BULLET = ParagraphStyle("bullet", parent=BODY, leftIndent=5 * mm, bulletIndent=1.5 * mm,
                        spaceAfter=3)
CAPTION = ParagraphStyle("cap", fontName="Times-Italic", fontSize=8.5, leading=11,
                         textColor=GREY, alignment=TA_LEFT, spaceBefore=3, spaceAfter=9)


def inline(text):
    """Escape XML then apply **bold** and *italic*."""
    text = text.replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;")
    text = re.sub(r"\*\*(.+?)\*\*", r"<b>\1</b>", text)
    text = re.sub(r"(?<!\*)\*([^*]+?)\*(?!\*)", r"<i>\1</i>", text)
    return text


def split_table(lines):
    rows = []
    for ln in lines:
        cells = [c.strip() for c in ln.strip().strip("|").split("|")]
        if all(re.fullmatch(r":?-{2,}:?", c) for c in cells if c):
            continue
        rows.append(cells)
    return rows


def build(md_path, out_path, title=""):
    md_path = Path(md_path).resolve()
    base = md_path.parent
    lines = md_path.read_text(encoding="utf-8").splitlines()

    story, i = [], 0
    while i < len(lines):
        s = lines[i].strip()
        if not s:
            i += 1
            continue

        m = re.fullmatch(r"!\[([^\]]*)\]\(([^)]+)\)", s)
        if m:
            alt, src = m.group(1), m.group(2)
            p = base / src
            if p.exists():
                from reportlab.lib.utils import ImageReader
                iw, ih = ImageReader(str(p)).getSize()
                w = min(152 * mm, iw * 0.26)
                h = w * ih / iw
                story.append(KeepTogether([Image(str(p), width=w, height=h),
                                           Paragraph(inline(alt), CAPTION)]))
            else:
                story.append(Paragraph(f"[missing figure: {src}]", CAPTION))
            i += 1
            continue

        if s.startswith("### "):
            story.append(Paragraph(inline(s[4:]), H3)); i += 1; continue
        if s.startswith("## "):
            story.append(Paragraph(inline(s[3:]), H2)); i += 1; continue
        if s.startswith("# "):
            story.append(Paragraph(inline(s[2:]), H1)); i += 1; continue

        if re.fullmatch(r"-{3,}", s):
            story.append(Spacer(1, 4 * mm)); i += 1; continue

        if s.startswith("> "):
            buf = []
            while i < len(lines) and lines[i].strip().startswith(">"):
                buf.append(lines[i].strip().lstrip(">").strip()); i += 1
            story.append(Paragraph(inline(" ".join(buf)), QUOTE))
            continue

        if s.startswith("|") and i + 1 < len(lines) and set(lines[i + 1].strip()) <= set("|-: "):
            blk = []
            while i < len(lines) and lines[i].strip().startswith("|"):
                blk.append(lines[i]); i += 1
            rows = split_table(blk)
            if rows:
                ncol = max(len(r) for r in rows)
                rows = [r + [""] * (ncol - len(r)) for r in rows]
                data = [[Paragraph(f"<b>{inline(c)}</b>" if ri == 0 else inline(c),
                                   ParagraphStyle("tc", fontName="Times-Roman", fontSize=8.4,
                                                  leading=10.6, textColor=INK))
                         for c in r] for ri, r in enumerate(rows)]
                colw = 152 * mm / ncol
                t = Table(data, colWidths=[colw] * ncol, repeatRows=1)
                t.setStyle(TableStyle([
                    ("BACKGROUND", (0, 0), (-1, 0), colors.HexColor("#eef1f5")),
                    ("LINEBELOW", (0, 0), (-1, 0), 0.7, HEAD),
                    ("GRID", (0, 0), (-1, -1), 0.25, RULE),
                    ("VALIGN", (0, 0), (-1, -1), "TOP"),
                    ("LEFTPADDING", (0, 0), (-1, -1), 3.5),
                    ("RIGHTPADDING", (0, 0), (-1, -1), 3.5),
                    ("TOPPADDING", (0, 0), (-1, -1), 2.5),
                    ("BOTTOMPADDING", (0, 0), (-1, -1), 2.5),
                ]))
                story.append(t)
                story.append(Spacer(1, 4 * mm))
            continue

        if re.match(r"^- ", s):
            while i < len(lines) and re.match(r"^- ", lines[i].strip()):
                story.append(Paragraph(inline(lines[i].strip()[2:]), BULLET, bulletText="\u2022"))
                i += 1
            story.append(Spacer(1, 2 * mm))
            continue

        buf = [s]
        i += 1
        while i < len(lines) and lines[i].strip() and not re.match(
                r"^(#{1,3} |\| |-{3,}|> |!\[|- )", lines[i].strip()):
            buf.append(lines[i].strip()); i += 1
        story.append(Paragraph(inline(" ".join(buf)), BODY))

    doc = BaseDocTemplate(str(out_path), pagesize=A4,
                          leftMargin=27 * mm, rightMargin=27 * mm,
                          topMargin=22 * mm, bottomMargin=20 * mm, title=title, author="")
    frame = Frame(doc.leftMargin, doc.bottomMargin, doc.width, doc.height, id="f")

    def footer(canv, docu):
        canv.saveState()
        canv.setFont("Times-Roman", 8.5)
        canv.setFillColor(GREY)
        canv.drawCentredString(A4[0] / 2, 12 * mm, str(docu.page))
        canv.restoreState()

    doc.addPageTemplates([PageTemplate(id="main", frames=[frame], onPage=footer)])
    doc.build(story)
    return out_path


if __name__ == "__main__":
    src, out = sys.argv[1], sys.argv[2]
    t = sys.argv[3] if len(sys.argv) > 3 else ""
    print("PDF:", build(src, out, t))
