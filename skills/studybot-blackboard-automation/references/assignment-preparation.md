# Preparing the graded assignments

Two courses carry written assignments; the other three are exam-only. The user's standing rule is
**prepare, explain, build together — the agent never submits on its own initiative**. Reading and
drafting touch no submission state; submission is the student's act, on their word. He may ask for it
explicitly once he has confirmed a specific file, and the narrow rule for that is in SKILL.md's
standing gate — a confirmation naming the file and the dropbox, one action, plus a restatement of
that course's AI policy.

## Deliverables per course (what the student actually hands in)

| Course | Handed in | Exam |
|---|---|---|
| Behavioural Interventions_DL | video presentation (steps 1-3, max 15 min, slides), portfolio 2-4 pages with critical reflection, online short learning programme | written, closed book |
| Sustainable Transportation Policy_DL | case study paper (max 10 pages of text) + separate critical reflection on AI use (max 3 pages) | written, closed book, 20 questions |
| Transport Modelling_DL | nothing | online closed book, 100 %, pass 10/20, scientific calculator |
| Transport Infrastructure_DL | nothing | written closed book, MCQ with higher cut-off + open questions |
| Intelligent Solutions_DL | nothing | two closed-book written evaluations |

When the user asks "what do I have to deliver, which course and when", answer with that table plus
the weights and deadlines **read fresh from the briefs and manuals** — never from a previous year's
numbers or from memory, because the weights and dates change between academic years. Say plainly
that exam slots are set centrally and are not in any course manual.

## Order of investigation

1. **The brief PDF first**, not the lecture video. Lecturers often describe last year's on-campus
   version; the brief in the course folder overrides it. Download it through the API, `pdftotext
   -layout`, and quote weights, page limits and deadlines only from that text.
2. **The study manual second** for the weight split, the pass conditions and the AI rules.
3. **The course notes third** — they already condense the handbook chapters the assignment draws on.

### Gather these before drafting a sentence

A draft started before the sources are on disk stalls at the first citation and then gets filled with
plausible-sounding text. Both lists below are course-provided, so "missing" means not yet pulled
through the API, not unavailable.

- **Behavioural Interventions:** Intervention Mapping handbook chapters 1, 4, 5 and 6 (ch. 6 holds
the method tables Step 3 is marked against); the PRECEDE-PROCEED recording and slide deck; the
online-module reader on road-user behaviour; and the three worked examples in the `Assignment`
folder (portfolio, accompanying note, PPT with recording). Plus one concrete local source for the
chosen problem — a municipal count, a police crash figure, a news report with numbers — because a
problem statement without a number cannot be written.
- **Sustainable Transportation Policy:** lecture recordings and decks for CATWOE, STEEP, scenario
planning, the business model canvas and induced demand; the four course readers (TUT-POL 2018,
Future Demand 2014, Performance-Based Planning 2016, the Latin America and Caribbean reader);
Osterwalder and Pigneur plus the CANVAS handbook chapter; and the European Commission 2024 AI
principles document, which the reflection is graded against by name.

Order the work by dependency, not by size: the case choice blocks everything downstream, so it is
the first session's only job. Draft in the brief's own section order, and leave the reflection
(portfolio, AI reflection) until after the technical part exists, since its content is what actually
happened during the work.

## Behavioural Interventions_DL — Intervention Mapping steps 1-3

Deliverables: a 15-minute video presentation with slides, a portfolio of 2-4 pages including a
critical reflection on the process (APA), and an accompanying note that clarifies the slides. Every
file carries the student's first and last name.

Fixed content, step by step:

- **Step 1** problem statement; planning group (roles and why each is in it); PRECEDE-PROCEED with
  sub-behaviours of the at-risk population, each environmental agent's behaviour *and*
  sub-behaviours, and predisposing/reinforcing/enabling factors attached to those sub-behaviours for
  both populations; **visualised as a figure**. Then the selection: two behaviours of the at-risk
  population and two environmental agents (one sub-behaviour each), all stated negatively.
- **Step 2** four performance objectives worded positively (two behavioural, two environmental);
  determinants crossed with the POs to build the change-objective matrix; then **select exactly one
  change objective per PO** on relevance and changeability — four COs in total.
