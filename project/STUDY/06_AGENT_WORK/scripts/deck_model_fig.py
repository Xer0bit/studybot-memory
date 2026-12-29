#!/usr/bin/env python3
"""Rebuild the PRECEDE-PROCEED logic-model figure as a clean left-to-right chain (no crossing arrows)."""
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt
from matplotlib.patches import FancyBboxPatch, FancyArrowPatch

OUT = "/home/xer0bit/Desktop/StudyBot/study/deck/fig/model.png"
NAVY, INK, AMBER, TEAL = "#0F2A44", "#1B2430", "#E8A33D", "#2E7D7B"
GREY, LIGHT = "#8A94A0", "#F2F4F7"

plt.rcParams.update({"font.family": "DejaVu Sans", "text.color": INK})


def box(ax, x, y, w, h, text, fill, edge, size=9.5, weight="normal"):
    ax.add_patch(FancyBboxPatch((x, y), w, h, boxstyle="round,pad=0.010,rounding_size=0.018",
                                linewidth=1.1, facecolor=fill, edgecolor=edge))
    ax.text(x + w / 2, y + h / 2, text, ha="center", va="center", fontsize=size,
            fontweight=weight, linespacing=1.45)


def label(ax, x, y, text):
    ax.text(x, y, text, fontsize=8.6, color=NAVY, fontweight="bold")


def arrow(ax, xy1, xy2, color=GREY):
    ax.add_patch(FancyArrowPatch(xy1, xy2, arrowstyle="-|>", mutation_scale=15, color=color, lw=1.4,
                                 shrinkA=1, shrinkB=1))


fig, ax = plt.subplots(figsize=(12.2, 5.2), dpi=300)
ax.set_xlim(0, 1); ax.set_ylim(0, 1); ax.axis("off")

# --- what the programme can change
label(ax, 0.015, 0.94, "WHAT THE PROGRAMME TARGETS")
box(ax, 0.015, 0.44, 0.235, 0.44,
    "DETERMINANTS\n\nPredisposing\nknowledge · risk perception\nattitudes · self-efficacy\n\n"
    "Reinforcing\nearly arrival · no crash yet\npeer approval\n\nEnabling\nlimiter · ISA · road design",
    "#EDF6F5", TEAL, 8.8)

# --- two populations that carry those determinants
label(ax, 0.30, 0.94, "WHO CARRIES THEM")
box(ax, 0.30, 0.66, 0.215, 0.22,
    "At-risk population\n\nB1  drives above 50 km/h\nB2  no speed adaptation\nto rain · dark · crowds",
    "#EAF0F7", NAVY, 8.8)
box(ax, 0.30, 0.22, 0.215, 0.34,
    "Environmental agents\n\nE1  parents & partners\nE2  city road authority\nE3  police traffic unit\nE4  driving schools",
    "#FFF4E2", AMBER, 8.8)

# --- behaviour
label(ax, 0.555, 0.94, "WHAT PEOPLE DO")
box(ax, 0.555, 0.36, 0.13, 0.50,
    "SPEED\n\non the\nselected\nurban\narterials",
    LIGHT, NAVY, 10)

# --- health problem
label(ax, 0.715, 0.94, "WHAT IT PRODUCES")
box(ax, 0.715, 0.36, 0.135, 0.50,
    "Crashes\n\nmore\nfrequent,\nmore\nsevere",
    "#F7E9E9", "#B4534F", 10)

# --- quality of life
label(ax, 0.88, 0.94, "WHY IT MATTERS")
box(ax, 0.88, 0.36, 0.115, 0.50,
    "Quality\nof life\n\nfear · noise\nair · access\nfor those\nnot driving",
    LIGHT, GREY, 9)

arrow(ax, (0.252, 0.66), (0.298, 0.66))
arrow(ax, (0.252, 0.44), (0.298, 0.44))
arrow(ax, (0.517, 0.66), (0.553, 0.63))
arrow(ax, (0.517, 0.44), (0.553, 0.47))
arrow(ax, (0.687, 0.61), (0.713, 0.61))
arrow(ax, (0.852, 0.61), (0.878, 0.61))

ax.text(0.015, 0.12,
        "Step 1 of Intervention Mapping. The programme cannot change the crash problem directly: it changes\n"
        "determinants, in two populations, and the behaviour follows. Each arrow is a performance objective\n"
        "in Step 2; each determinant is the target of one method in Step 3.",
        fontsize=9.2, color="#4A5563", linespacing=1.5)
fig.tight_layout(pad=0.3)
fig.savefig(OUT, facecolor="white")
print("saved", OUT)
