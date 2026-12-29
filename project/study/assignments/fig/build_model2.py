#!/usr/bin/env python3
"""PRECEDE-PROCEED logic model: compact enough to stay legible at 150 mm print width.

Short labels, large type relative to canvas, one navy palette, single arrow style,
no baked-in text that duplicates a document caption.
"""
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt
from matplotlib.patches import FancyBboxPatch, FancyArrowPatch, Rectangle

NAVY = "#16324f"
INK = "#1a1a1a"
F_A = "#e9eef4"
F_B = "#d3dee9"
F_C = "#f6f7f9"

plt.rcParams.update({"font.family": "DejaVu Sans"})

fig, ax = plt.subplots(figsize=(7.4, 3.55), dpi=300)
ax.set_xlim(0, 100)
ax.set_ylim(0, 48)
ax.axis("off")


def box(x, y, w, h, txt, fill, fs=7.6, bold=False, lw=0.9):
    ax.add_patch(FancyBboxPatch((x, y), w, h, boxstyle="round,pad=0,rounding_size=1.0",
                                linewidth=lw, edgecolor=NAVY, facecolor=fill, zorder=2))
    ax.text(x + w / 2, y + h / 2, txt, ha="center", va="center", fontsize=fs,
            color=INK, zorder=3, fontweight="bold" if bold else "normal", linespacing=1.45)


def arr(x1, y1, x2, y2):
    ax.add_patch(FancyArrowPatch((x1, y1), (x2, y2), arrowstyle="-|>", mutation_scale=9,
                                 linewidth=1.1, color=NAVY, zorder=1, shrinkA=0, shrinkB=0))


for label, x, w in [("5", 0.5, 18.5), ("4", 20.5, 26.0), ("3", 48.0, 20.0),
                    ("2", 69.5, 15.0), ("1", 86.0, 13.5)]:
    ax.add_patch(Rectangle((x, 43.4), w, 4.2, facecolor=NAVY, edgecolor=NAVY, zorder=2))
    ax.text(x + w / 2, 45.5, f"PHASE {label}", ha="center", va="center", fontsize=6.4,
            color="white", fontweight="bold", zorder=3)

for txt, x in [("DETERMINANTS", 9.8), ("POPULATIONS", 33.5), ("BEHAVIOUR", 58.0),
               ("HEALTH", 77.0), ("QUALITY OF LIFE", 92.8)]:
    ax.text(x, 41.0, txt, ha="center", va="center", fontsize=6.2, color=NAVY, fontweight="bold")

box(1.0, 30.0, 17.5, 7.6, "Predisposing\nknowledge · attitudes", F_A)
box(1.0, 20.6, 17.5, 7.6, "Reinforcing\npeers · no crash", F_A)
box(1.0, 11.2, 17.5, 7.6, "Enabling\nvehicle · design", F_A)

box(24.5, 28.2, 18.0, 9.4, "At-risk population\ndrivers 18–30", F_B, fs=7.4)
box(24.5, 9.4, 18.0, 9.4, "Environmental agents\nparents · authority", F_B, fs=7.4)

box(50.0, 28.2, 16.0, 9.4, "BEHAVIOUR\nspeeding", F_B, fs=7.6, bold=True)
box(50.0, 9.4, 16.0, 9.4, "ENVIRONMENT\nroad design", F_B, fs=7.6, bold=True)

box(70.5, 17.8, 13.0, 19.8, "HEALTH\n\ncrashes\ninjuries", F_C, fs=7.6, bold=True)
box(70.5, 9.4, 13.0, 5.6, "Genetics", F_C, fs=6.8, lw=0.7)

box(85.0, 12.6, 14.5, 25.0, "QUALITY\nOF LIFE\n\nfear\nnoise\naccess", F_C, fs=7.2, bold=True)

BUS = 21.6
for y in (33.8, 24.4, 15.0):
    ax.plot([18.7, BUS], [y, y], color=NAVY, lw=1.1, zorder=1)
ax.plot([BUS, BUS], [15.0, 33.8], color=NAVY, lw=1.1, zorder=1)
arr(BUS, 32.9, 24.3, 32.9)
arr(BUS, 14.1, 24.3, 14.1)

arr(42.7, 32.9, 49.8, 32.9)
arr(42.7, 14.1, 49.8, 14.1)
arr(66.2, 32.9, 70.3, 29.0)
arr(66.2, 14.1, 70.3, 22.0)
arr(77.0, 15.2, 77.0, 17.8)          # genetics feeds health (upward)
arr(83.7, 27.7, 86.3, 27.7)

plt.subplots_adjust(left=0.005, right=0.995, top=0.995, bottom=0.005)
fig.savefig("PRECEDE-PROCEED_model.png", bbox_inches="tight", facecolor="white", pad_inches=0.02)
print("saved")