- **Step 3** one method plus one strategy per selected CO, each justified with the critical
  parameters for use from the handbook tables.

Traps that cost real time:

- **The matrix is not the output.** Submitting the full determinant matrix instead of the four
  selected COs misses the brief's requirement. Show the matrix as working, then the selection.
- **Step 3 needs a method with intact parameters, not a channel.** A poster, a video or a social-media
  campaign with no named method is decoration; the handbook's own phrase is "the case of the
  missing methods".
- **Fear appeals need self-efficacy.** High threat with low coping produces denial, so pair any risk
  message with a feasible action and a personal-relevance framing (gain frame for prevention).
- **The PRECEDE-PROCEED figure must actually be drawn** — the content table does not satisfy
  "visualisation".

## Sustainable Transportation Policy_DL — case study paper + AI reflection

Paper: max 10 pages of text (title page, contents and references excluded), APA, PDF, named
`Name_STP-DL_2026-2027`. The four sections are fixed: introduction; background (objective,
indicators of success, the concrete solution, CATWOE applied element by element); proposed strategy
(feasibility, stakeholders who gain and resist with reasons, costs and revenues, CANVAS, STEEP);
recommendations (overruns, monitoring and enforcement, replicability).

Reflection: max 3 pages, named `Name_Reflection_AI_STP-DL_2026-2027`, four parts — how AI was used,
benefits and drawbacks, what was learned, and the European Commission 2024 principles (reliability,
honesty, respect, accountability).

Two design lessons worth carrying:

- **Build the displacement check into the indicators.** Any measure that reroutes traffic must
  measure the streets that receive it, otherwise the evaluation can show success while harm moved
  next door.
- **Keep cost figures structural until real ones are sourced.** Write the cost and revenue lines
  (capital, operating, revenue, avoided cost labelled as such) and leave the amounts to be filled
  from the city's own investment plan. Never put a plausible-looking number in a graded document.

### Count the graded components, not the documents

Each of the two written courses carries a **big item plus a separate 10 % document** — BI: the video
presentation (55 %) *and* the portfolio (10 %); STP: the case-study paper (50 %) *and* the AI
reflection (10 %). A working set that contains only the two big drafts looks finished and is two
graded components short, so before reporting progress list every component from the brief and mark
each one present or missing by filename. The 10 % documents are the ones that go missing, because
they are short, they are listed under a separate heading in the brief, and they depend on the big
one being drafted first.

Both are reflections, so write the argument and leave the personal experience to the student:
`[square bracket]` every place that needs their own account of what they actually did and when,
and say in the covering message that those are the passages an examiner reads for honesty.

### The third BI component is a nest of tests, not a document

The "online short learning programme" line in the table is worth 5 % and is pass/fail, which makes it
look like an administrative formality. It is not: the study manual says a missing compulsory component
fails the whole course regardless of the exam mark, so it is simultaneously the least valuable and the
most dangerous item on the list.

Its actual shape is eight submodules, one per behaviour-change model (Theory of Planned Behaviour,
Health Belief Model, Protection Motivation Theory, Self-determination Theory, Implementation
Intentions, Transtheoretical Model, Reflective-Impulsive, Habitual Behaviour), and **seventeen
`x-bb-asmt-test-link` items** — a recap test and an evaluation test per submodule, plus an
intermediate test. They carry no due date and unlimited attempts, and several already return
"content is no longer available", so a count of "seventeen outstanding" is wrong in both directions.

**The deliverable is a revision pack, not a set of completed attempts.** These items record the
student's knowledge as their result. Build one page per submodule in the module's own order, each
with the model, its constructs, the number that gets tested and the trap, sourced from the module
`Reader` — the cheat-sheet cards for those same models are already written and verified against it,
so strip their `CORE / bullets / DEF / Q / TRAP` blocks rather than re-reading the Reader. Pair it
with the three practical facts: unlimited attempts means a poor first score costs nothing, "mark is
based on the last attempt with a mark" means an unsubmitted attempt does not count, and some items
are dead so an empty one need not be completed.

