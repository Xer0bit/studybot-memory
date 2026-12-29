#!/usr/bin/env python3
"""Build per-course CHEAT SHEET BOOK pdfs from the markdown cheat sheets.

Input : STUDY/06_AGENT_WORK/cheatsheets/<NN>_<Course>.md
Output: STUDY/<NN>_<Course>/<NN> - cheat sheet book.pdf
        STUDY/00 - ALL COURSES cheat sheet book.pdf   (concatenation + master cover)

Layout: cover, then one card per topic, two cards per A4 page. A card that does
not fit its slot is trimmed (TRAP, then 2nd Q, then last DEF) rather than
shrunk, and the trim is reported. Every page carries the course name, the topic
range and a page number, so the printed book is usable on its own.

Run with /usr/bin/python3 (reportlab 5.x lives there, not in the hermes venv).
"""
import re
import subprocess
import sys
from pathlib import Path

from reportlab.lib import colors
from reportlab.lib.pagesizes import A4
from reportlab.lib.styles import ParagraphStyle
from reportlab.lib.units import mm
from reportlab.pdfgen import canvas as pdfcanvas
from reportlab.platypus import (BaseDocTemplate, Frame, KeepTogether, NextPageTemplate,
                                PageBreak, PageTemplate, Paragraph, Spacer, Table, TableStyle)

ROOT = Path("/home/xer0bit/Desktop/StudyBot/STUDY")
SRC = ROOT / "06_AGENT_WORK" / "cheatsheets"

NAVY = colors.HexColor("#1a3d6d")
INK = colors.HexColor("#15181d")
GREY = colors.HexColor("#6b7280")
AMBER = colors.HexColor("#f3b23c")
AMBER_BG = colors.HexColor("#fdf3dc")
BOX_BG = colors.HexColor("#f4f5f7")
RED = colors.HexColor("#a3232b")
RULE = colors.HexColor("#d7dbe2")

M = 13 * mm
PW, PH = A4
CW = PW - 2 * M
GAP = 6 * mm
SLOT_H = (PH - 2 * M - GAP - 12 * mm) / 2.0  # 12mm reserved for the running header

FONT = "Helvetica"
FONTB = "Helvetica-Bold"
FONTI = "Helvetica-Oblique"
MONO = "Courier"

GLYPHS = {
    "\u2212": "-", "\u2013": "-", "\u2014": "-", "\u2018": "'", "\u2019": "'",
    "\u201c": '"', "\u201d": '"', "\u2026": "...", "\u2192": "->", "\u2190": "<-",
    "\u2194": "<->", "\u2264": "<=", "\u2265": ">=", "\u00d7": "x", "\u00f7": "/",
    "\u221a": "sqrt", "\u2211": "sum", "\u00b2": "^2", "\u00b3": "^3", "\u00b0": " deg",
    "\u03b1": "alpha", "\u03b2": "beta", "\u03b3": "gamma", "\u03b4": "delta",
    "\u03b5": "epsilon", "\u03b8": "theta", "\u03bb": "lambda", "\u03bc": "mu",
    "\u03c3": "sigma", "\u03c4": "tau", "\u03c6": "phi", "\u03c9": "omega",
    "\u0394": "Delta", "\u03a3": "Sum", "\u2202": "d", "\u2208": "in", "\u00b1": "+/-",
    "\u2248": "~", "\u2260": "!=", "\u2022": "-", "\u00a0": " ", "\u0088": " ",
}


def ascii_safe(text: str) -> str:
    out = []
    for ch in text:
        if ch in GLYPHS:
            out.append(GLYPHS[ch])
        elif ord(ch) < 128:
            out.append(ch)
        else:
            out.append(" ")
    cleaned = "".join(out)
    cleaned = re.sub(r"[ \t]{2,}", " ", cleaned).strip()
    return cleaned


def wrap_ascii(text: str, width: int):
    import textwrap
    return textwrap.wrap(ascii_safe(text), width=width) or [""]


def esc(text: str) -> str:
    """Escape for reportlab mini-markup, after making the text base-14 safe."""
    return ascii_safe(text).replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;")


# ---------------------------------------------------------------- parsing
TOPIC_RE = re.compile(r"^#{2,3}\s*T(\d{1,3})\s*[·:.\-]?\s*(.+?)\s*$", re.I)
SECTION_RE = re.compile(r"^#{2,3}\s*(NUMBERS TO QUOTE|TOP TRAPS)\s*$", re.I)
BULLET_RE = re.compile(r"^\s*(?:[-*\u2022]|\d+[.)])\s+(.*)$")


