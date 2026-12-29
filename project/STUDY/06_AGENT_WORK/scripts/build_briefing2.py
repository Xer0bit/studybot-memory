#!/usr/bin/env python3
"""Build the StudyBot assignment + study-priority briefing PDF (reportlab, explicit layout)."""
import os
from reportlab.lib import colors
from reportlab.lib.enums import TA_LEFT
from reportlab.lib.pagesizes import A4
from reportlab.lib.styles import ParagraphStyle, getSampleStyleSheet
from reportlab.lib.units import mm
from reportlab.platypus import (BaseDocTemplate, Frame, PageTemplate, Paragraph, Spacer,
                                Table, TableStyle, PageBreak, KeepTogether)

OUT = "/home/xer0bit/Desktop/StudyBot/study/StudyBot_Assignment_Briefing.pdf"
PAGE_W, PAGE_H = A4
M = 18 * mm
CONTENT_W = PAGE_W - 2 * M

ss = getSampleStyleSheet()
H1 = ParagraphStyle("H1", parent=ss["Heading1"], fontSize=17, leading=21, spaceAfter=6, textColor=colors.HexColor("#111111"))
H2 = ParagraphStyle("H2", parent=ss["Heading2"], fontSize=13, leading=16, spaceBefore=10, spaceAfter=4, textColor=colors.HexColor("#1a3d6d"))
H3 = ParagraphStyle("H3", parent=ss["Heading3"], fontSize=10.5, leading=13, spaceBefore=6, spaceAfter=3, textColor=colors.HexColor("#444444"))
BODY = ParagraphStyle("BODY", parent=ss["BodyText"], fontSize=9.2, leading=12.4, spaceAfter=4, alignment=TA_LEFT)
SMALL = ParagraphStyle("SMALL", parent=BODY, fontSize=8.2, leading=10.6)
CELL = ParagraphStyle("CELL", parent=BODY, fontSize=8.4, leading=10.8, spaceAfter=0)
CELLB = ParagraphStyle("CELLB", parent=CELL, fontName="Helvetica-Bold")


def P(text, style=BODY):
    return Paragraph(text, style)


def table(rows, widths, header=True, zebra=True):
    data = []
    for r_i, row in enumerate(rows):
        data.append([P(str(c), CELLB if (header and r_i == 0) else CELL) for c in row])
    t = Table(data, colWidths=widths, repeatRows=1 if header else 0)
    style = [("GRID", (0, 0), (-1, -1), 0.4, colors.HexColor("#bbbbbb")),
             ("VALIGN", (0, 0), (-1, -1), "TOP"),
             ("LEFTPADDING", (0, 0), (-1, -1), 4),
             ("RIGHTPADDING", (0, 0), (-1, -1), 4),
             ("TOPPADDING", (0, 0), (-1, -1), 3),
             ("BOTTOMPADDING", (0, 0), (-1, -1), 3)]
    if header:
        style.append(("BACKGROUND", (0, 0), (-1, 0), colors.HexColor("#e8edf4")))
    if zebra:
        for i in range(1, len(data)):
            if i % 2 == 0:
                style.append(("BACKGROUND", (0, i), (-1, i), colors.HexColor("#f7f8fa")))
    t.setStyle(TableStyle(style))
    return t


def footer(canvas, doc):
    canvas.saveState()
    canvas.setFont("Helvetica", 7.5)
    canvas.setFillColor(colors.HexColor("#777777"))
    canvas.drawString(M, 12 * mm, "StudyBot - assignments and study priorities - 28 October 2026")
    canvas.drawRightString(PAGE_W - M, 12 * mm, f"page {doc.page}")
    canvas.restoreState()


story = []
A = story.append

A(P("StudyBot: what is graded, what to study first", H1))
A(P("Master of Transportation Sciences by Distance Learning, semester 1, 2026-2027. Every figure below comes from the "
    "official study manual or the assignment brief of that course. Nothing here is from memory. Prepared 28 October 2026."))

A(P("1. The five courses at a glance", H2))
A(table([
    ["Course", "Assessment, first chance", "Deadline"],
    ["Behavioural Interventions_DL (4324-2627)",
     "Portfolio 10% + video presentation 55% + online short learning programme 5% + written exam 30%",
     "15 Jan 2027, 17:00 and 22:00"],
    ["Sustainable Transportation Policy_DL (4328-2627)",
     "Case study paper 50% + critical reflection on AI 10% + written exam 40%",
     "20 Jan 2027, 17:00"],
    ["Transport Modelling_DL (4327-2627)",
     "Online closed-book exam, 100% of the marks, pass at 10/20. No assignment.",
     "January exam period"],
    ["Transport Infrastructure_DL (4326-2627)",
     "Written closed-book exam, 100%: multiple choice with higher cut-off plus open questions. No assignment.",
     "January exam period"],
    ["Intelligent Solutions_DL (4329-2627)",
     "Distance learning: written evaluation during the teaching period 50% + written exam 50%, both closed book.",
     "Teaching period and exam period"],
], widths=[CONTENT_W * 0.27, CONTENT_W * 0.50, CONTENT_W * 0.23]))
A(P("Exam slots are set centrally by the faculty and are not written in the course manuals. They still have to be "
    "confirmed against the official exam schedule.", SMALL))

