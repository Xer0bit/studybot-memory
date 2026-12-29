#!/usr/bin/env python3
"""Build the Intervention Mapping presentation (16:9) with strict grid alignment."""
import os
from pptx import Presentation
from pptx.util import Inches, Pt, Emu
from pptx.dml.color import RGBColor
from pptx.enum.text import PP_ALIGN, MSO_ANCHOR
from pptx.enum.shapes import MSO_SHAPE
from PIL import Image

OUT = "/home/xer0bit/Desktop/StudyBot/study/deck/BI_Intervention_Mapping_STEPS1-3.pptx"
FIG = "/home/xer0bit/Desktop/StudyBot/study/deck/fig"

NAVY = RGBColor(0x0F, 0x2A, 0x44)
INK = RGBColor(0x1B, 0x24, 0x30)
AMBER = RGBColor(0xE8, 0xA3, 0x3D)
TEAL = RGBColor(0x2E, 0x7D, 0x7B)
GREY = RGBColor(0x6B, 0x75, 0x82)
LGREY = RGBColor(0xE3, 0xE6, 0xEA)
LIGHT = RGBColor(0xF4, 0xF6, 0xF8)
WHITE = RGBColor(0xFF, 0xFF, 0xFF)
RED = RGBColor(0xB4, 0x53, 0x4F)

SW, SH = 13.333, 7.5
ML, MR = 0.62, 0.62
CW = SW - ML - MR
T_KICK, T_TITLE, T_RULE, T_BODY, T_FOOT = 0.42, 0.70, 1.58, 1.86, 7.06

prs = Presentation()
prs.slide_width = Inches(SW)
prs.slide_height = Inches(SH)
BLANK = prs.slide_layouts[6]


def slide(bg=WHITE):
    s = prs.slides.add_slide(BLANK)
    s.background.fill.solid()
    s.background.fill.fore_color.rgb = bg
    return s


def tb(s, x, y, w, h, text, size=14, color=INK, bold=False, align=PP_ALIGN.LEFT,
       spacing=1.12, anchor=MSO_ANCHOR.TOP, font="Liberation Sans", space_after=0):
    box = s.shapes.add_textbox(Inches(x), Inches(y), Inches(w), Inches(h))
    tf = box.text_frame
    tf.word_wrap = True
    tf.vertical_anchor = anchor
    tf.margin_left = 0; tf.margin_right = 0; tf.margin_top = 0; tf.margin_bottom = 0
    lines = text.split("\n")
    for i, line in enumerate(lines):
        p = tf.paragraphs[0] if i == 0 else tf.add_paragraph()
        p.alignment = align
        p.line_spacing = spacing
        p.space_after = Pt(space_after)
        r = p.add_run()
        r.text = line
        r.font.size = Pt(size)
        r.font.bold = bold
        r.font.color.rgb = color
        r.font.name = font
    return box


def rect(s, x, y, w, h, fill, line=None, shape=MSO_SHAPE.ROUNDED_RECTANGLE, radius=0.06):
    sh = s.shapes.add_shape(shape, Inches(x), Inches(y), Inches(w), Inches(h))
    if shape == MSO_SHAPE.ROUNDED_RECTANGLE:
        try:
            sh.adjustments[0] = radius
        except Exception:
            pass
    sh.fill.solid()
    sh.fill.fore_color.rgb = fill
    if line is None:
        sh.line.fill.background()
    else:
        sh.line.color.rgb = line
        sh.line.width = Pt(1)
    sh.shadow.inherit = False
    sh.text_frame.text = ""
    return sh


