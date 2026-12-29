#!/usr/bin/env python3
"""Per-assignment work plan + references, one section per course — for Ahmad."""
import os
from reportlab.lib import colors
from reportlab.lib.pagesizes import A4
from reportlab.lib.styles import ParagraphStyle, getSampleStyleSheet
from reportlab.lib.units import mm
from reportlab.platypus import (BaseDocTemplate, Frame, PageTemplate, Paragraph, Spacer,
                                Table, TableStyle, PageBreak)

OUT = "/home/xer0bit/Desktop/StudyBot/study/StudyBot_Assignments_Workplan.pdf"
PAGE_W, PAGE_H = A4
M = 18 * mm
CW = PAGE_W - 2 * M

ss = getSampleStyleSheet()
H1 = ParagraphStyle("H1", parent=ss["Heading1"], fontSize=17, leading=21, spaceAfter=6)
H2 = ParagraphStyle("H2", parent=ss["Heading2"], fontSize=13, leading=16, spaceBefore=8, spaceAfter=4,
                    textColor=colors.HexColor("#1a3d6d"))
H3 = ParagraphStyle("H3", parent=ss["Heading3"], fontSize=10, leading=13, spaceBefore=6, spaceAfter=3,
                    textColor=colors.HexColor("#444444"))
BODY = ParagraphStyle("BODY", parent=ss["BodyText"], fontSize=9.2, leading=12.6, spaceAfter=4)
STEP = ParagraphStyle("STEP", parent=BODY, leftIndent=10, bulletIndent=0)
SMALL = ParagraphStyle("SMALL", parent=BODY, fontSize=8.2, leading=10.6, textColor=colors.HexColor("#555555"))
CELL = ParagraphStyle("CELL", parent=BODY, fontSize=8.3, leading=10.7, spaceAfter=0)
CELLB = ParagraphStyle("CELLB", parent=CELL, fontName="Helvetica-Bold")


def P(t, s=BODY):
    return Paragraph(t, s)


def steps(items):
    return [Paragraph(t, STEP, bulletText="•") for t in items]


def table(rows, widths):
    data = [[P(str(c), CELLB if i == 0 else CELL) for c in row] for i, row in enumerate(rows)]
    t = Table(data, colWidths=widths, repeatRows=1)
    st = [("GRID", (0, 0), (-1, -1), 0.4, colors.HexColor("#bbbbbb")),
          ("VALIGN", (0, 0), (-1, -1), "TOP"),
          ("BACKGROUND", (0, 0), (-1, 0), colors.HexColor("#e8edf4")),
          ("LEFTPADDING", (0, 0), (-1, -1), 4), ("RIGHTPADDING", (0, 0), (-1, -1), 4),
          ("TOPPADDING", (0, 0), (-1, -1), 3), ("BOTTOMPADDING", (0, 0), (-1, -1), 3)]
    t.setStyle(TableStyle(st))
    return t


def footer(canvas, doc):
    canvas.saveState()
    canvas.setFont("Helvetica", 7.5)
    canvas.setFillColor(colors.HexColor("#777777"))
    canvas.drawString(M, 12 * mm, "StudyBot - assignment work plan - 28 October 2026")
    canvas.drawRightString(PAGE_W - M, 12 * mm, f"page {doc.page}")
    canvas.restoreState()


s = []
A = s.append

A(P("Assignments: what has to be done, one by one", H1))
A(P("Five courses, first chance, 2026-2027. Every weight, deadline and requirement below is copied "
    "from that course's own study manual or assignment brief; the references are the actual items in "
    "the course material on Blackboard, with the citation details taken from the documents themselves."))

A(P("The five at a glance", H2))
A(table([
    ["Course", "What counts", "Deadline"],
    ["Behavioural Interventions_DL", "Portfolio 10% · presentation 55% · online module 5% · exam 30%", "15 Jan 2027, 17:00"],
    ["Sustainable Transportation Policy_DL", "Paper 50% · AI reflection 10% · exam 40%", "20 Jan 2027, 17:00"],
    ["Transport Modelling_DL", "Exam 100% (online, closed book)", "exam period"],
    ["Transport Infrastructure_DL", "Exam 100% (written, closed book)", "exam period"],
    ["Intelligent Solutions_DL", "Written evaluation 50% + written exam 50%", "teaching + exam period"],
], [CW * 0.30, CW * 0.47, CW * 0.23]))
A(P("Two courses have no assignment at all: Transport Modelling and Transport Infrastructure are "
    "exam-only. They are still listed below, with what to do to pass them.", SMALL))