def parse_sheet(path: Path):
    course = path.stem.split("_", 1)[-1].replace("_", " ")
    topics, numbers, traps = [], [], []
    topic = None
    mode = "body"
    for raw in path.read_text(encoding="utf-8").splitlines():
        line = raw.rstrip()
        if not line.strip():
            continue
        m = TOPIC_RE.match(line)
        if m:
            topic = {"num": int(m.group(1)), "title": ascii_safe(m.group(2)), "core": "",
                     "bullets": [], "defs": [], "formulas": [], "questions": [],
                     "traps": []}
            topics.append(topic)
            mode = "body"
            continue
        m = SECTION_RE.match(line)
        if m:
            mode = "numbers" if m.group(1).upper() == "NUMBERS TO QUOTE" else "traps"
            topic = None
            continue
        if line.startswith("# ") and not topics and not numbers:
            course = ascii_safe(line[2:].strip()).split("\u2014")[0].strip()
            course = re.sub(r"\s*[-\u2014]\s*cheat sheet book\s*$", "", course, flags=re.I)
            continue
        if mode == "numbers":
            b = BULLET_RE.match(line)
            item = ascii_safe(b.group(1) if b else line).lstrip("- ")
            if item:
                numbers.append(item)
            continue
        if mode == "traps":
            b = BULLET_RE.match(line)
            item = ascii_safe(b.group(1) if b else line).lstrip("- ")
            if item:
                traps.append(item)
            continue
        if topic is None:
            continue
        up = line.strip()
        if up.upper().startswith("CORE:"):
            topic["core"] = ascii_safe(up[5:])
        elif up.upper().startswith("DEF:"):
            for part in ascii_safe(up[4:]).split("|"):
                if part.strip():
                    topic["defs"].append(part.strip())
        elif up.upper().startswith("FORMULA:") or up.upper().startswith("FORMULAS:"):
            val = ascii_safe(up.split(":", 1)[1]).strip()
            if val:
                topic["formulas"].append(val)
        elif up.upper().startswith("Q:"):
            val = ascii_safe(up[2:]).strip()
            if val:
                topic["questions"].append(val)
        elif up.upper().startswith("TRAP:"):
            val = ascii_safe(up[5:]).strip()
            if val:
                topic["traps"].append(val)
        else:
            b = BULLET_RE.match(line)
            if b:
                topic["bullets"].append(ascii_safe(b.group(1)))
    return course, topics, numbers, traps


# ---------------------------------------------------------------- styles
def ps(name, **kw):
    base = dict(fontName=FONT, fontSize=8.3, leading=10.4, textColor=INK)
    base.update(kw)
    return ParagraphStyle(name, **base)


S_TITLE = ps("t", fontName=FONTB, fontSize=10.2, leading=12.2, textColor=colors.white)
S_CHIP = ps("c", fontName=FONTB, fontSize=7.4, leading=9, textColor=colors.white)
S_CORE = ps("core", fontSize=9.2, leading=11.4, textColor=colors.HexColor("#5a3a00"))
S_BUL = ps("bul", fontSize=8.8, leading=11.0, leftIndent=8, bulletIndent=0)
S_LABEL = ps("lab", fontName=FONTB, fontSize=6.4, leading=8, textColor=GREY)
S_DEF = ps("def", fontSize=8.4, leading=10.4)
S_FORM = ps("form", fontName=MONO, fontSize=7.8, leading=9.8, textColor=colors.HexColor("#1f3a5f"))
S_Q = ps("q", fontName=FONTI, fontSize=8.4, leading=10.4, textColor=colors.HexColor("#2a3038"))
S_TRAP = ps("trap", fontName=FONTB, fontSize=8.3, leading=10.2, textColor=RED)
S_H1 = ps("h1", fontName=FONTB, fontSize=20, leading=23, textColor=colors.white)
S_SUB = ps("sub", fontSize=9.6, leading=13, textColor=colors.HexColor("#333a44"))
S_COVER_H = ps("ch", fontName=FONTB, fontSize=15.5, leading=19, textColor=NAVY)
S_COVER_L = ps("cl", fontSize=9.2, leading=12.6)
S_TOCCELL = ps("toc", fontSize=8.4, leading=10.6)