def header(s, kicker, title, number=None):
    tb(s, ML, T_KICK, CW, 0.26, kicker.upper(), size=10, color=AMBER, bold=True, spacing=1.0)
    tb(s, ML, T_TITLE, CW, 0.8, title, size=26, color=NAVY, bold=True, spacing=1.02)
    line = s.shapes.add_shape(MSO_SHAPE.RECTANGLE, Inches(ML), Inches(T_RULE), Inches(CW), Pt(1.1))
    line.fill.solid(); line.fill.fore_color.rgb = LGREY; line.line.fill.background(); line.shadow.inherit = False
    acc = s.shapes.add_shape(MSO_SHAPE.RECTANGLE, Inches(ML), Inches(T_RULE), Inches(1.15), Pt(2.6))
    acc.fill.solid(); acc.fill.fore_color.rgb = AMBER; acc.line.fill.background(); acc.shadow.inherit = False
    if number is not None:
        tb(s, ML, T_FOOT, CW * 0.8, 0.22,
           "Behavioural Interventions_DL   ·   Intervention Mapping, steps 1-3   ·   working draft, not for submission",
           size=8.5, color=GREY)
        tb(s, SW - MR - 0.6, T_FOOT, 0.6, 0.22, str(number), size=8.5, color=GREY, align=PP_ALIGN.RIGHT)


def picture(s, path, x, y, w=None, h=None, border=True):
    iw, ih = Image.open(path).size
    ar = ih / iw
    if w and not h:
        h = w * ar
    elif h and not w:
        w = h / ar
    pic = s.shapes.add_picture(path, Inches(x), Inches(y), Inches(w), Inches(h))
    if border:
        pic.line.color.rgb = LGREY
        pic.line.width = Pt(0.75)
    return w, h


def table(s, rows, x, y, w, col_w, row_h=0.42, head_h=0.46, size=10.5, head_size=10.5):
    nrows, ncols = len(rows), len(rows[0])
    shape = s.shapes.add_table(nrows, ncols, Inches(x), Inches(y), Inches(w),
                               Inches(head_h + row_h * (nrows - 1)))
    t = shape.table
    for i, cw in enumerate(col_w):
        t.columns[i].width = Inches(cw)
    t.rows[0].height = Inches(head_h)
    for r in range(1, nrows):
        t.rows[r].height = Inches(row_h)
    for r in range(nrows):
        for c in range(ncols):
            cell = t.cell(r, c)
            cell.margin_left = Inches(0.08)
            cell.margin_right = Inches(0.08)
            cell.margin_top = Inches(0.035)
            cell.margin_bottom = Inches(0.035)
            cell.vertical_anchor = MSO_ANCHOR.MIDDLE
            cell.fill.solid()
            cell.fill.fore_color.rgb = NAVY if r == 0 else (WHITE if r % 2 else LIGHT)
            tf = cell.text_frame
            tf.word_wrap = True
            p = tf.paragraphs[0]
            p.alignment = PP_ALIGN.LEFT
            p.line_spacing = 1.05
            run = p.add_run()
            run.text = str(rows[r][c])
            run.font.size = Pt(head_size if r == 0 else size)
            run.font.bold = (r == 0) or (c == 0 and ncols > 2)
            run.font.color.rgb = WHITE if r == 0 else INK
            run.font.name = "Liberation Sans"
    return t


# ------------------------------------------------------------------ 1. title
s = slide()
band_h = 3.05
rect(s, 0, 0, SW, band_h, NAVY, shape=MSO_SHAPE.RECTANGLE, radius=0)
tb(s, ML, 0.75, CW * 0.72, 0.3, "BEHAVIOURAL INTERVENTIONS_DL  ·  4324-2627",
   size=10.5, color=AMBER, bold=True)
tb(s, ML, 1.18, CW * 0.78, 1.7,
   "Speeding on the ring:\nwhat would actually change it",
   size=36, color=WHITE, bold=True, spacing=1.04)
tb(s, ML, 2.52, CW * 0.6, 0.34,
   "Intervention Mapping, steps 1 to 3 — presented as one argument, not three chapters",
   size=13, color=RGBColor(0xC9, 0xD3, 0xDF))