A(PageBreak())

# ---------------- 1. BI ----------------
A(P("1. Behavioural Interventions_DL — the Intervention Mapping assignment", H2))
A(P("Weight: presentation 55% + portfolio 10% + online short learning programme 5% (exam is the other 30%). "
    "Deadline: 15 January 2027, 17:00 Belgian time; the online module closes at 22:00 the same day. "
    "Missing a compulsory part fails the whole course."))
A(P("Work to do", H3))
for t in steps([
    "<b>Choose the transport problem now.</b> One concrete traffic or mobility problem, one at-risk "
    "population, one setting. Everything downstream depends on this choice.",
    "<b>Step 1 — problem statement and planning group.</b> Write the problem statement, then define who "
    "sits in the planning group and why.",
    "<b>Step 1 — PRECEDE-PROCEED model.</b> Sub-behaviours of the at-risk population; for each "
    "environmental agent its behaviour and sub-behaviours; predisposing, reinforcing and enabling "
    "factors attached to the sub-behaviours of both populations; draw it.",
    "<b>Step 1 — selection.</b> Two behaviours of the at-risk population and two environmental agents "
    "(one sub-behaviour each), all stated negatively.",
    "<b>Step 2 — performance objectives.</b> Four outcomes worded positively: two behavioural for the "
    "at-risk population, two environmental conditions.",
    "<b>Step 2 — change objectives.</b> Turn determinants into change objectives in the matrix form, "
    "then keep one per performance objective, chosen on relevance and changeability.",
    "<b>Step 3 — methods and strategies.</b> One method plus one strategy for each change objective, "
    "each justified against the critical parameters of use in the handbook tables.",
    "<b>Record the presentation.</b> 15 minutes maximum, slides plus audio, covering steps 1-3 in order "
    "and clearly signposting where each step begins and ends.",
    "<b>Write the portfolio.</b> 2-4 pages: what was done and a critical reflection on the process, APA "
    "references.",
    "<b>Write the accompanying note.</b> Clarifies the slides and carries the detail that did not fit.",
    "<b>Name every file with first and last name</b>, and submit all three parts on Blackboard.",
]):
    A(t)
A(P("References", H3))
A(P("Eldredge, L. K. B., Markham, C. M., Ruiter, R. A., Fernández, M. E., Kok, G., & Parcel, G. S. (2016). "
    "<i>Planning health promotion programs: an intervention mapping approach</i>. John Wiley & Sons. — "
    "chapters 1, 4, 5 and 6, named compulsory in the study manual; the method tables for Step 3 are in "
    "chapter 6."))
A(P("Course recordings: Intervention Mapping steps 1, 2 and 3 (slide decks plus audio), PRECEDE-PROCEED "
    "model, and the reader for the online module on road-user behaviour. Example assignment on "
    "Blackboard: portfolio, accompanying note and a worked PPT with recording."))
A(P("Note in the brief itself: the lecturer's recordings refer to last year's on-campus assignment; the "
    "written instructions override those practicalities.", SMALL))

A(PageBreak())

# ---------------- 2. STP ----------------
A(P("2. Sustainable Transportation Policy_DL — the case study and the AI reflection", H2))
A(P("Weight: paper 50% + critical reflection on AI 10% (exam is the other 40%). Deadline: 20 January 2027, "
    "17:00, both documents, PDF, via Blackboard."))
A(P("Work to do — the paper (max 10 pages of text, APA)", H3))
for t in steps([
    "<b>Pick the place and the issue.</b> A real city or region and one specific transport "
    "sustainability problem.",
    "<b>Introduction.</b> The key problems and issues, background facts, who is involved.",
    "<b>Background.</b> State the objective and the indicators of success; give the specific, realistic "
    "solution; apply CATWOE and discuss every element for this case.",
    "<b>Proposed strategy.</b> Why it is feasible and desirable; which stakeholders gain and which "
    "resist, and why; cost feasibility with expected costs and revenues; a CANVAS business model for "
    "economic viability; STEEP risks and uncertainties.",
    "<b>Recommendations.</b> Handling time and cost overruns; who monitors, communicates and enforces "
    "the indicators; whether the case works as best practice elsewhere.",
    "<b>Format check.</b> Maximum 10 pages excluding title page, contents and references; APA; PDF; "
    "filename <i>Name_STP-DL_2026-2027</i>.",
]):
    A(t)