- **Map each European Commission principle to a concrete decision, not to a definition.**
  Reliability → the source-tracing rule and which documents were used; honesty → exactly which tasks
  the tool supported and the fact that no local data was generated; respect → correct APA citation
  and refusing to invent figures about a real city's road safety; accountability → the student
  remains answerable for every word. A reflection that recites the four principles without attaching
  each to something that happened in the work is the weakest version of the deliverable.

## The video component: mirror the lecturer's example deck

The 15-minute presentation is the 55 % item. **The marking follows the worked example in the course's
`Assignment` folder, so read that deck before designing anything** — `Example: PPT & recording`
contains the lecturer's own full assignment ("Intervention Mapping (Steps 1 to 3) for Vehicle Crashes
in Lebanon"). It is 30 slides with a fixed structure, and a deck of your own invention is wrong even
when every piece of content in it is right.

Its actual flow — reproduce this order:

title → introduction with one sourced national statistic → **problem statement as data tables**
(nationality, region, month, gender, road-user type, age group) → the problem stated again as **one
sentence** → Step 1 Task 1 planning group → PRECEDE-PROCEED figure → sub-behaviours 1 & 2 with
predisposing → reinforcing → enabling → environmental agent 1 → environmental agent 2 → negative
formulation of the four selections → Step 2 overview → outcomes and POs → **one determinant matrix
per PO** → **one CO per PO** in matrix form → PRECEDE-PROCEED updated for focus → four Step-3 method
slides → AI-use declaration → references → closing.

Three formats the marks hang on:

- **The problem statement is one sentence carrying population + behaviour + place + time + condition:**
  "18–29 year old Lebanese male drivers who resort to excessive speeding in Mount Lebanon during the
  summer on Friday evenings". Tables establish the scale; the sentence is what everything downstream
  hangs from.
- **A separate determinant matrix per PO**, scored `Factor class | Determinant | Importance (+/++/+++)`
  `| Changeability (+/++/+++) | Evidence [refs]`. One combined matrix across all POs is not the shape.
- **Step 3 is a table**: `Change objective | Method | Parameter | Strategy | Reference` — the
  parameter column carries the conditions of use and is where marks are lost when it is empty.

**An AI-use slide is a required deliverable, not a courtesy** on a course with an AI policy: the
manual asks for a closing slide stating how AI was used in the assignment. Build one and leave the
content to the student.

Rules that make it read as a real presentation:

- **Every visual carries the argument.** The braking-distance chart is computed on the slide's own
  assumption line (1 s reaction, μ 0.7 dry / 0.4 wet); the map is the real corridor with the OSM
  credit; the model is drawn from the handbook's structure. No stock photos.
- **Build it on the `powerpoint` skill's fixed grid** (kicker/title/rule/body/footer at set y
  positions) so all slides share one rhythm, and render every slide before showing it — the layout
  defects that matter are invisible in the file outline.
- **Every number in the prose must come from the same computation the slide shows.** Computing the
  braking distances and then estimating the time saving by feel put a wrong figure ("40 seconds")
  into the draft next to a correct one; the real arithmetic is 6 km at 50 vs 60 km/h = 72 s saved,
  against +9 m of stopping distance. Compute both sides from one script and paste the output, and
  grep the draft for any figure that is not in that output before showing it.
- **Ship both files**: `.pptx` for the student to edit and record over, `.pdf` for a reviewer to read,
  both labelled as drafts wherever they leave the machine.
- **The gap stays explicit**: the local crash and speed figures are stated qualitatively until the
  student supplies them, and the spoken script/timing notes are still to be written — say so rather
  than implying the video deliverable is finished.

## Delivering the deck as a slide-by-slide script

When the example deck's flow is known, hand the student a **script mapped slide-for-slide to it**
(`BI_presentation_SCRIPT_aligned.md`) rather than a redesigned deck: each heading is the slide title,
each table is the slide's content, and `[bracket]` marks where their own material goes. That is
readable against the example in one pass, and it is what makes the 15-minute recording possible
without re-deciding structure.

State what changed and why in a closing table (`previous draft` vs `now` vs `reason`). The user has
already accepted one version of the draft by then, and an unannounced restructure reads as churn.

## Citation discipline