w, h = picture(s, f"{FIG}/map_leuven.png", ML, band_h + 0.38, w=4.35)
tb(s, ML + 5.15, band_h + 0.42, CW - 5.15, 2.6,
   "Distance learners' assignment\n\n"
   "At-risk population   private car drivers, 18-30, licence under five years\n"
   "Setting  50 km/h urban arterials, Leuven (Belgium)\n"
   "Deliverable  15-minute video presentation, steps 1-3\n\n"
   "Master of Transportation Sciences by Distance Learning",
   size=11, color=INK, spacing=1.3)
tb(s, ML, band_h + 0.38 + h + 0.14, 5.0, 0.3,
   "Map: © OpenStreetMap contributors (ODbL)", size=8, color=GREY)
tb(s, ML, 7.05, CW, 0.3,
   "Draft for review — not submitted to Blackboard.", size=8.5, color=GREY)

# ------------------------------------------------------------------ 2. what this covers
s = slide()
header(s, "How this presentation is built", "Three steps, one chain of reasoning", 2)
steps = [
    ("STEP 1", "What is the problem,\nand who produces it?", "Crashes are the outcome.\nThe behaviour is the cause.\nFour environmental agents\ncarry half of the causes.", NAVY),
    ("STEP 2", "What exactly has to\nchange, and in whom?", "Four performance objectives,\npositive wording.\nOne change objective each,\nchosen on relevance\nand changeability.", TEAL),
    ("STEP 3", "What would actually\nproduce that change?", "One theory-based method\nand one strategy per\nchange objective,\nwith its parameters.\nNothing decorative.", AMBER),
]
x = ML
bw = (CW - 0.5) / 3
for i, (k, q, body, col) in enumerate(steps):
    bx = ML + i * (bw + 0.25)
    rect(s, bx, T_BODY, bw, 3.55, LIGHT, line=LGREY)
    rect(s, bx, T_BODY, bw, 0.1, col, shape=MSO_SHAPE.RECTANGLE, radius=0)
    tb(s, bx + 0.26, T_BODY + 0.32, bw - 0.52, 0.26, k, size=10, color=col, bold=True)
    tb(s, bx + 0.26, T_BODY + 0.68, bw - 0.52, 0.9, q, size=17, color=NAVY, bold=True, spacing=1.06)
    tb(s, bx + 0.26, T_BODY + 1.72, bw - 0.52, 1.6, body, size=11, color=INK, spacing=1.35)
tb(s, ML, 5.75, CW, 0.9,
   "The claim of the presentation: most speed campaigns fail because they stop at step 2 — they name what should change\n"
   "but never choose a method with the parameters intact. This one carries the chain through to what would be delivered.",
   size=12, color=GREY, spacing=1.35)

# ------------------------------------------------------------------ 3. the problem
s = slide()
header(s, "Step 1 · the problem", "A street that works as a bypass and as a neighbourhood", 3)
cols = [
    ("Health problem", "Speeding raises both the chance of a crash and the severity of the injury. Kinetic energy rises with the\nsquare of speed, so the same mistake costs more at 60 than at 50.", NAVY),
    ("Behaviour", "Not one act but a pattern: the same drivers, on the same stretches,\nat the same times.", TEAL),
    ("Environment", "Geometry that invites speed, weak and unpredictable enforcement, and a norm in which\n\"everyone drives a bit over\".", AMBER),
]
bw3 = (CW - 0.9 - 3.3) / 3
for i, (t, body, col) in enumerate(cols):
    bx = ML + i * (bw3 + 0.45)
    rect(s, bx, T_BODY, 0.05, 1.35, col, shape=MSO_SHAPE.RECTANGLE, radius=0)
    tb(s, bx + 0.18, T_BODY, bw3 - 0.18, 0.3, t, size=12, color=col, bold=True)
    tb(s, bx + 0.18, T_BODY + 0.36, bw3 - 0.18, 1.25, body, size=9.8, color=INK, spacing=1.26)