def _strip(label, body_flowables, bg=None, left_bar=None):
    """A labelled sub-block as its own single-cell table (deterministic width)."""
    inner = ([Paragraph(label, S_LABEL), Spacer(1, 1.3 * mm)] if label else []) + body_flowables
    style = [("BOX", (0, 0), (-1, -1), 0, colors.white),
             ("LEFTPADDING", (0, 0), (-1, -1), 5), ("RIGHTPADDING", (0, 0), (-1, -1), 5),
             ("TOPPADDING", (0, 0), (-1, -1), 4), ("BOTTOMPADDING", (0, 0), (-1, -1), 4.5)]
    if bg is not None:
        style.append(("BACKGROUND", (0, 0), (-1, -1), bg))
    if left_bar is not None:
        style.append(("LINEBEFORE", (0, 0), (0, -1), 2.2, left_bar))
    return Table([[inner]], colWidths=[CW], style=TableStyle(style))


def topic_card(topic, trim_level=0):
    bullets = list(topic["bullets"])
    defs = list(topic["defs"])
    forms = list(topic["formulas"])
    qs = list(topic["questions"])
    traps = list(topic["traps"])
    if trim_level >= 1:
        traps = []
    if trim_level >= 2:
        qs = qs[:1]
    if trim_level >= 3:
        defs = defs[:-1]
    if trim_level >= 4:
        bullets = bullets[:-1]
        forms = forms[:1]

    head = Table([[Paragraph("T%02d" % topic["num"], S_CHIP), Paragraph(topic["title"], S_TITLE)]],
                 colWidths=[14 * mm, CW - 14 * mm],
                 style=TableStyle([("BACKGROUND", (0, 0), (0, 0), colors.HexColor("#2f5c96")),
                                   ("BACKGROUND", (1, 0), (1, 0), NAVY),
                                   ("VALIGN", (0, 0), (-1, -1), "MIDDLE"),
                                   ("LEFTPADDING", (0, 0), (0, 0), 4),
                                   ("LEFTPADDING", (1, 0), (1, 0), 5),
                                   ("RIGHTPADDING", (1, 0), (1, 0), 5),
                                   ("TOPPADDING", (0, 0), (-1, -1), 4),
                                   ("BOTTOMPADDING", (0, 0), (-1, -1), 4)]))

    inner = [head]
    if topic["core"]:
        inner.append(_strip("", [Paragraph(topic["core"], S_CORE)], bg=AMBER_BG, left_bar=AMBER))
    if bullets:
        inner.append(Spacer(1, 2.2 * mm))
        inner += [Paragraph(esc(b), S_BUL, bulletText="\u2022") for b in bullets]
    if defs or forms:
        block = []
        if defs:
            block.append(Paragraph("SAY IT PRECISELY", S_LABEL))
            block.append(Spacer(1, 1.3 * mm))
            block += [Paragraph(esc(d), S_DEF, bulletText="\u00b7") for d in defs]
        if forms:
            if block:
                block.append(Spacer(1, 2.4 * mm))
            block.append(Paragraph("FORMULAS / RULES", S_LABEL))
            block.append(Spacer(1, 1.3 * mm))
            block += [Paragraph(esc(f), S_FORM) for f in forms]
        inner.append(Spacer(1, 2.4 * mm))
        inner.append(Table([[block]], colWidths=[CW],
                           style=TableStyle([("BACKGROUND", (0, 0), (-1, -1), BOX_BG),
                                             ("LEFTPADDING", (0, 0), (-1, -1), 5),
                                             ("RIGHTPADDING", (0, 0), (-1, -1), 5),
                                             ("TOPPADDING", (0, 0), (-1, -1), 4.5),
                                             ("BOTTOMPADDING", (0, 0), (-1, -1), 5)])))
    if qs or traps:
        inner.append(Spacer(1, 2.0 * mm))
        inner += [Paragraph(esc(q), S_Q, bulletText="Q") for q in qs]
        inner += [Paragraph(esc(t), S_TRAP, bulletText="!") for t in traps]
    inner.append(Spacer(1, 1.2 * mm))

    card = Table([[inner]], colWidths=[CW],
                 style=TableStyle([("BOX", (0, 0), (-1, -1), 0.7, RULE),
                                   ("LEFTPADDING", (0, 0), (-1, -1), 0),
                                   ("RIGHTPADDING", (0, 0), (-1, -1), 0),
                                   ("TOPPADDING", (0, 0), (-1, -1), 0),
                                   ("BOTTOMPADDING", (0, 0), (-1, -1), 0)]))
    card.hAlign = "LEFT"
    return card