**Verify every reference against the document in hand, not against a similar paper you remember.**
The course folder holds Armitage & Conner (2000), *Social cognition models and health behaviour: A
structured review*, Psychology & Health 15(2), 173-189 — not the 2001 theory-of-planned-behaviour
meta-analysis. Read the title page of the PDF for year, venue and page range before writing the
reference list.

Cite what the lectures themselves cite (SARTRE 3, the AXA barometer, Rothman & Salovey 1997,
Kahneman & Tversky 1979) only after confirming the mention in the extracted lecture text.

## Writing it so it does not read as AI — the invigilator pass

The user's framing: coursework that reads as AI-written may not be accepted, so the agent both drafts
with them and **invigilates** the result. The invigilator role is the point — it is not a proofreading
pass and it is not "give me the finished text".

- **Never hand over finished prose to paste.** The submission carries their name and their academic
  risk; a clean essay the agent wrote is exactly the flagged artefact. Give structure, the argument
  skeleton, the source list, and a review of what they wrote. Say this in one line the first time it
  comes up rather than after they ask for a full draft.
- **Produce the natural cadence by dictation.** Outline in their own words, then speak each section
  and transcribe it (the local transcription path is in `references/lecture-transcription.md`). Spoken
  language carries the irregular rhythm that no amount of editing produces.
- **Review per section and return a verdict**, pass or rewrite, naming the exact sentences and why.
  A whole-document "looks fine" is useless to them.

What actually distinguishes human academic writing here, and what to check for:

- **Sentence-length variance.** Real academic prose swings from six words to thirty-five. Uniform
  18-22 word rhythm is the strongest single signal; check by eyeballing the first line of each
  paragraph.
- **Banned vocabulary:** delve, moreover (once per paper at most), furthermore in every paragraph,
  "it is important to note", "in today's rapidly evolving", "navigate the complexities", tapestry,
  underscores, pivotal, crucial, realm, landscape, seamless, fosters, "not only … but also",
  "plays a vital role".
- **No copula avoidance — the tell the word-lists miss.** Generated prose replaces plain `is` and `are`
  with `serves as`, `stands as`, `represents`, `functions as`, `features`, `boasts`, `marks a`. It is
  measurable: the frequency of `is`/`are` in academic writing fell more than 10 per cent in a single
  year with no prior trend, which makes it a fingerprint rather than a style preference. Write "X is a
  problem", not "X represents a problem". Count both sides: a document with almost no `is`/`are` and a
  scattering of `serves as` has been through a rewriting pass and still reads like it.
- **Clustering, not occurrence, is the signal.** One em dash, one triad, one strong adjective is
  human; three in a paragraph is machine. Judge density per paragraph, never per document, and never
  strip a construction that appears once.
- **No enforced triads.** Three-item lists everywhere read as generated; two items, or four, is human.
- **Concrete nouns with numbers.** "Counts on <street> rose 12 % between 2019 and 2023" cannot be
  flagged; "traffic congestion has increased significantly" is the sentence that gets flagged.
- **A position that is defended.** "I think this target is unrealistic because …" belongs in the
  portfolio and the AI reflection; graders reward it.
- **Admitted limits.** "The municipality published no counts for 2021, so I used the regional figure."
- **Paragraphs, not bullet prose.** Bullets only where the brief asks for a list (indicators,
  objectives).
- **No em dashes** — the user finds them irritating and they cluster in generated text; use commas,
  full stops or brackets.
- **No bolded thesis sentence opening every paragraph.** This is the loudest *structural* tell and it
  survives every vocabulary fix: a document with ~116 bold spans in 3,000 words has one bolded
  lead-in per paragraph, which is a shape nobody writes by hand. Bold belongs on table headers and
  on the four or five terms that genuinely matter, nothing else.
- **Academic typography, not deck branding.** Times or Cambria, black on white, justified body,
  numbered section headings. Navy display headings with amber accent rules, Helvetica throughout and
  coloured callout boxes read as a slide deck imported into a document — that is what the user
  means when they say the colour scheme gives it away. The branding belongs in the cheat-sheet books,
  not in work carrying their name.
- **British spelling throughout** (organisation, behaviour, analyse, programme) and APA 7 with page
  numbers on direct claims.