w, h = picture(s, f"{FIG}/stopping.png", ML, 3.30, w=7.9)
tb(s, ML + 8.2, 3.38, CW - 8.2, 2.8,
   "Why the number matters\n\n"
   "At 50 km/h a dry-road stop needs about 28 m.\nAt 60 km/h it needs 37 m — nine metres more,\nin exactly the situation where a child steps off\n"
   "the pavement.\n\n"
   "On a wet road the same 10 km/h costs fifteen\nmetres. That is the case for treating speed\nadaptation as a separate behaviour.",
   size=10.5, color=INK, spacing=1.3)
tb(s, ML, 6.62, CW * 0.62, 0.3,
   "Computed: 1 s reaction time, μ = 0.7 dry / 0.4 wet, g = 9.81 m/s².",
   size=8.2, color=GREY)

# ------------------------------------------------------------------ 4. population & setting
s = slide()
header(s, "Step 1 · population and setting", "Who we are changing it for — and why this group", 4)
left = [
    ("At-risk population", "Private car drivers aged 18-30, licensed under five years, driving the selected arterials regularly."),
    ("Why this group", "Highest crash involvement per kilometre, most receptive to norms and habit formation, and still in contact with driving schools and parents — two of the four agents."),
    ("Setting", "Urban 50 km/h arterials with mixed traffic: through traffic, buses, cyclists, schoolchildren."),
    ("What we are not doing", "No campaign aimed at \"all drivers\". A message for everyone is a message for no one, and it cannot carry a method."),
]
y = T_BODY
for head, body in left:
    tb(s, ML, y, 6.3, 0.26, head, size=11, color=TEAL, bold=True)
    tb(s, ML, y + 0.28, 6.3, 0.8, body, size=10.5, color=INK, spacing=1.3)
    y += 1.24
sx = 7.05
rect(s, sx, T_BODY, CW - (sx - ML), 1.45, LIGHT, line=LGREY)
tb(s, sx + 0.3, T_BODY + 0.2, 2.6, 0.7, "72 s", size=40, color=AMBER, bold=True)
tb(s, sx + 0.3, T_BODY + 0.92, 3.2, 0.4, "saved over 6 km by driving 60 instead of 50", size=9.5, color=INK)
rect(s, sx, T_BODY + 1.7, CW - (sx - ML), 1.45, LIGHT, line=LGREY)
tb(s, sx + 0.3, T_BODY + 1.9, 2.6, 0.7, "+9 m", size=40, color=NAVY, bold=True)
tb(s, sx + 0.3, T_BODY + 2.62, 3.2, 0.4, "of extra stopping distance on a dry road", size=9.5, color=INK)
tb(s, sx, T_BODY + 3.42, CW - (sx - ML), 1.6,
   "The arithmetic the whole intervention rests on: ten kilometres an hour buys about a minute on a six-kilometre trip,\n"
   "and costs nine metres of stopping distance. A message that does not accept this trade is not credible.",
   size=10, color=GREY, spacing=1.3)

# ------------------------------------------------------------------ 5. planning group
s = slide()
header(s, "Step 1 · planning group", "The people who can actually act on the environment", 5)
rows = [["Member", "Why they sit in the group"],
        ["Traffic safety researcher, chair", "owns the method, keeps the IM steps honest"],
        ["City mobility / road safety department", "owns the road design and the 50 km/h layout"],
        ["Police traffic unit", "owns enforcement and its visibility"],
        ["Driving school representative", "reaches the group before and after licensing"],
        ["Two young drivers, 18-30", "the population's own voice in its own design"],
        ["City communication officer", "framing, channels, reach"],
        ["Parent or partner representative", "the interpersonal environmental agent"],
        ["Cycling / pedestrian association", "the parties exposed to the risk"]]
table(s, rows, ML, T_BODY, CW, [4.0, CW - 4.0], row_h=0.46, head_h=0.44, size=10.5)
tb(s, ML, 6.55, CW, 0.4,
   "The group is not a steering committee: it holds the two environmental agents whose behaviour the programme needs to change.",
   size=10.5, color=GREY)