A(P("Work to do — the AI reflection (max 3 pages)", H3))
for t in steps([
    "How AI was used: which tasks, which tools, what it contributed.",
    "Benefits and drawbacks encountered, including efficiency, quality and any technical or ethical issue.",
    "What was learned and how it carries into future academic or professional work.",
    "Link to the European Commission (2024) principles: reliability, honesty, respect, accountability — "
    "and how they guided the use.",
    "Filename <i>Name_Reflection_AI_STP-DL_2026-2027</i>, APA, PDF.",
]):
    A(t)
A(P("References", H3))
A(P("<b>Frameworks to apply (course lectures):</b> CATWOE; STEEP analysis; scenario planning; the business "
    "model canvas; induced demand — all five have dedicated lecture recordings and slide decks."))
A(P("<b>Literature provided in the course:</b>"))
for t in steps([
    "<i>Transforming Urban Transport: Political Strategies and Tactics</i>. TUT-POL project report, June 2018.",
    "<i>Future Demand: Insights into the scenario planning methodology</i>. New Zealand, November 2014.",
    "<i>Supporting Performance-Based Planning and Programming through Scenario Planning</i>. June 2016.",
    "<i>Urban Transport Policies in Latin America and the Caribbean: Where We Are, How We Got Here, and "
    "What Lies Ahead</i> — course reader.",
    "Osterwalder, A., &amp; Pigneur, Y. <i>Business Model Generation</i> — canvas reference and the CANVAS "
    "handbook chapter provided with the course.",
]):
    A(t)
A(P("AI use is explicitly encouraged in this course, but must be disclosed and cited in APA; the "
    "reflection is graded separately for a reason.", SMALL))

A(PageBreak())

# ---------------- 3. TM ----------------
A(P("3. Transport Modelling_DL — exam only, no assignment", H2))
A(P("Weight: one online closed-book exam, 100% of the marks, out of 20, pass at 10/20; the second chance "
    "repeats the same exam. A non-programmable scientific calculator (Texas Instruments or Casio) is "
    "required. Work-session participation carries no marks."))
A(P("Work to do", H3))
for t in steps([
    "<b>Four-step model, end to end.</b> Trip generation, trip distribution, modal split, assignment — be "
    "able to place any question in the right step.",
    "<b>Work the exercises first.</b> The work sessions cover growth-factor and gravity distribution with "
    "published solutions; doing them is the fastest route to marks.",
    "<b>Learn the equations and their assumptions:</b> regression trip generation with t- and F-tests, "
    "category analysis, growth factors (uniform and Furness), gravity models with balancing factors and "
    "deterrence functions, logit modal split, BPR and Akçelik assignment, Wardrop equilibrium, MSA.",
    "<b>Know the data side:</b> traffic zones, zoning guidance, intrazonal trips, screen lines, sample "
    "sizes.",
    "<b>Practise under exam conditions</b> with the calculator you will actually bring.",
]):
    A(t)
A(P("References", H3))
A(P("Ortúzar, J. de D., &amp; Willumsen, L. G. (2011). <i>Modelling Transport</i> (4th ed.). John Wiley &amp; "
    "Sons. — the course uses chapters 1 (introduction), 2 (mathematical prerequisites), 4 (trip "
    "generation), 5 (trip distribution), 6 (modal split) and 10 (traffic assignment)."))
A(P("Traffic Analysis Zones: Guidelines (March 2021) — the zoning guidance document on Blackboard. "
    "Course study manual for the exam conditions. Lecture decks 1-4 and the three work-session sets."))

A(PageBreak())

# ---------------- 4. TI ----------------
A(P("4. Transport Infrastructure_DL — exam only, no assignment", H2))
A(P("Weight: written closed-book exam, 100%, mixing multiple choice (higher cut-off applied) and open "
    "questions; proctored online. Only the simple integrated calculator is allowed, and the study manual "
    "states that AI use during the exam is strictly prohibited. Second chance is a full retake."))
