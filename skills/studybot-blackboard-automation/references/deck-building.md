# Building the assignment presentation

The Behavioural Interventions assignment is 55% a recorded presentation, so the deck is the
highest-value artefact after the model itself.

## Toolchain

- `python-pptx` + `matplotlib` live in `~/.hermes/cache/scratch/pdfvenv`:
  `python3 -m venv pdfvenv && ./pdfvenv/bin/pip install reportlab pypdf python-pptx matplotlib`.
  Scratch venvs are pruned when idle — recreate rather than debug a missing interpreter.
- LibreOffice (`soffice --headless --convert-to pdf`) + `pdftoppm` is the only way to see what the
  deck really looks like. There is no pure-Python renderer.

## Layout by numbers, not by eye

- 13.333 × 7.5 in (16:9). One left margin (0.62), kicker at 0.42, title at 0.70, hairline rule at
  1.58, body from 1.86, footer at 7.06. Same header function on every slide, one accent colour bar
  on the rule, slide number bottom-right.
- Titles longer than ~55 characters wrap onto the rule and collide with it. Shorten the title; never
  nudge the rule, or the grid stops being a grid.
- Body copy 10–11 pt, table cells 9–10 pt, captions 8 pt. Big numbers are set as pptx text boxes
  (40 pt), not as images.

## Images: generated from real data, never stock guesswork

- A braking-distance chart computed on the slide (1 s reaction, μ 0.7 dry / 0.4 wet, g = 9.81)
  carries the argument: 27.9 m at 50 km/h dry, 36.9 m at 60, 52.1 m at 60 on a wet road.
- Maps: `tile.openstreetmap.org/{z}/{x}/{y}.png` works and requires
  `© OpenStreetMap contributors (ODbL)` on the slide. Stitch a 4×3 grid around the case location.
- `commons.wikimedia.org`'s API is refused from this host (connection reset); `upload.wikimedia.org`
  and `images.unsplash.com` do answer. Without a working licence search there is no way to verify a
  photo's licence or content, which is a reason to use self-generated figures — not a reason to
  guess at stock photos.
- Generate figures wide and short (~8 × 3.3 in). A tall figure forced into a text column either
  overflows the slide or gets scaled to illegibility, and text baked into a matplotlib canvas gets
  clipped at the axes edge.

## The verify loop (do not skip it)

```bash
~/.hermes/cache/scratch/pdfvenv/bin/python build_deck.py
soffice --headless --convert-to pdf --outdir render deck.pptx
pdftoppm -r 90 -png render/deck.pdf render/s
# then inspect each render/s-NN.png with vision
```

Defects that recur and must be checked by eye, because the outline JSON cannot show them:

1. an image sized past the slide edge (aspect ratio computed from the wrong dimension);
2. a chart wide enough to cover a neighbouring text column;
3. a two-line title overlapping the rule;
4. tables three-quarters empty — python-pptx row heights are manual, so derive them from content
   and anchor cells `MIDDLE`;
5. a duplicated caption: the figure already carries explanatory text and the slide adds it again.

A contact sheet (all slides tiled into one PNG) is a fast final pass; then inspect individually any
slide that looks tight.

## Structure that fits 15 minutes

~14 slides, one idea each: title · the three IM steps as one chain · problem with the computed
chart · population and setting · planning group · PRECEDE-PROCEED figure full width · selection of
behaviours and agents · performance objectives · determinant matrix · one change objective per PO ·
two method/strategy slides with parameters · evaluation (including the displacement check) · close
with what would falsify the claim.

Send the reviewer a PDF for reading and the `.pptx` separately for editing — one attachment per
message — and label both as test copies.