# ------------------------------------------------------------------ 6. the model (full figure)
s = slide()
header(s, "Step 1 · the process model", "PRECEDE-PROCEED, read left to right", 6)
w, h = picture(s, f"{FIG}/model.png", ML, T_BODY + 0.02, w=CW)

# ------------------------------------------------------------------ 7. selection
s = slide()
header(s, "Step 1 · selection", "Two behaviours, two environmental agents — stated as they are now", 7)

def card(x, y, w, h, tag, tagcol, title, items):
    rect(s, x, y, w, h, LIGHT, line=LGREY)
    tb(s, x + 0.24, y + 0.2, w - 0.48, 0.24, tag, size=9.5, color=tagcol, bold=True)
    tb(s, x + 0.24, y + 0.5, w - 0.48, 0.62, title, size=13.5, color=NAVY, bold=True, spacing=1.08)
    tb(s, x + 0.24, y + 1.18, w - 0.48, h - 1.3, items, size=10.5, color=INK, spacing=1.35)

cw2 = (CW - 0.3) / 2
card(ML, T_BODY, cw2, 2.05, "AT-RISK POPULATION · NEGATIVE FORMULATION", NAVY,
     "B1  Young drivers do not keep their speed at or below 50 km/h on the arterials",
     "Sub-behaviours: choose a speed above 50 · hold it along the stretch · accelerate when the road widens · ignore the speedometer · match the car in front")
card(ML, T_BODY + 2.3, cw2, 2.05, "AT-RISK POPULATION · NEGATIVE FORMULATION", NAVY,
     "B2  Young drivers do not adapt their speed to rain, darkness or crowding",
     "Sub-behaviours: keep the dry-weather speed in rain · keep speed in poor visibility · do not slow for cyclists or children near the road")
card(ML + cw2 + 0.3, T_BODY, cw2, 2.05, "ENVIRONMENTAL AGENT 1", AMBER,
     "E1  Parents and partners do not comment on a young driver's speeding",
     "Sub-behaviours: do not raise it · do not refuse to travel as a passenger · do not praise compliance · model their own speed")
card(ML + cw2 + 0.3, T_BODY + 2.3, cw2, 2.05, "ENVIRONMENTAL AGENT 2", AMBER,
     "E2  The road authority does not apply speed-reducing design to the corridors",
     "Sub-behaviours: does not narrow or raise crossings · does not review the corridor after crashes · does not publish measured speeds")

# ------------------------------------------------------------------ 8. performance objectives
s = slide()
header(s, "Step 2 · performance objectives", "Four objectives, phrased as what should happen", 8)
rows = [["", "Type", "Performance objective"],
        ["PO1", "Behavioural", "Young drivers drive at or below 50 km/h along the selected urban arterials"],
        ["PO2", "Behavioural", "Young drivers reduce speed to suit rain, darkness, congestion, cyclists and children near the road"],
        ["PO3", "Environmental", "Parents and partners of young drivers comment on speeding and refuse to travel as a passenger when the driver speeds"],
        ["PO4", "Environmental", "The road authority applies speed-reducing design to the selected corridors and publishes the measured speeds"]]
table(s, rows, ML, T_BODY, CW, [1.0, 1.75, CW - 2.75], row_h=0.92, head_h=0.42, size=11.5)
tb(s, ML, 6.15, CW, 0.7,
   "Rule from the handbook: the wording is positive and observable. \"Awareness should rise\" is not a performance objective;\n"
   "\"drives at or below 50 km/h\" is, because someone can watch it happen.",
   size=11, color=GREY, spacing=1.32)