A(PageBreak())

A(P("2. Behavioural Interventions_DL", H2))
A(P("What is graded", H3))
A(table([
    ["Component", "Weight", "Date"],
    ["Portfolio - written evaluation during the teaching period", "10%", "15 Jan 2027, 17:00"],
    ["Presentation - video of steps 1-3, oral evaluation", "55%", "15 Jan 2027, 17:00"],
    ["Online short learning programme, pass/fail", "5%", "15 Jan 2027, 22:00"],
    ["Written exam, online, closed book, multiple choice with cut-off", "30%", "exam period"],
], widths=[CONTENT_W * 0.60, CONTENT_W * 0.14, CONTENT_W * 0.26]))
A(P("Condition in the manual: only students who completed every compulsory component receive a final mark. Missing a "
    "compulsory assignment on time fails the entire course."))

A(P("The assignment", H3))
A(P("Apply Intervention Mapping steps 1, 2 and 3 to a transportation problem of your own choice. No intermediate output "
    "is submitted; only the final result goes to Blackboard."))
A(P("<b>Step 1</b> - problem statement; planning group; PRECEDE-PROCEED process model containing the sub-behaviours of the "
    "at-risk population, the environmental agents with their own behaviour and sub-behaviours, and predisposing, "
    "reinforcing and enabling factors linked to those sub-behaviours for both populations, visualised. Then choose two "
    "behaviours of the at-risk population, stated negatively, and two environmental agents with one sub-behaviour each."))
A(P("<b>Step 2</b> - four positively formulated outcomes (two behavioural for the at-risk population, two environmental "
    "conditions) written as performance objectives; determinants turned into change objectives in the matrix form; then "
    "select change objectives on relevance and changeability, exactly one change objective per performance objective."))
A(P("<b>Step 3</b> - one method and one strategy per change objective, justified against the critical parameters of use in "
    "the handbook tables."))
A(P("Three deliverables: a video presentation of steps 1-3 of 15 minutes maximum with slides; a portfolio of 2-4 pages "
    "reflecting on the work, including a critical reflection on the process, APA references; an accompanying note that "
    "clarifies the slides and carries what did not fit. First and last name in the title of every file."))
A(P("The brief warns explicitly that the lecturer's recordings refer to last year's on-campus assignment, and that those "
    "practicalities must be ignored. The written instructions are authoritative."))

A(P("Study this first", H3))
A(P("The step videos before the slides: they walk through the matrices and the exact wording of behaviours, determinants "
    "and change objectives, which is what gets graded. Then handbook chapters 1, 4, 5 and 6 (Eldredge et al., 2016), "
    "named compulsory in the manual. Step 3 is the step to finish - the method tables are where marks are usually lost."))
A(P("AI rules: brainstorming, feedback, spelling, search, summarising and structuring are allowed. Generating the content "
    "of the assignment is not.", SMALL))

A(PageBreak())

A(P("3. Sustainable Transportation Policy_DL", H2))
A(table([
    ["Component", "Weight", "Date"],
    ["Case study paper", "50%", "20 Jan 2027, 17:00"],
    ["Critical reflection on the use of AI", "10%", "20 Jan 2027, 17:00"],
    ["Written exam: 20 questions, closed book, multiple choice with higher cut-off", "40%", "exam period"],
], widths=[CONTENT_W * 0.60, CONTENT_W * 0.14, CONTENT_W * 0.26]))
A(P("<b>The paper</b> - pick a real city or region and a transport sustainability issue, then design a sustainable solution "
    "and analyse it. The structure is fixed by the guidelines: introduction (problems, background, who is involved); "
    "background (objective and indicators of success, the concrete solution, CATWOE applied to the case); proposed "
    "strategy (why it is feasible and desirable, who gains and who resists and why, cost feasibility with expected costs "
    "and revenues, a CANVAS business model for economic viability, STEEP risks); recommendations (time and cost overruns, "
    "who monitors, communicates and enforces the indicators, replicability as best practice elsewhere)."))
A(P("Maximum 10 pages of text, title page, contents and references excluded. APA. PDF only. Filename "
    "Name_STP-DL_2026-2027."))
A(P("<b>The reflection</b> - maximum 3 pages in four parts: how AI was used, benefits and drawbacks, what was learned, and "
    "how the use maps onto the European Commission 2024 principles of reliability, honesty, respect and accountability. "
    "Filename Name_Reflection_AI_STP-DL_2026-2027."))
A(P("Study this first", H3))
A(P("The four framework lectures carry the paper: CATWOE, STEEP analysis, scenario planning and the business model canvas, "
    "together with the three Prof. Wets lectures and the induced-demand lecture for the argument. The five literature PDFs "
    "are evidence to cite, not exam content. AI use is explicitly encouraged in this course, but must be disclosed and "
    "cited in APA."))