Where those tells come from, so they can be checked rather than taken on faith:
`Wikipedia:Signs of AI writing` (`en.wikipedia.org/wiki/Wikipedia:Signs_of_AI_writing`, raw wikitext
via `?action=raw`) is the community-maintained list and cites the corpus studies behind each item —
overused vocabulary by model era, copula avoidance, formulaic structures. For the structural half, the
anti-slop writing guides supply the "break formulaic structures" rule: binary contrasts ("Not X. Y."),
negative listings, dramatic fragmentation, self-posed rhetorical questions. Take the rule and test the
draft against it; do not reproduce their examples.

**Do not introduce deliberate typos.** "Humanising" is voice, specificity and reasoning, not damage;
seeded errors read worse to a marker and do nothing about the genericness that detectors react to.

**Do not tune a document to beat a detector, and say so once.** Editing for voice is legitimate;
engineering text specifically to evade detection on a course whose manual bans AI-generated content
is a different act, and it loads the risk onto the student rather than removing it. When asked for
that, give the honest route in one line — the structure, data, figures and citation map are done, so
what remains is retyping the four sections in their own words, which is the part that has to sound
like them anyway — and then keep helping with the legitimate work.

### Audit the tells by counting, and report before/after

Style complaints of the "this looks AI" kind are answered with measurements, not adjectives. Count
on the draft and on the rewrite, and put the numbers in front of the user:

```bash
n=$(wc -w < draft.md)
echo "em-dashes $(grep -o '—' draft.md | wc -l)  semicolons $(grep -o ';' draft.md | wc -l)  bold $(grep -o '\*\*' draft.md | wc -l)  is/are $(grep -oiE '\b(is|are)\b' draft.md | wc -l)  first-person $(grep -oE '\bI\b' draft.md | wc -l)  words $n"
```

A real pass moves em-dashes 45 → 0, bold spans 116 → 2 and semicolons 33 → 7 across ~3,000 words.
Those three counters catch most of it, because they measure the three habits that make prose read as
generated: the em-dash habit, the bolded topic sentence, and the semicolon-chained clause. Anything
still above roughly 1 em-dash per 1,000 words or 1 bold span per 100 words has not been rewritten,
only reworded.

### The tells that survive a vocabulary pass — rhetorical shape

Zero banned words, zero em dashes and two bold spans is still not enough, and a user who keeps saying
"it still reads AI" after a clean lexical audit is pointing at something the counters cannot see.
**Generated prose runs one rhetorical pattern in every paragraph: make a claim, add a self-aware
caveat, close on a short punchy line.** That is a strategy, not a style, and it survives any word
swap because it lives in the paragraph's shape. Count it separately:

```bash
# aphoristic closers: a very short sentence ending a paragraph
grep -oE '[A-Z][^.!?]{8,55}\.$' draft.md | awk 'NF<=7'
# corrective reversals: "X rather than Y", "not X, but Y"
grep -o 'rather than' draft.md | wc -l
# distributed humility
grep -cE 'I should (admit|be honest)|I want to be (straight|honest)' draft.md
```

Three rules, in the order they matter:

- **Delete the punchy closer.** A 3-8 word kicker at the end of a paragraph is the single loudest
  generated tell and it is always removable, because the preceding sentences already carried the
  claim. "A strategy that depends on that revenue is fragile. A kerb is not." → "A strategy that
  depends on that revenue is fragile in a way that a design change is not, because the kerb keeps
  working in the years when nobody is being fined." The longer version is duller and reads as a
  person. Watch for these specifically: "That is the whole argument for…", "Nothing else on the road
  works like that", "A subject gives you nothing to measure", "and the difference matters".
- **Cut corrective reversals to a handful.** `rather than` twenty times in 5,000 words is a tic; two
  or three in prose is natural. Rewrite most as a plain positive statement — "the plusses are reasoned
  rather than measured" → "the plusses are my reasoning and nobody measured them". Leave the ones
  inside table cells alone, where terseness is correct.
- **Do not distribute humility on a schedule.** Adding one admission of weakness per section, evenly
  spaced, is its own formula and a marker feels it immediately. One or two genuine ones, placed where
