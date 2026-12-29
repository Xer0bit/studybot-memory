#!/usr/bin/env python3
"""Minimal markdown -> PDF renderer for the assignment drafts (headings, bullets, tables, quotes)."""
import os, re, sys
from reportlab.lib import colors
from reportlab.lib.pagesizes import A4
from reportlab.lib.styles import ParagraphStyle, getSampleStyleSheet
from reportlab.lib.units import mm
from reportlab.platypus import (BaseDocTemplate, Frame, PageTemplate, Paragraph, Spacer, Table,
                                TableStyle, PageBreak, KeepTogether)

M = 16 * mm
PW, PH = A4
CW = PW - 2 * M
ss = getSampleStyleSheet()
H1 = ParagraphStyle("H1", parent=ss["Heading1"], fontSize=15, leading=19, spaceAfter=5)
H2 = ParagraphStyle("H2", parent=ss["Heading2"], fontSize=12, leading=15, spaceBefore=8, spaceAfter=3,
                    textColor=colors.HexColor("#1a3d6d"))
H3 = ParagraphStyle("H3", parent=ss["Heading3"], fontSize=10, leading=13, spaceBefore=6, spaceAfter=2,
                    textColor=colors.HexColor("#444444"))
BODY = ParagraphStyle("BODY", parent=ss["BodyText"], fontSize=9, leading=12.2, spaceAfter=3)
BUL = ParagraphStyle("BUL", parent=BODY, leftIndent=10, bulletIndent=1)
QUOTE = ParagraphStyle("QUOTE", parent=BODY, leftIndent=10, textColor=colors.HexColor("#333333"),
                       backColor=colors.HexColor("#f3f3f3"), borderPadding=4)
CELL = ParagraphStyle("CELL", parent=BODY, fontSize=7.4, leading=9.4, spaceAfter=0)
CELLB = ParagraphStyle("CELLB", parent=CELL, fontName="Helvetica-Bold")


def inline(t):
    t = (t.replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;"))
    t = re.sub(r"\*\*(.+?)\*\*", r"<b>\1</b>", t)
    t = re.sub(r"(?<!\*)\*([^*]+?)\*(?!\*)", r"<i>\1</i>", t)
    t = re.sub(r"`([^`]+)`", r"<font face='Courier'>\1</font>", t)
    return t


def make_table(rows):
    header, body = rows[0], rows[1:]
    ncol = max(len(r) for r in rows)
    rows = [r + [""] * (ncol - len(r)) for r in rows]
    # width by content length, with a floor
    lens = [max(4, max(len(r[i]) for r in rows)) for i in range(ncol)]
    tot = sum(lens)
    widths = [max(CW * 0.12, CW * l / tot) for l in lens]
    scale = CW / sum(widths)
    widths = [w * scale for w in widths]
    data = [[Paragraph(inline(c), CELLB if i == 0 else CELL) for c in row] for i, row in enumerate(rows)]
    t = Table(data, colWidths=widths, repeatRows=1)
    t.setStyle(TableStyle([
        ("GRID", (0, 0), (-1, -1), 0.35, colors.HexColor("#c3c3c3")),
        ("VALIGN", (0, 0), (-1, -1), "TOP"),
        ("BACKGROUND", (0, 0), (-1, 0), colors.HexColor("#e8edf4")),
        ("LEFTPADDING", (0, 0), (-1, -1), 3), ("RIGHTPADDING", (0, 0), (-1, -1), 3),
        ("TOPPADDING", (0, 0), (-1, -1), 2), ("BOTTOMPADDING", (0, 0), (-1, -1), 2)]))
    return t


def parse(md):
    lines = md.split("\n")
    story, i = [], 0
    while i < len(lines):
        ln = lines[i]
        s = ln.strip()
        if not s:
            i += 1
            continue
        if s.startswith("|"):
            rows = []
            while i < len(lines) and lines[i].strip().startswith("|"):
                raw = lines[i].strip().strip("|")
                cells = [c.strip() for c in raw.split("|")]
                if not all(re.fullmatch(r":?-{2,}:?", c or "---") for c in cells):
                    rows.append(cells)
                i += 1
            if rows:
                story.append(make_table(rows))
                story.append(Spacer(1, 5))
            continue
        if s.startswith("# "):
            story.append(Paragraph(inline(s[2:]), H1)); i += 1; continue
        if s.startswith("## "):
            story.append(Paragraph(inline(s[3:]), H2)); i += 1; continue
        if s.startswith("### "):
            story.append(Paragraph(inline(s[4:]), H3)); i += 1; continue
        if s.startswith("> "):
            story.append(Paragraph(inline(s[2:]), QUOTE)); i += 1; continue
        if s == "---":
            story.append(Spacer(1, 6)); i += 1; continue
        m = re.match(r"^([-*·])\s+(.*)$", s)
        if m:
            story.append(Paragraph(inline(m.group(2)), BUL, bulletText="•")); i += 1; continue
        m = re.match(r"^(\d+)\.\s+(.*)$", s)
        if m:
            story.append(Paragraph(inline(m.group(2)), BUL, bulletText=f"{m.group(1)}.")); i += 1; continue
        # paragraph: join following non-empty, non-special lines
        para = [s]
        i += 1
        while i < len(lines):
            nxt = lines[i].strip()
            if not nxt or nxt.startswith(("#", "|", ">", "-", "*", "·", "---")) or re.match(r"^\d+\.\s", nxt):
                break
            para.append(nxt); i += 1
        story.append(Paragraph(inline(" ".join(para)), BODY))
    return story


def build(src, dst, title):
    story = parse(open(src, encoding="utf-8").read())
    doc = BaseDocTemplate(dst, pagesize=A4, leftMargin=M, rightMargin=M, topMargin=M, bottomMargin=16 * mm,
                          title=title, author="Hermes Agent for Muhammad / Ahmad Kaleem")
    doc.addPageTemplates([PageTemplate(id="m", frames=[Frame(M, 16 * mm, CW, PH - M - 16 * mm, id="f")],
                                       onPage=lambda c, d: (c.saveState(), c.setFont("Helvetica", 7),
                                                            c.setFillColor(colors.HexColor("#777")),
                                                            c.drawString(M, 9 * mm, title),
                                                            c.drawRightString(PW - M, 9 * mm, f"page {d.page}"),
                                                            c.restoreState()))])
    doc.build(story)
    print("PDF:", dst, os.path.getsize(dst), "bytes")


if __name__ == "__main__":
    base = "/home/xer0bit/Desktop/StudyBot/study/assignments"
    build(f"{base}/BI_Intervention_Mapping_DRAFT.md", f"{base}/BI_Intervention_Mapping_DRAFT_test.pdf",
          "Behavioural Interventions - assignment draft (test copy, not for submission)")
    build(f"{base}/STP_case_study_DRAFT.md", f"{base}/STP_case_study_DRAFT_test.pdf",
          "Sustainable Transportation Policy - case study draft (test copy, not for submission)")