A(PageBreak())

A(P("4. Transport Modelling_DL", H2))
A(P("No assignment. One online closed-book exam worth 100% of the marks, marked out of 20 with a pass at 10/20; the second "
    "chance repeats the same exam. A non-programmable scientific calculator (Texas Instruments or Casio) is required. "
    "Work-session participation carries no marks."))
A(P("Study this first", H3))
A(P("The exercises, not the reading. The exam is quantitative and follows the four-step model: trip generation, trip "
    "distribution with growth factors and gravity models, modal split, traffic assignment. Work the work-session exercises "
    "first (solutions are published), then chapters 4, 5, 6 and 10 for the equations and their assumptions. Lecture slides "
    "alone will not answer numerical questions."))

A(P("5. Transport Infrastructure_DL", H2))
A(P("No assignment. A written closed-book exam worth 100%, mixing multiple choice with a higher cut-off and open "
    "questions, proctored online. Only the simple integrated calculator is allowed, and the manual states that AI use "
    "during the exam is strictly prohibited. The second chance is a full retake."))
A(P("Study this first", H3))
A(P("The lecture slides, because the exam is built from them: road classification, alignment and design speed, "
    "cross-section, intersection design, safe infrastructure, road safety analysis, speed management. Where a formula or a "
    "sight-distance table appears, learn the numbers - the open questions ask for them. Seven lectures exist; lectures 6 "
    "(road safety analysis) and 7 (speed management) are still unstudied."))

A(P("6. Intelligent Solutions in Transportation_DL", H2))
A(P("Distance learning is assessed by two closed-book written exams of 50% each: one during the teaching period, one in the "
    "exam period. The second chance repeats only the written exam. AI use is allowed in a limited form - grammar and "
    "spelling, idea generation, code debugging - but content generation is not; every use must be disclosed in a note, and "
    "AI is prohibited in exams."))
A(P("Study this first", H3))
A(P("Lectures and the four work sessions first, because the work sessions carry the practical evaluation and the exam "
    "questions come from the same material: APTS, traffic detectors, video analytics, ATIS, and the ITS deployment "
    "readings. The readings are long - read them for the cases and the numbers, not line by line."))

A(PageBreak())

A(P("7. Where the work already stands", H2))
A(table([
    ["Course", "Notes written", "Words", "Still open"],
    ["Behavioural Interventions_DL", "47", "18,782", "Step 3 covered in notes; the assignment itself not started"],
    ["Transport Modelling_DL", "13", "12,166", "Work-session practice; no assignment exists"],
    ["Sustainable Transportation Policy_DL", "35", "10,233", "Paper topic not yet chosen"],
    ["Intelligent Solutions_DL", "19", "13,420", "Work session 4; readings partly covered"],
    ["Transport Infrastructure_DL", "9", "5,311", "Lectures 6 and 7 not yet studied"],
], widths=[CONTENT_W * 0.28, CONTENT_W * 0.13, CONTENT_W * 0.11, CONTENT_W * 0.48]))
A(P("123 notes, about 60,000 words, all written from the official material: 81 files and 344 MB of slides, handbooks, "
    "readers and papers downloaded from Blackboard. Lecture audio is transcribed locally at roughly eight times real "
    "time, so a 45-minute lecture becomes a readable transcript in about six minutes."))

A(P("8. What has to be done, in order", H2))
A(P("<b>1. Behavioural Interventions</b> - choose the transport problem first, because every later step depends on it. Then "
    "build Steps 1, 2 and 3 and record the 15-minute presentation, the portfolio and the accompanying note. Deadline "
    "15 January 2027."))
A(P("<b>2. Sustainable Transportation Policy</b> - choose the city and the issue, then write the case study against the four "
    "fixed sections, plus the AI reflection. Deadline 20 January 2027."))
A(P("<b>3. Transport Modelling and Transport Infrastructure</b> - no writing, only exam preparation: exercises for modelling, "
    "slides and design tables for infrastructure."))
A(P("<b>4. Intelligent Solutions</b> - finish work session 4 and the remaining lecture material before the in-term written "
    "evaluation."))
A(P("Nothing has been submitted, and nothing will be submitted without an explicit instruction.", SMALL))

doc = BaseDocTemplate(OUT, pagesize=A4, leftMargin=M, rightMargin=M, topMargin=M, bottomMargin=18 * mm,
                      title="StudyBot - Assignments and Study Priorities",
                      author="Hermes Agent for Muhammad / Ahmad Kaleem",
                      subject="Per-course assessment, deadlines and study priorities, 2026-2027")
frame = Frame(M, 18 * mm, CONTENT_W, PAGE_H - M - 18 * mm, id="f")
doc.addPageTemplates([PageTemplate(id="main", frames=[frame], onPage=footer)])
doc.build(story)
print("PDF written:", OUT, os.path.getsize(OUT), "bytes")