# ------------------------------------------------------------------ 9. matrix
s = slide()
header(s, "Step 2 · determinants to change objectives", "The matrix: rows are objectives, columns are what has to move", 9)
rows = [["", "Knowledge", "Risk perception", "Attitudes", "Self-efficacy & skills", "Social norms", "Habit"],
        ["PO1", "names the limit and the 50/60 stopping gap", "accepts own risk rises with speed", "sees the limit as reasonable", "holds 50 while being overtaken", "most peers do not speed heavily", "limiter cue on entering"],
        ["PO2", "knows how rain changes stopping", "risk is situational, not general", "slowing in rain is normal", "adapts speed in simulator", "others slow in rain too", "weather cue triggers slowing"],
        ["PO3", "knows how to raise it", "their own trip is at risk", "speaking up is legitimate", "has a sentence ready", "other parents speak up", "—"],
        ["PO4", "knows the design measures", "design beats signage", "design is not anti-car", "has budget and mandate", "other cities are doing it", "—"]]
table(s, rows, ML, T_BODY, CW, [0.75, 1.75, 1.85, 1.65, 1.95, 1.9, CW - 9.85], row_h=0.62, head_h=0.5, size=9.2, head_size=9.2)
tb(s, ML, 6.35, CW, 0.5,
   "An empty cell is a decision: for those objectives that determinant is not worth a programme component. The full matrix is the justification, not the deliverable.",
   size=10.2, color=GREY)

# ------------------------------------------------------------------ 10. selection of COs
s = slide()
header(s, "Step 2 · selection", "One change objective per performance objective", 10)
rows = [["", "Selected change objective", "Relevance", "Changeability"],
        ["PO1", "Young drivers apply an implementation intention: on entering the arterial, set the limiter to 50",
         "+ high: targets the automatic part of speed choice", "+ high: one cue-response pair, trainable in a session"],
        ["PO2", "Young drivers demonstrate speed adaptation in a simulator: rain, darkness, a child near the road",
         "+ high: the situational skill is what fails", "+ moderate: needs simulator or wet-road exercise"],
        ["PO3", "Parents and partners feel able to say it: a rehearsed sentence and a role play of the conversation",
         "+ high: the agent's only real lever is the conversation", "+ high: 90-minute facilitated session"],
        ["PO4", "Road-authority staff apply speed-reducing design on the corridor and publish the measured speeds",
         "+ high: design changes behaviour more reliably than signs", "+ moderate: needs budget, mandate, standard"]]
table(s, rows, ML, T_BODY, CW, [0.75, 5.4, 3.0, CW - 9.15], row_h=0.92, head_h=0.46, size=9.6)
tb(s, ML, 6.55, CW, 0.4,
   "The brief asks for four change objectives, not forty. The matrix justifies the choice; these four are what the programme is built on.",
   size=10.2, color=GREY)

# ------------------------------------------------------------------ 11-12. methods
def methods_slide(kicker, title, num, rows, note):
    s = slide()
    header(s, kicker, title, num)
    table(s, rows, ML, T_BODY, CW, [2.3, 2.35, 3.55, CW - 8.2], row_h=1.75, head_h=0.42, size=9.6)
    tb(s, ML, 6.5, CW, 0.5, note, size=10.2, color=GREY, spacing=1.3)
    return s

methods_slide("Step 3 · methods and strategies (1 of 2)", "Methods are mechanisms; strategies are how they arrive", 11,
              [["Change objective", "Method", "Strategy", "Critical parameters"],
               ["PO1 · implementation intention for the limiter",
                "Implementation intentions (habit and automatic behaviour)",
                "Dashboard card plus a one-week self-monitoring app: \"on entering the arterial, set the limiter to 50\", daily tick",
                "Concrete, reliably occurring cue; explicit cue-response link; short follow-up, or the intention decays"],
               ["PO2 · speed adaptation in rain and darkness",
                "Active learning with immediate feedback",
                "Simulator module: the same route dry, wet and dark, with braking-distance and near-miss feedback after each run",
                "Practise, do not watch; feedback immediate and specific; include the critical conditions; enough trials to stabilise"]],
              "Both objectives target skill and automaticity, not knowledge: this group already knows the limit, and already accepts the risk in general terms.")

