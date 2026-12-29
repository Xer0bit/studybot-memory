#!/usr/bin/env python3
"""Logic model of change (Intervention Mapping Step 2), for the Leuven speeding case.

Reads left to right: determinants -> change objectives -> performance objectives ->
behavioural and environmental outcomes -> health outcome. Same palette as the Step 1 model.
"""
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt
from matplotlib.patches import FancyBboxPatch, FancyArrowPatch, Rectangle

NAVY = "#16324f"
INK = "#1a1a1a"
F_DET = "#e9eef4"
F_CO = "#d3dee9"
F_PO = "#c3d2df"
F_OUT = "#f6f7f9"

plt.rcParams.update({"font.family": "DejaVu Sans"})

fig, ax = plt.subplots(figsize=(7.6, 4.15), dpi=300)
ax.set_xlim(0, 100)
ax.set_ylim(0, 56)
ax.axis("off")


def box(x, y, w, h, txt, fill, fs=7.0, bold=False, lw=0.85):
    ax.add_patch(FancyBboxPatch((x, y), w, h, boxstyle="round,pad=0,rounding_size=0.9",
                                linewidth=lw, edgecolor=NAVY, facecolor=fill, zorder=2))
    ax.text(x + w / 2, y + h / 2, txt, ha="center", va="center", fontsize=fs,
            color=INK, zorder=3, fontweight="bold" if bold else "normal", linespacing=1.4)


def arr(x1, y1, x2, y2):
    ax.add_patch(FancyArrowPatch((x1, y1), (x2, y2), arrowstyle="-|>", mutation_scale=8.5,
                                 linewidth=1.0, color=NAVY, zorder=1, shrinkA=0, shrinkB=0))


# column headers
for txt, x, w in [("DETERMINANT", 8.5, 16.5), ("CHANGE OBJECTIVE", 30.0, 21.0),
                  ("PERFORMANCE\nOBJECTIVE", 53.0, 18.0), ("OUTCOME", 74.0, 14.0),
                  ("GOAL", 91.0, 15.0)]:
    ax.add_patch(Rectangle((x - w / 2, 50.0), w, 5.0, facecolor=NAVY, edgecolor=NAVY, zorder=2))
    ax.text(x, 52.5, txt, ha="center", va="center", fontsize=5.9, color="white",
            fontweight="bold", zorder=3, linespacing=1.25)

rows = [
    # (determinant, CO, PO, outcome, y)
    ("Habit /\nautomaticity", "CO1  apply the limiter\nintention on entering",
     "PO1  drive at or below\n50 km/h", "BO1\nkeep to the limit", 38.5),
    ("Condition-specific\nrisk perception", "CO2  demonstrate adaptation\nto rain, darkness, children",
     "PO2  adapt speed to\nconditions", "BO2\nmatch speed to\nconditions", 27.0),
    ("Self-efficacy to\nraise the subject", "CO3  rehearse and use\nthe sentence",
     "PO3  parents comment and\ndecline to travel", "EO1\nintervene", 16.0),
    ("Belief that design\nis not their job", "CO4  include design in the\nworks programme",
     "PO4  authority designs and\npublishes speeds", "EO2\ndesign for speed", 5.0),
]

for det, co, po, out, y in rows:
    box(0.6, y - 0.2, 16.0, 8.6, det, F_DET, fs=6.3)
    box(19.5, y - 0.2, 21.5, 8.6, co, F_CO, fs=6.3)
    box(44.0, y - 0.2, 18.0, 8.6, po, F_PO, fs=6.3)
    box(66.5, y - 0.2, 15.0, 8.6, out, F_OUT, fs=6.3)
    arr(16.8, y + 4.1, 19.3, y + 4.1)
    arr(41.2, y + 4.1, 43.8, y + 4.1)
    arr(62.2, y + 4.1, 66.3, y + 4.1)

# outcomes converge into the health goal
ax.plot([81.7, 84.2], [42.5, 42.5], color=NAVY, lw=1.0, zorder=1)
ax.plot([81.7, 84.2], [20.3, 20.3], color=NAVY, lw=1.0, zorder=1)
ax.plot([84.2, 84.2], [20.3, 42.5], color=NAVY, lw=1.0, zorder=1)
arr(84.2, 31.4, 85.8, 31.4)

ax.add_patch(FancyBboxPatch((85.8, 24.0), 13.6, 15.0, boxstyle="round,pad=0,rounding_size=0.9",
                            linewidth=1.1, edgecolor=NAVY, facecolor="#ffffff", zorder=2))
ax.text(92.6, 31.5, "−30% injury\ncrashes\non the selected\narterials\nin four years",
        ha="center", va="center", fontsize=6.6, color=NAVY, fontweight="bold",
        zorder=3, linespacing=1.45)

plt.subplots_adjust(left=0.004, right=0.996, top=0.996, bottom=0.004)
fig.savefig("logic_model_of_change.png", bbox_inches="tight", facecolor="white", pad_inches=0.02)
print("saved logic_model_of_change.png")
