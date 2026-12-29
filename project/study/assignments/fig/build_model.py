#!/usr/bin/env python3
"""PRECEDE-PROCEED model, rebuilt to the structure of the course handbook (Figure 4.2).

Restrained academic palette, single arrow style, boxes aligned on a grid.
"""
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt
from matplotlib.patches import FancyBboxPatch, FancyArrowPatch, Rectangle

NAVY = "#16324f"
INK = "#1a1a1a"
FILL_A = "#eef2f6"   # determinants
FILL_B = "#dfe7ef"   # behaviour / environment
FILL_C = "#f7f8fa"   # outcomes
BAND = "#16324f"

plt.rcParams.update({
    "font.family": "DejaVu Sans",
    "font.size": 8.2,
    "axes.linewidth": 0,
})

fig, ax = plt.subplots(figsize=(10.4, 5.4), dpi=300)
ax.set_xlim(0, 104)
ax.set_ylim(0, 54)
ax.axis("off")


def box(x, y, w, h, text, fill, bold=False, fs=8.0, border=NAVY, lw=1.0, radius=1.2):
    p = FancyBboxPatch((x, y), w, h, boxstyle=f"round,pad=0,rounding_size={radius}",
                       linewidth=lw, edgecolor=border, facecolor=fill, zorder=2)
    ax.add_patch(p)
    ax.text(x + w / 2, y + h / 2, text, ha="center", va="center",
            fontsize=fs, color=INK, zorder=3,
            fontweight="bold" if bold else "normal", linespacing=1.5)
    return (x, y, w, h)


def arrow(x1, y1, x2, y2, lw=1.3):
    a = FancyArrowPatch((x1, y1), (x2, y2), arrowstyle="-|>", mutation_scale=11,
                        linewidth=lw, color=NAVY, zorder=1,
                        shrinkA=0, shrinkB=0)
    ax.add_patch(a)


# ---- phase band across the top -------------------------------------------
phases = [
    ("PHASE 5", "Administrative\nand policy\nassessment", 0.5, 20),
    ("PHASE 4", "Educational and\necological\nassessment", 21.5, 27),
    ("PHASE 3", "Behavioural and\nenvironmental\nassessment", 49.5, 21),
    ("PHASE 2", "Epidemiological\nassessment", 71.5, 16),
    ("PHASE 1", "Social\nassessment", 88.5, 15),
]
for name, desc, x, w in phases:
    ax.add_patch(Rectangle((x, 47.6), w, 6.2, facecolor=BAND, edgecolor=BAND, zorder=2))
    ax.text(x + w / 2, 51.9, name, ha="center", va="center", fontsize=7.2,
            color="white", fontweight="bold", zorder=3)
    ax.text(x + w / 2, 49.4, desc, ha="center", va="center", fontsize=6.0,
            color="#c9d6e3", zorder=3, linespacing=1.25)

# ---- determinants column --------------------------------------------------
ax.text(9.5, 44.6, "DETERMINANTS", ha="center", va="center", fontsize=7.8,
        color=NAVY, fontweight="bold")
box(1.0, 36.0, 17.0, 7.4, "Predisposing factors\nknowledge · attitudes\nrisk perception · self-efficacy",
    FILL_A, fs=6.9)
box(1.0, 26.4, 17.0, 7.4, "Reinforcing factors\npeer approval · no crash\non most trips",
    FILL_A, fs=6.9)
box(1.0, 16.8, 17.0, 7.4, "Enabling factors\nlimiter / ISA · signage\nroad design",
    FILL_A, fs=6.9)

# ---- behaviour and environment -------------------------------------------
ax.text(32.5, 44.6, "WHO CARRIES THEM", ha="center", va="center", fontsize=7.8,
        color=NAVY, fontweight="bold")
box(24.5, 33.0, 16.5, 10.6,
    "At-risk population\n\nB1  speed above 50 km/h\nB2  no adaptation\nto conditions", FILL_B, fs=6.9)
box(24.5, 17.2, 16.5, 10.6,
    "Environmental agents\n\nE1  parents and partners\nE2  road authority", FILL_B, fs=6.9)

# ---- behaviour / environment labels --------------------------------------
ax.text(48.0, 44.6, "WHAT PEOPLE DO", ha="center", va="center", fontsize=7.8,
        color=NAVY, fontweight="bold")
box(44.0, 33.0, 11.5, 10.6, "BEHAVIOUR\n\nspeed on\nurban arterials", FILL_B, fs=7.0)
box(44.0, 17.2, 11.5, 10.6, "ENVIRONMENT\n\nroad design\nenforcement", FILL_B, fs=7.0)

# ---- health ---------------------------------------------------------------
ax.text(66.5, 44.6, "WHAT IT PRODUCES", ha="center", va="center", fontsize=7.8,
        color=NAVY, fontweight="bold")
box(60.5, 24.6, 12.5, 13.0, "HEALTH\n\ncrashes\nmore frequent\nmore severe\n\ninjuries", FILL_C, fs=7.0)
box(60.5, 12.0, 12.5, 7.0, "Genetics", FILL_C, fs=6.9, lw=0.8)

# ---- quality of life ------------------------------------------------------
ax.text(90.0, 44.6, "WHY IT MATTERS", ha="center", va="center", fontsize=7.8,
        color=NAVY, fontweight="bold")
box(82.5, 22.0, 15.5, 16.2,
    "QUALITY OF LIFE\n\nfear of traffic\nnoise and air\naccess for those\nwho do not drive\n\nliveability",
    FILL_C, fs=6.9)

# ---- arrows ---------------------------------------------------------------
# determinants -> vertical bus -> the two population boxes (clean routing)
BUS_X = 21.6
for y in (39.7, 30.1, 20.5):
    ax.plot([18.2, BUS_X], [y, y], color=NAVY, lw=1.3, zorder=1, solid_capstyle="butt")
ax.plot([BUS_X, BUS_X], [20.5, 39.7], color=NAVY, lw=1.3, zorder=1, solid_capstyle="butt")
arrow(BUS_X, 38.3, 24.3, 38.3)
arrow(BUS_X, 22.5, 24.3, 22.5)

arrow(41.2, 38.3, 43.8, 38.3)
arrow(41.2, 22.5, 43.8, 22.5)
arrow(55.7, 38.3, 60.3, 33.5)
arrow(55.7, 22.5, 60.3, 27.5)
arrow(66.7, 19.2, 66.7, 24.4)          # genetics feeds health
arrow(73.2, 31.0, 82.3, 31.0)

# ---- footnote -------------------------------------------------------------
ax.text(1.0, 7.6,
        "Step 1 of Intervention Mapping. The programme cannot act on the crash problem directly: it acts on the\n"
        "determinants, in two populations, and the behaviour follows. Each arrow is a performance objective in Step 2;\n"
        "each determinant marked in bold is the target of one method in Step 3.",
        ha="left", va="top", fontsize=6.6, color="#4a5560", linespacing=1.7)

plt.tight_layout(pad=0.4)
fig.savefig("PRECEDE-PROCEED_model.png", bbox_inches="tight", facecolor="white")
print("saved PRECEDE-PROCEED_model.png")