def fit_card(topic):
    """Return (card, trim_level) where card fits SLOT_H at width CW."""
    for level in range(0, 5):
        card = topic_card(topic, trim_level=level)
        w, h = card.wrap(CW, 4000)
        if h <= SLOT_H:
            return card, level, h
    return card, 4, h


# ---------------------------------------------------------------- document
class Book(BaseDocTemplate):
    def __init__(self, path, course, topics, numbers, traps):
        super().__init__(str(path), pagesize=A4, leftMargin=M, rightMargin=M,
                         topMargin=M, bottomMargin=M,
                         title=course + " - cheat sheet book", author="StudyBot")
        self.course = course
        self.topics = topics
        self.numbers = numbers
        self.traps = traps
        frame_top = Frame(M, M + 12 * mm + SLOT_H + GAP, CW, SLOT_H, id="top",
                          leftPadding=0, rightPadding=0, topPadding=0, bottomPadding=0)
        frame_bot = Frame(M, M + 12 * mm, CW, SLOT_H, id="bot",
                          leftPadding=0, rightPadding=0, topPadding=0, bottomPadding=0)
        cover = Frame(M, M + 6 * mm, CW, PH - 80 * mm - M, id="cover",
                      leftPadding=0, rightPadding=0, topPadding=0, bottomPadding=0)
        tail = Frame(M, M + 12 * mm, CW, PH - 2 * M - 12 * mm, id="tail",
                     leftPadding=0, rightPadding=0, topPadding=0, bottomPadding=0)
        self.addPageTemplates([
            PageTemplate(id="cover", frames=[cover], onPage=self._cover_bg),
            PageTemplate(id="two", frames=[frame_top, frame_bot], onPage=self._running_head),
            PageTemplate(id="tail", frames=[tail], onPage=self._running_head),
        ])

    def _cover_bg(self, canv, doc):
        canv.saveState()
        canv.setFillColor(NAVY)
        canv.rect(0, PH - 66 * mm, PW, 66 * mm, stroke=0, fill=1)
        canv.setFillColor(AMBER)
        canv.rect(0, PH - 70 * mm, PW, 4 * mm, stroke=0, fill=1)
        canv.setFillColor(colors.HexColor("#ffd79a"))
        canv.setFont(FONTB, 8.6)
        canv.drawString(M, PH - 26 * mm, "CHEAT SHEET BOOK")
        lines = wrap_ascii(self.course, 26)[:2]
        canv.setFillColor(colors.white)
        canv.setFont(FONTB, 21)
        y = PH - 37 * mm
        for line in lines:
            canv.drawString(M, y, line)
            y -= 9 * mm
        canv.setFillColor(colors.HexColor("#c9d6e8"))
        canv.setFont(FONT, 8.6)
        canv.drawString(M, y + 2.4 * mm,
                        "%d topic cards - two per page - definitions, formulas, the question it is asked as"
                        % len(self.topics))
        canv.setFillColor(GREY)
        canv.setFont(FONT, 7.4)
        canv.drawString(M, 10 * mm, ascii_safe("StudyBot - UHasselt MSc Transportation Sciences, distance learning - revision cards"))
        canv.drawRightString(PW - M, 10 * mm, "rev. 1")
        canv.restoreState()

    def _running_head(self, canv, doc):
        canv.saveState()
        canv.setFont(FONTB, 7.4)
        canv.setFillColor(GREY)
        canv.drawString(M, PH - M + 2 * mm, ascii_safe(self.course).upper())
        canv.drawRightString(PW - M, PH - M + 2 * mm, "cheat sheet book")
        canv.setStrokeColor(RULE)
        canv.setLineWidth(0.6)
        canv.line(M, PH - M, PW - M, PH - M)
        canv.setFont(FONT, 7.4)
        canv.drawCentredString(PW / 2.0, 8 * mm, "%d" % doc.page)
        canv.restoreState()