A(P("Work to do", H3))
for t in steps([
    "<b>Road classification and network design:</b> functional classification, access versus network "
    "density, open and closed networks, capacity thresholds.",
    "<b>Alignment and design speed:</b> the 85th percentile, stopping and passing sight distance, minimum "
    "radii, clothoid criteria, gradient limits — learn the actual numbers.",
    "<b>Cross-section design:</b> design vehicle, lane and shoulder widths, medians, curve widening, "
    "superelevation, drainage and embankment rules.",
    "<b>Intersection design:</b> sight triangles, conflict types, capacity and delay criteria, roundabout "
    "classes, interchanges, ramp and weaving lengths.",
    "<b>Safe infrastructure:</b> self-explaining and forgiving roads, clear zones, frangible poles, "
    "containment levels.",
    "<b>Lectures 6 and 7</b> (road safety analysis, speed management) — the newest material and the least "
    "covered so far.",
]):
    A(t)
A(P("References", H3))
A(P("The seven lecture slide decks are the exam source: road classification, alignment and design speed, "
    "cross-section design, intersection design and discontinuities, safe infrastructure design, road "
    "safety analysis, speed management. The course study manual (4326, 2026-2027) carries the exam "
    "conditions. Where a slide gives a design table or formula, the exam asks for that number."))

A(PageBreak())

# ---------------- 5. IST ----------------
A(P("5. Intelligent Solutions in Transportation_DL — two written evaluations", H2))
A(P("Distance learning: written evaluation during the teaching period 50% + written exam 50%, both closed "
    "book; the second chance repeats only the written exam. AI may be used for grammar, idea generation "
    "and code debugging, must be disclosed in a note, and is prohibited in exams."))
A(P("Work to do", H3))
for t in steps([
    "<b>Course framing:</b> what makes a transport solution intelligent, the intelligence chain, the five "
    "functional areas (ATIS, ATMS, CVO, APTS, AVCS) and the three strategic options.",
    "<b>APTS:</b> level-of-service parameters, fleet management and AVL, signal priority, fare media, the "
    "economics of fixed-route operation.",
    "<b>Traffic detectors:</b> inductive loops, radar, video and Bluetooth, and the recall/precision "
    "trade-offs in measurement.",
    "<b>Video analytics work session:</b> tracking, counting, and the exported dataset used in class.",
    "<b>Readings:</b> the ITS deployment review, the business-case paper and the two case studies — take "
    "the numbers, not the prose.",
    "<b>Work sessions 1-4</b>, including the calculation sheets; they are the practical evaluation.",
]):
    A(t)
A(P("References", H3))
for t in steps([
    "Li, F., et al. (2012). Making a business case for intelligent transport systems: a holistic business "
    "model framework. <i>Transport Reviews</i>, November 2012. doi:10.1080/01441647.2012.740096.",
    "<i>Potentials for Intelligent Transportation Systems Deployment in Developing Countries — A Case "
    "Study</i>. Conference paper, June 2014 (Dhaka case).",
    "<i>Intelligent Transportation Systems for Sustainable Development in Asia and the Pacific</i>. UN "
    "ESCAP working paper, ICT and Disaster Risk Reduction Division.",
    "<i>Intelligent transport systems for better urban mobility</i> — CIVITAS case study, Bologna.",
    "ATIS course reading, the ITS deployment review, and the work-session workbooks with solutions.",
]):
    A(t)

A(PageBreak())
A(P("How this gets done", H2))
for t in steps([
    "Behavioural Interventions first: the topic choice blocks everything else in that assignment.",
    "Sustainable Transportation Policy in parallel: the city and the issue, then the four fixed sections.",
    "Transport Modelling and Transport Infrastructure are pure exam preparation — exercises and design "
    "numbers, no writing.",
    "Intelligent Solutions: the work sessions and the remaining lecture material before the in-term "
    "evaluation.",
    "Notes already written for every course come from the official material; they are the starting point, "
    "not a substitute for the student's own reading.",
]):
    A(t)
A(P("Nothing has been submitted to Blackboard for any course. Submission happens only when the student "
    "does it.", SMALL))
A(P("Prepared by the StudyBot agent for Muhammad and Ahmad Kaleem — 28 October 2026.", SMALL))

doc = BaseDocTemplate(OUT, pagesize=A4, leftMargin=M, rightMargin=M, topMargin=M, bottomMargin=18 * mm,
                      title="StudyBot - Assignments work plan and references",
                      author="Hermes Agent for Muhammad / Ahmad Kaleem",
                      subject="Per-assignment tasks, deliverables and references, 2026-2027")
doc.addPageTemplates([PageTemplate(id="main", frames=[Frame(M, 18 * mm, CW, PAGE_H - M - 18 * mm, id="f")],
                                   onPage=footer)])
doc.build(s)
print("PDF:", OUT, os.path.getsize(OUT), "bytes")