a  person would actually stop to think, do the work; four identical "I should admit here that…"
  openers is a robot performing modesty. Same for meta-signposting ("though I say more about the
  limits at the end of this section") — students do not narrate their own structure like a tour guide,
  so make it "The limits of the evidence are at the end of this section."

The honest ceiling to state when the user keeps pushing past this point: the prose can be sanded
indefinitely, but the thing that would make it unmistakably theirs is one paragraph containing a
specific that the agent could not have written — what actually happened, on which day, and what it
cost them. Say that once, then keep improving what can be improved rather than implying another pass
will close the gap.

### Documents that carry figures

When the user says the draft needs images, the answer is **figures generated from the real data**,
not stock imagery pulled from the web — a decorative photo in a graded transport paper reads worse
than no image, and a sourced chart is unarguable.

- **Plot the numbers that are already cited.** A crash series taken from the municipality's own
  table, a measured-speed-versus-limit bar chart, the model diagram drawn from the handbook's
  structure. Each one is a figure the marker can check against the source line in the caption.
- **Number in the caption, never inside the image.** A chart whose own matplotlib title says
  "Figure 2" keeps saying it after the document is reordered, and a chart titled "Figure 2" under a
  caption reading "Figure 1" is a defect a marker sees instantly. Strip titles from the images; put
  the number and the sentence in the markdown caption line.
- **A caption says what to notice, not what the figure is.** "Injury crashes in Leuven, 2016-2025.
  The line falls 13 per cent but rises again in 2019, 2021 and 2022, which is why the trend reads as
  a plateau" earns its space; "Figure 1: chart of crashes" does not.
- **Include the finding that complicates the argument.** Measured compliance turned out to be worst
  in the 30 km/h zone (50 per cent over) rather than on the 50 km/h arterial the paper was about. It
  went in, because it strengthens the case for design over enforcement and because a cherry-picked
  figure is the thing an experienced marker catches.
- **Render, then look at the page.** `pdftoppm -png -r 65 -f 1 -l 1 out.pdf` and inspect it: an
  embedded figure that collides with its caption or a table that clips a column both extract as
  valid text and only appear in the pixels.

### Drawing the conceptual diagram (the model figure)

When the user says a diagram "looks sloppy", the fault is almost never the content — it is that the
figure was invented rather than taken from the course's own visual language.

- **Get the reference out of the course materials before drawing anything.** The handbook's own model
  figure is usually sitting inside a course deck: `unzip -o -q <deck>.pptx -d /tmp/x` then
  `ls /tmp/x/ppt/media/` and inspect the candidates with vision. Reproduce *that* structure — phase
  bands, column order, which boxes feed which — because a marker compares against the handbook.
- **One palette, taken from the document.** Multi-hue pastel fills with colour-coded borders (mint,
  baby blue, pale yellow, pink, each with its own outline) is the amateur signature. Use the
  document's single accent colour for borders, arrows and the header band, plus two neutral greys for
  fills. Nothing else on the canvas.
- **Align on a grid.** Equal widths within a column, equal gaps between columns, one corner radius and
  one border weight throughout. Ragged box edges are what reads as "sloppy" even when every word is
  right.
- **Route converging arrows through one vertical bus.** Three boxes each drawn diagonally into two
  targets produces a tangle; a short horizontal stub from each into a shared vertical line, then two
  arrows out to the targets, is clean and reads faster.
- **Check arrow direction against the model's meaning, not its look.** A reversed arrow in a causal
  diagram is a factual error, not a cosmetic one — a genetics box drawn as receiving an arrow from
  health rather than feeding it will be marked wrong by anyone who knows PRECEDE-PROCEED.
- **Verify text fits by looking, never by extraction.** Overlapping labels and text spilling its box
  extract as perfectly valid text.
- **Legibility at print width is a sizing problem, not a font-size one.** A diagram drawn on a wide
  canvas with ~7 pt labels is ~3 pt once the image is scaled to the 150 mm text column, and the user
  reads that as sloppy even when every box is correct. Build the figure small — roughly 7.4 x 3.6 in
  at 300 dpi with 7-8 pt type — so the type is large *relative to the canvas*, and cut the label text
  to two or three short lines per box instead of shrinking the font to fit sentences. Preview it the
  way it will print: `convert fig.png -resize 1772x /tmp/print.png` is 150 mm at 300 dpi, and if the
  words are unreadable there, redesign rather than upscale.
- **Keep nothing in the image that the caption already says.** A footnote baked into the diagram
  duplicates the markdown caption underneath it and reads as a rendering mistake; the canvas carries
  boxes and arrows only.
- **Keep the generator script beside the figure** (e.g. `fig/build_model.py`) so a restyle is a re-run
  rather than a redraw, and so the next session can change the palette without reverse-engineering a
  PNG.

Two things to flag ahead of any AI concern, because they are worse: **an invented reference**, and a
**portfolio or AI reflection that does not match the work actually done**. Cross-check every citation
against the PDF in the course folder, and check the narrative against the draft and deck that exist.

## Draft shape that has worked

One markdown file per assignment in `study/assignments/`, structured as: status line (draft, nothing
submitted) → chosen topic and why → each required section as its own heading, with the brief's
wording as the sub-heading → a closing "what is still open" list → references. Tables for the
PRECEDE-PROCEED factors, the CO matrix, the stakeholder positions, CANVAS and STEEP; prose only
where the brief asks for argument.

Close every draft with the honest gaps: local data still to be sourced, figure still to be drawn,
portfolio to be written after the model is final.

### "Fix the structure like a real assignment" means a formal document, not another draft

When the user rejects a draft's shape, the deliverable changes genre: a submittable paper rather than
working notes. Build it with cover page (title, name, student number, course, deadline, word count),
a contents list, numbered sections that map one-to-one onto the brief's own parts, and appendices for
the material that would break the body — the PRECEDE-PROCEED figure, the full change-objective matrix
that the body deliberately narrows to four selected COs. Render it and check a table-bearing page by
eye before showing it: a determinant matrix that clips a column still extracts as valid text.

**Use `scripts/md2doc.py` for this rather than hand-rolling a builder** — it already produces the
cover from a front-matter block, the auto contents, the running header and the hanging-indent
references, and it is the same file every time, so a restyle is an edit rather than a rewrite. Expect
the next complaint to be about the artefact rather than the prose: colour scheme, typography, diagram
quality. That is not a separate problem, it is the same one — a document that looks typeset by a tool
reads as generated no matter how good the sentences are. Answer it with academic typography (Times or
Cambria, black on white, justified, numbered headings, ruled tables, no coloured callout boxes) and
with a diagram rebuilt from the course's own model figure.

Say plainly which fields are the student's to fill (name, student number, word count, citation slots)
and why the citation slots are not yours to invent — on a forbid-AI course the manual names
"generate references" explicitly, so a `[ref]` placeholder is the correct output, not a guess.

**Then resolve those placeholders at chapter granularity, which is honest and checkable.** Read the
opening page of each handbook chapter you were given (`head -40 "Chapter N.pdf.txt"`, looking for the
`CHAPTER N` banner and its subtitle) and cite the chapter that actually contains the material:
Step 1 and the determinant work sit in ch. 4, outcomes and change objectives in ch. 5, methods and
parameters in ch. 6. Writing `ch. 4` into an Evidence column is verifiable against the book the
student holds; a page number you did not read is an invention, and an empty `[ref]` leaves the
deliverable visibly unfinished. Re-read the chapter openers rather than trusting this mapping — the
edition the course ships decides which chapter is which.

### Assemble a review pack before asking him to read anything

When the ask is "collect them all, I will review, we submit later", the deliverable is one folder he
can open cold, not a status message pointing at a dozen files in four directories.

1. **Pick one canonical file per component and copy it in.** The drafts accumulate versions
   (`_DRAFT`, `_v3`, `_final`, `_human`); choosing the newest by mtime is how an older body ends up in
the pack. Confirm the choice by word count and by checking it contains the latest section structure,
   then copy rather than move so the working tree is untouched.
2. **Rename to the brief's own filename rule inside the pack.** STP wants
   `Name_STP-DL_2026-2027` and `Name_Reflection_AI_STP-DL_2026-2027`; BI wants first and last name in
   every file. A pack whose filenames ignore the rule moves the renaming work back onto him at the
   moment he is least willing to do it.
3. **Fill the placeholders that are facts** (name, student number, lecturer line) with a scripted
   replace across the copies, and leave every `[ref]` and every `[bracket]` that is an argument or an
experience exactly where it is.
4. **Ship the PDFs alongside the markdown**, and check page counts against the brief's limits
   (`pdfinfo`), because the limit is what decides whether a document can be submitted at all.
5. **Two index documents, both short.** `REVIEW.md`: the deadline table, one row per file with pages,
   words and what it is, the short list of things only he can supply, and an honest one-line verdict
   per draft. `REFERENCE_KEY.md`: every `[ref]` slot mapped to a named source plus full APA 7 entries,
   so the citation work becomes a copy-in job instead of a research job.

State in the pack that nothing has been uploaded. The pack is the confirmation artefact: it is what
lets him check the work without opening six files, and it is the difference between "drafts exist"
and "these are ready for your read".

### A complete IM document carries TWO models, not one

The Step 1 figure is the logic model of the **problem**: determinants feeding a behaviour feeding a
health outcome. A submission that stops there is missing the Step 2 figure, the logic model of
**change**, and its absence is the difference between a narrative draft and a full assignment.

Build the second one as a row-per-selection grid reading left to right: `determinant → change
objective → performance objective → outcome`, with the four rows converging on the goal box. It sits
at the end of Step 2, immediately after the CO selection, and it is the diagram that proves the four
selections form a chain rather than four unrelated choices. Two points worth stating in the prose
next to it, because both are marks: only **one** determinant appears per row (that is what "exactly
one CO per PO" means once drawn), and the behavioural and environmental streams converge only at the
outcome, which is a simplification worth admitting rather than hiding.

### Give Step 3 an evaluation layer the brief does not ask for

The brief stops at methods and strategies, and a strong submission adds the measurement section
anyway: one indicator per change objective, plus a table row per indicator carrying **where the data
comes from** and **who owns it**. Three things belong in that prose, and they are what separate it
from a generic "we will monitor progress" paragraph:

- **The displacement check.** Measure the streets that absorb diverted traffic as well as the ones
  treated. A corridor that gets safer because the traffic and the harm moved next door is not a
  success, and saying so unprompted reads as someone who understands the intervention.
- **The honest ceiling on the claim.** Without a control corridor a fall in crashes is equally
  consistent with the national trend continuing, so the four-year conclusion is "consistent with",
  never "caused by". Naming that limit costs nothing in marks and buys credibility.
- **The indicator that would otherwise be omitted** is the programme-level one, because it is the
  only one that can show the intervention failed while every component measure improved.

Adding a section the brief did not request is only safe when it is plainly additive and clearly
labelled as such ("the brief's step 3 stops one step short of requiring this"); silently expanding
scope reads as not having read the brief.

**Two more blocks belong in a submission-ready version, and both are the student's to complete.**
A **declaration page** between the conclusion and the references — originality statement, a note that
all figures are attributed, and the AI-use paragraph the manual requires, left `[bracketed]` because
only they can state it truthfully. And **numbered table captions**: `Table 1.`, `Table 2.` … in
reading order, each saying why the table earns its place rather than what it contains — "Table 10.
Methods and strategies. The parameters column carries the marks: a method listed without its
conditions of use is a technique, not a method" is the register; "Table of methods" is not. Number
them by hand and re-check the sequence after any insertion, since markdown gives you no
cross-references.

### The portfolio is a different genre from the paper — read its example too

That sectioned shape is right for the technical draft. **The portfolio next to it is not a report**:
the lecturer's example portfolio is a first-person account, four sections (introduction, then one per
IM step), roughly 2,250 words over four pages, and it narrates what the student actually did and
where it went badly — writing a formal letter to the head of the national police to obtain crash
data, then having to restructure when the data stopped at a given year. The marking rewards that
specificity.

An organised, accurate, impersonal reflection is the failure mode: it reads as a report about
the assignment rather than an account of doing it. When drafting one, write the argument and leave
the experience to the student — `[bracket]` every place that needs their own account of what they
tried, what blocked them and when, and say in the covering message that those are the passages an
examiner reads for honesty. Do not fill them with plausible-sounding student experience; that is
fabrication in a document carrying their name.

Read the example file in the `Assignment` folder before fixing the portfolio's shape, the same way
the deck is built from the example deck. One course's example does not transfer to another — check
whether the second written course ships one.