methods_slide("Step 3 · methods and strategies (2 of 2)", "The environmental agents need the same rigour", 12,
              [["Change objective", "Method", "Strategy", "Critical parameters"],
               ["PO3 · parents and partners able to speak up",
                "Facilitation and skills training with modelling",
                "90-minute session: coping-model video of an ordinary parent raising speed, then paired role play with feedback",
                "Skilled facilitator; coping rather than mastery model; practice with feedback; psychological safety in the room"],
               ["PO4 · speed-reducing design on the corridor",
                "Technical assistance and participatory problem solving",
                "Joint corridor workshop: measured speeds on a map, measures ranked by cost and effect, then an adopted design standard",
                "Real decision authority in the room; data both sides accept; a mandate and a budget line; a published standard to follow"]],
              "Rejected on purpose: a fear-appeal campaign on crash risk, and a general \"respect the limit\" media campaign. The first backfires without self-efficacy; the second has no method at all.")

# ------------------------------------------------------------------ 13. what would tell us it worked
s = slide()
header(s, "Beyond steps 1-3 · evaluation", "What would tell us it worked — and what would not", 13)
rows = [["Indicator", "Where it comes from", "When"],
        ["Vehicles per hour, peak and off-peak, three count points", "permanent counters", "continuous"],
        ["Share of traffic that is through traffic", "origin-destination survey", "before and after"],
        ["85th percentile speed on the corridor", "radar or loop measurement", "quarterly"],
        ["Casualties and serious injuries — corridor AND the streets that absorb diverted traffic", "police crash records", "quarterly"],
        ["NO₂ and PM at the ring facade", "fixed measurement points", "continuous"],
        ["Cycling counts and bus journey times", "city and operator data", "quarterly"]]
table(s, rows, ML, T_BODY, CW, [5.4, 3.9, CW - 9.3], row_h=0.5, head_h=0.42, size=10)
tb(s, ML, 5.75, CW, 1.0,
   "The fourth row is the one that decides whether this is an honest programme: a scheme can look successful on the ring\n"
   "and simply push the harm one street sideways. The displacement measurement is designed in from the start, not added\n"
   "when someone asks.",
   size=11, color=INK, spacing=1.35)

# ------------------------------------------------------------------ 14. close
s = slide(bg=NAVY)
tb(s, ML, 0.9, CW * 0.8, 0.3, "IN ONE SENTENCE", size=10.5, color=AMBER, bold=True)
tb(s, ML, 1.35, CW * 0.88, 1.9,
   "The problem is speed. The levers are habit, situational skill, one conversation inside the\n"
   "family, and one street design — and all four are measurable.",
   size=24, color=WHITE, bold=True, spacing=1.18)
tb(s, ML, 3.55, CW * 0.46, 2.2,
   "Next, and outside this assignment\n\n"
   "•  Programme design (material, sequence, channels)\n"
   "•  Adoption and implementation planning\n"
   "•  Effect and process evaluation",
   size=11.5, color=RGBColor(0xC9, 0xD3, 0xDF), spacing=1.4)
tb(s, ML + CW * 0.52, 3.55, CW * 0.46, 2.4,
   "Sources\n\n"
   "Eldredge, Markham, Ruiter, Fernández, Kok & Parcel (2016),\n"
   "Planning Health Promotion Programs: An Intervention Mapping\n"
   "Approach, Wiley — chapters 1, 4, 5 and 6.\n"
   "Course recordings: Intervention Mapping steps 1-3.\n"
   "Map data © OpenStreetMap contributors (ODbL).",
   size=9.5, color=RGBColor(0xA9, 0xB6, 0xC6), spacing=1.3)
tb(s, ML, 6.55, CW, 0.3, "Draft for review — not submitted to Blackboard.", size=9, color=RGBColor(0x8C, 0x9A, 0xAC))

os.makedirs(os.path.dirname(OUT), exist_ok=True)
prs.save(OUT)
print("saved", OUT, os.path.getsize(OUT), "bytes,", len(prs.slides.__iter__.__self__._sldIdLst), "slides")
