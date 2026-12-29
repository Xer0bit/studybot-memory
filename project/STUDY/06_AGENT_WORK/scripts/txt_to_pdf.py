#!/usr/bin/env python3
"""Render a plain-text lecture transcript as a readable A4 PDF.

Kept inside STUDY/06_AGENT_WORK/scripts so the scratch pruner cannot delete it again.
Usage: txt_to_pdf.py <input.txt> <output.pdf> <title> [subtitle] [course]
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
    return s.replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;")


def main():
    src, out, title = sys.argv[1], sys.argv[2], sys.argv[3]
    subtitle = sys.argv[4] if len(sys.argv) > 4 else ""
    course = sys.argv[5] if len(sys.argv) > 5 else "Behavioural Interventions_DL (4324), 2026-2027"

    text = Path(src).read_text(encoding="utf-8").strip()
    paras = [p.strip() for p in text.split("\n") if p.strip()]
    words = len(text.split())

    story = [
        Spacer(1, 30 * mm),
        Paragraph(esc(title), TITLE),
    ]
    if subtitle:
        story.append(Paragraph(esc(subtitle), SUB))
    for line in (course,
                 "Ahmad Kaleem · 2502818",
                 "Verbatim transcript, %s words" % f"{words:,}",
                 "Master of Transportation Sciences, distance learning"):
        story.append(Paragraph(esc(line), META))
    story += [
        Spacer(1, 10 * mm),
        Paragraph("<i>Transcribed from the recorded lecture. Filler words and false starts are "
                  "retained so the text stays searchable and quotable; nothing has been "
                  "summarised.</i>", META),
        PageBreak(),
        Paragraph("Transcript", H),
    ]
    for p in paras:
        story.append(Paragraph(esc(p), BODY))

    doc = BaseDocTemplate(out, pagesize=A4, leftMargin=26 * mm, rightMargin=26 * mm,
                          topMargin=24 * mm, bottomMargin=22 * mm, title=title,
                          author="Ahmad Kaleem")
    frame = Frame(doc.leftMargin, doc.bottomMargin, doc.width, doc.height, id="f")

    def deco(canv, d):
        canv.saveState()
        if d.page > 1:
            canv.setFont("Times-Roman", 8.5)
            canv.setFillColor(GREY)
            canv.drawString(doc.leftMargin, A4[1] - 15 * mm, "Ahmad Kaleem · 2502818 · %s" % title[:60])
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
    main()