def cover_story(course, topics):
    story = [Paragraph("How to use these cards", S_COVER_H), Spacer(1, 3 * mm)]
    how = [
        "Read the amber line first. If you can say it in your own words, the topic is half learned.",
        "The bullets are the facts an examiner can mark; the numbers in them are the ones to reproduce exactly.",
        "Cover the grey box and recite the definitions and formulas, then check yourself.",
        "Every card ends with the question that topic is usually asked as. Answer it out loud before moving on.",
        "The last pages collect every number quoted across the course, then the traps that lose marks.",
    ]
    story += [Paragraph(esc(h), S_COVER_L, bulletText="\u2022") for h in how]
    story += [Spacer(1, 10 * mm), Paragraph("Contents", S_COVER_H), Spacer(1, 3 * mm)]
    half = (len(topics) + 1) // 2
    left, right = topics[:half], topics[half:]
    rows = []
    for i in range(half):
        l = "T%02d &nbsp;&nbsp;%s" % (left[i]["num"], esc(left[i]["title"]))
        r = ("T%02d &nbsp;&nbsp;%s" % (right[i]["num"], esc(right[i]["title"]))) if i < len(right) else ""
        rows.append([Paragraph(l, S_TOCCELL), Paragraph(r, S_TOCCELL)])
    story.append(Table(rows, colWidths=[CW / 2.0, CW / 2.0],
                       style=TableStyle([("VALIGN", (0, 0), (-1, -1), "TOP"),
                                         ("TOPPADDING", (0, 0), (-1, -1), 1.4),
                                         ("BOTTOMPADDING", (0, 0), (-1, -1), 1.4),
                                         ("LEFTPADDING", (0, 0), (-1, -1), 0)])))
    return story


def tail_story(numbers, traps):
    story = [NextPageTemplate("tail"), PageBreak(), Spacer(1, 5 * mm)]
    if numbers:
        story += [Paragraph("Numbers to quote", S_COVER_H), Spacer(1, 2 * mm),
                  Paragraph("If a question asks for a figure, it is one of these. Reproduce the unit too.",
                            ps("n", fontSize=8.4, leading=11, textColor=GREY)), Spacer(1, 4 * mm)]
        rows = [[Paragraph(esc(n), ps("nn", fontSize=8.2, leading=10.4))] for n in numbers]
        story.append(Table(rows, colWidths=[CW],
                           style=TableStyle([("LEFTPADDING", (0, 0), (-1, -1), 4),
                                             ("TOPPADDING", (0, 0), (-1, -1), 2.2),
                                             ("BOTTOMPADDING", (0, 0), (-1, -1), 2.2),
                                             ("LINEBELOW", (0, 0), (-1, -2), 0.3, RULE)])))
    if traps:
        story += [Spacer(1, 8 * mm), Paragraph("Top traps", S_COVER_H), Spacer(1, 3 * mm)]
        story += [Paragraph(esc(t), ps("tp", fontSize=8.4, leading=11), bulletText="!") for t in traps]
    return story


def build(src: Path, outdir: Path, outname: str):
    course, topics, numbers, traps = parse_sheet(src)
    if not topics:
        raise SystemExit("no topics parsed from %s" % src)
    out = outdir / outname
    doc = Book(out, course, topics, numbers, traps)
    story = cover_story(course, topics)
    story.append(NextPageTemplate("two"))
    story.append(PageBreak())
    trimmed = []
    for i, t in enumerate(topics):
        card, level, h = fit_card(t)
        if level:
            trimmed.append((t["num"], level, round(h / mm, 1)))
        pad = max(0.0, (SLOT_H - h) / 2.0 - 1.5 * mm)
        story.append(KeepTogether([Spacer(1, pad), card]))
        if i < len(topics) - 1:
            story.append(Spacer(1, GAP))
    story += tail_story(numbers, traps)
    doc.build(story)
    pages = int(subprocess.run(["pdfinfo", str(out)], capture_output=True, text=True)
                .stdout.split("Pages:")[1].split()[0])
    return {"course": course, "out": out, "topics": len(topics), "pages": pages,
            "trimmed": trimmed, "numbers": len(numbers), "traps": len(traps)}


