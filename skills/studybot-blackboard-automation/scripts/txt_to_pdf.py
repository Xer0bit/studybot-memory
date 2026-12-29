#!/usr/bin/env python3
"""Render a plain-text lecture transcript as a readable A4 PDF.

Why: the user reads PDFs, not .txt, and "the video lectures as PDF" is a recurring ask. A transcript
with a cover, running header and page numbers reads as a study document; a bare .txt reads as a dump.

Usage:
    txt_to_pdf.py <input.txt> <output.pdf> <title> [subtitle] [course line]

Run with /usr/bin/python3 -- reportlab lives in the system interpreter, not the Hermes venv.
"""
import sys
from pathlib import Path

from reportlab.lib import colors
from reportlab.lib.enums import TA_JUSTIFY, TA_LEFT
from reportlab.lib.pagesizes import A4
from reportlab.lib.styles import ParagraphStyle
from reportlab.lib.units import mm
from reportlab.platypus import (BaseDocTemplate, Frame, PageBreak, PageTemplate,
                                Paragraph, Spacer)

INK = colors.HexColor("#111111")
GREY = colors.HexColor("#555555")
NAVY = colors.HexColor("#16324f")
BORDER = colors.HexColor("#b8c4d0")

TITLE = ParagraphStyle("t", fontName="Times-Bold", fontSize=20, leading=24,
                       textColor=NAVY, alignment=TA_LEFT, spaceAfter=6)
SUB = ParagraphStyle("s", fontName="Times-Roman", fontSize=12, leading=16,
                     textColor=INK, alignment=TA_LEFT, spaceAfter=18)
META = ParagraphStyle("m", fontName="Times-Roman", fontSize=10, leading=14,
                      textColor=GREY, alignment=TA_LEFT, spaceAfter=3)
H = ParagraphStyle("h", fontName="Times-Bold", fontSize=13, leading=17,
                   textColor=INK, spaceBefore=10, spaceAfter=8)
BODY = ParagraphStyle("b", fontName="Times-Roman", fontSize=10.5, leading=15.5,
                      alignment=TA_JUSTIFY, textColor=INK, spaceAfter=7)


def esc(s):
    """Paragraph parses a mini-HTML, so escape before drawing."""
    return s.replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;")


def build(src, out, title, subtitle="", course=""):
    text = Path(src).read_text(encoding="utf-8").strip()
    paras = [p.strip() for p in text.split("\n") if p.strip()]
    words = len(text.split())

    story = [Spacer(1, 30 * mm), Paragraph(esc(title), TITLE)]
    if subtitle:
        story.append(Paragraph(esc(subtitle), SUB))
    for line in (course, "Ahmad Kaleem \u00b7 2502818",
                 "Verbatim transcript, %s words" % f"{words:,}",
                 "Master of Transportation Sciences, distance learning"):
        if line:
            story.append(Paragraph(esc(line), META))
    story += [
        Spacer(1, 10 * mm),
        Paragraph("<i>Transcribed from the recorded lecture. Filler words and false starts are "
                  "retained so the text stays searchable and quotable; nothing has been "
                  "summarised.</i>", META),
        PageBreak(),
        Paragraph("Transcript", H),
    ]
    story += [Paragraph(esc(p), BODY) for p in paras]

    doc = BaseDocTemplate(out, pagesize=A4, leftMargin=26 * mm, rightMargin=26 * mm,
                          topMargin=24 * mm, bottomMargin=22 * mm, title=title,
                          author="Ahmad Kaleem")
    frame = Frame(doc.leftMargin, doc.bottomMargin, doc.width, doc.height, id="f")

    def deco(canv, d):
        canv.saveState()
        if d.page > 1:
            canv.setFont("Times-Roman", 8.5)
            canv.setFillColor(GREY)
            canv.drawString(doc.leftMargin, A4[1] - 15 * mm,
                            "Ahmad Kaleem \u00b7 2502818 \u00b7 %s" % title[:60])
            canv.setStrokeColor(BORDER)
            canv.setLineWidth(0.4)
            canv.line(doc.leftMargin, A4[1] - 17 * mm, A4[0] - doc.rightMargin, A4[1] - 17 * mm)
            canv.setFont("Times-Roman", 9)
            canv.drawCentredString(A4[0] / 2, 13 * mm, str(d.page))
        canv.restoreState()

    doc.addPageTemplates([PageTemplate(id="p", frames=[frame], onPage=deco)])
    doc.build(story)
    print("PDF:", out, words, "words")


if __name__ == "__main__":
    a = sys.argv[1:]
    if len(a) < 3:
        sys.exit(__doc__)
    build(a[0], a[1], a[2], a[3] if len(a) > 3 else "", a[4] if len(a) > 4 else "")