def build_master_cover(path: Path, results):
    """One-page cover for the combined book, with per-course page ranges."""
    c = pdfcanvas.Canvas(str(path), pagesize=A4)
    c.setTitle("All courses - cheat sheet book")
    c.setFillColor(NAVY)
    c.rect(0, PH - 74 * mm, PW, 74 * mm, stroke=0, fill=1)
    c.setFillColor(AMBER)
    c.rect(0, PH - 78 * mm, PW, 4 * mm, stroke=0, fill=1)
    c.setFillColor(colors.HexColor("#ffd79a"))
    c.setFont(FONTB, 9)
    c.drawString(M, PH - 28 * mm, "ALL COURSES")
    c.setFillColor(colors.white)
    c.setFont(FONTB, 24)
    c.drawString(M, PH - 42 * mm, "Transportation Sciences")
    c.drawString(M, PH - 53 * mm, "Cheat Sheet Book")
    total = sum(r["topics"] for r in results)
    c.setFillColor(colors.HexColor("#c9d6e8"))
    c.setFont(FONT, 9.4)
    c.drawString(M, PH - 63 * mm, "%d courses - %d topic cards - two cards per A4 page" % (len(results), total))
    c.setFillColor(NAVY)
    c.setFont(FONTB, 12)
    y = PH - 95 * mm
    c.drawString(M, y, "What is in this book")
    y -= 7 * mm
    c.setFont(FONT, 9)
    c.setFillColor(colors.HexColor("#333a44"))
    for line in [
        "One card per topic, for every topic in every course: the amber line is the takeaway, the bullets are",
        "the markable facts, the grey box holds the definitions and formulas, and each card ends with the",
        "question that topic is usually asked as. Each course ends with its numbers-to-quote and top-traps pages.",
    ]:
        c.drawString(M, y, ascii_safe(line))
        y -= 5 * mm
    y -= 4 * mm
    c.setFillColor(NAVY)
    c.setFont(FONTB, 12)
    c.drawString(M, y, "Contents")
    y -= 5 * mm
    rows = [["", "course", "cards", "pages"]]
    first = 2  # this cover is page 1
    for i, r in enumerate(results, start=1):
        rows.append(["%02d" % i, r["course"], str(r["topics"]), "%d-%d" % (first, first + r["pages"] - 1)])
        first += r["pages"]
    widths = [12 * mm, 95 * mm, 18 * mm, 30 * mm]
    x0 = M
    for row in rows:
        if row is rows[0]:
            c.setFont(FONTB, 8)
            c.setFillColor(GREY)
        else:
            c.setFont(FONT, 9.4)
            c.setFillColor(INK)
        x = x0
        for cell, w in zip(row, widths):
            c.drawString(x, y, ascii_safe(cell))
            x += w
        if row is not rows[0]:
            y -= 6.2 * mm
        else:
            y -= 5.4 * mm
    c.setStrokeColor(RULE)
    c.setLineWidth(0.6)
    c.line(M, M + 14 * mm, PW - M, M + 14 * mm)
    c.setFillColor(GREY)
    c.setFont(FONT, 7.4)
    c.drawString(M, M + 8 * mm, ascii_safe("StudyBot - UHasselt MSc Transportation Sciences, distance learning - built from the course notes, not from summaries"))
    c.showPage()
    c.save()


def main():
    sheets = sorted(SRC.glob("*.md"))
    if not sheets:
        raise SystemExit("no cheat sheets in %s" % SRC)
    results = []
    for src in sheets:
        nn = src.stem.split("_", 1)[0]
        course_dir = next((p for p in ROOT.iterdir() if p.is_dir() and p.name.startswith(nn + "_")), None)
        if course_dir is None:
            raise SystemExit("no course dir for %s" % src.name)
        r = build(src, course_dir, "%s - cheat sheet book.pdf" % nn)
        results.append(r)
        print("%-52s topics=%-3d pages=%-3d numbers=%-3d traps=%-2d trimmed=%s"
              % (r["course"][:52], r["topics"], r["pages"], r["numbers"], r["traps"],
                 r["trimmed"] or "none"))
    master = ROOT / "00 - ALL COURSES cheat sheet book.pdf"
    cover = Path("/home/xer0bit/.hermes/cache/scratch/master_cover.pdf")
    build_master_cover(cover, results)
    from pypdf import PdfWriter
    w = PdfWriter()
    w.append(str(cover))
    for r in results:
        w.append(str(r["out"]))
    with open(master, "wb") as fh:
        w.write(fh)
    pages = subprocess.run(["pdfinfo", str(master)], capture_output=True, text=True).stdout
    print("master ->", master, pages.split("Pages:")[1].split()[0], "pages")


if __name__ == "__main__":
    main()
