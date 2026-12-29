#!/usr/bin/env python3
"""Figures for the Intervention Mapping deck: real physics, real map tiles, drawn model."""
import io, math, os, urllib.request
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt
from matplotlib.patches import FancyBboxPatch, FancyArrowPatch
from PIL import Image

OUT = "/home/xer0bit/Desktop/StudyBot/study/deck/fig"
os.makedirs(OUT, exist_ok=True)

NAVY = "#0F2A44"
INK = "#1B2430"
AMBER = "#E8A33D"
TEAL = "#2E7D7B"
GREY = "#8A94A0"
LIGHT = "#F2F4F7"

plt.rcParams.update({
    "font.family": "DejaVu Sans",
    "text.color": INK,
    "axes.edgecolor": GREY,
    "axes.labelcolor": INK,
    "xtick.color": INK,
    "ytick.color": INK,
})

# ---------------------------------------------------------------- stopping distance
G = 9.81


def stopping(v_kmh, mu, reaction=1.0):
    v = v_kmh / 3.6
    return v * reaction + v * v / (2 * mu * G)


speeds = [30, 50, 60]
dry = [stopping(v, 0.7) for v in speeds]
wet = [stopping(v, 0.4) for v in speeds]

fig, ax = plt.subplots(figsize=(8.2, 3.35), dpi=300)
x = range(len(speeds))
w = 0.34
b1 = ax.bar([i - w / 2 for i in x], dry, w, label="dry road (μ = 0.7)", color=NAVY)
b2 = ax.bar([i + w / 2 for i in x], wet, w, label="wet road (μ = 0.4)", color=AMBER)
for bars in (b1, b2):
    for r in bars:
        ax.annotate(f"{r.get_height():.1f} m", (r.get_x() + r.get_width() / 2, r.get_height()),
                    textcoords="offset points", xytext=(0, 4), ha="center", fontsize=8.5, fontweight="bold")
ax.set_xticks(list(x))
ax.set_xticklabels([f"{v} km/h" for v in speeds], fontsize=10)
ax.set_ylabel("metres to stop\n(1 s reaction)", fontsize=9)
ax.set_ylim(0, max(wet) * 1.22)
ax.legend(frameon=False, fontsize=9, loc="upper left")
for s in ("top", "right"):
    ax.spines[s].set_visible(False)
ax.grid(axis="y", color="#E3E6EA", linewidth=0.8)
ax.set_axisbelow(True)
# annotate the 50 -> 60 step
ax.annotate("", xy=(2 - w / 2, dry[2]), xytext=(1 - w / 2, dry[1]),
            arrowprops=dict(arrowstyle="<->", color=TEAL, lw=1.4))
ax.text(1.5 - w / 2, (dry[1] + dry[2]) / 2 + 3.5, f"+{dry[2]-dry[1]:.1f} m", color=TEAL,
        fontsize=10, fontweight="bold", ha="center")
fig.tight_layout()
fig.savefig(f"{OUT}/stopping.png", transparent=False, facecolor="white")
plt.close(fig)

# ---------------------------------------------------------------- the trade: time vs metres
dist_km = 6.0
t50 = dist_km / 50 * 3600
t60 = dist_km / 60 * 3600
fig, ax = plt.subplots(figsize=(7.2, 3.0), dpi=300)
ax.axis("off")
ax.text(0.02, 0.66, f"{t50-t60:.0f} seconds", fontsize=44, color=AMBER, fontweight="bold", va="center")
ax.text(0.02, 0.34, f"saved over {dist_km:.0f} km by driving 60 instead of 50 km/h",
        fontsize=12, color=INK, va="center")
ax.text(0.62, 0.66, f"+{dry[2]-dry[1]:.0f} metres", fontsize=44, color=NAVY, fontweight="bold", va="center")
ax.text(0.62, 0.34, "of extra stopping distance, dry road", fontsize=12, color=INK, va="center")
ax.plot([0.6, 0.6], [0.15, 0.85], color="#D8DDE3", lw=1)
fig.tight_layout()
fig.savefig(f"{OUT}/trade.png", facecolor="white")
plt.close(fig)


# ---------------------------------------------------------------- PRECEDE-PROCEED logic model
def box(ax, x, y, w, h, text, fill, edge, size=9.5, color=INK, weight="normal", align="center"):
    ax.add_patch(FancyBboxPatch((x, y), w, h, boxstyle="round,pad=0.012,rounding_size=0.02",
                                linewidth=1.1, facecolor=fill, edgecolor=edge))
    ax.text(x + w / 2, y + h / 2, text, ha="center", va="center", fontsize=size, color=color,
            fontweight=weight, wrap=True)


def arrow(ax, xy1, xy2):
    ax.add_patch(FancyArrowPatch(xy1, xy2, arrowstyle="-|>", mutation_scale=14, color=GREY, lw=1.3,
                                 shrinkA=2, shrinkB=2))


fig, ax = plt.subplots(figsize=(12.2, 5.6), dpi=300)
ax.set_xlim(0, 1); ax.set_ylim(0, 1); ax.axis("off")

ax.text(0.005, 0.965, "AT-RISK POPULATION", fontsize=9, color=NAVY, fontweight="bold")
ax.text(0.255, 0.965, "ENVIRONMENTAL AGENTS", fontsize=9, color=NAVY, fontweight="bold")
ax.text(0.505, 0.965, "DETERMINANTS", fontsize=9, color=NAVY, fontweight="bold")
ax.text(0.755, 0.965, "BEHAVIOUR", fontsize=9, color=NAVY, fontweight="bold")
ax.text(0.90, 0.965, "PROBLEM", fontsize=9, color=NAVY, fontweight="bold")

# behaviours
box(ax, 0.005, 0.70, 0.215, 0.20, "B1  drives above 50 km/h\non urban arterials\n\nB2  does not adapt speed\nto rain / dark / crowds",
    "#EAF0F7", NAVY, 9)
# environmental agents
box(ax, 0.255, 0.72, 0.215, 0.16, "E1  parents & partners\n(interpersonal)", "#FFF4E2", AMBER, 9)
box(ax, 0.255, 0.53, 0.215, 0.16, "E2  city road authority\n(organisational)", "#FFF4E2", AMBER, 9)
box(ax, 0.255, 0.34, 0.215, 0.16, "E3  police traffic unit\nE4  driving schools", "#FFF4E2", AMBER, 9)

# determinants
box(ax, 0.505, 0.58, 0.215, 0.30,
    "Predisposing\nknowledge · risk perception\nattitudes · self-efficacy\n\nReinforcing\nearly arrival · no crash\npeer approval\n\nEnabling\nlimiter · ISA · design",
    "#EDF6F5", TEAL, 8.6)
# behaviour / implementation
box(ax, 0.755, 0.62, 0.12, 0.26, "speed\ncompliance\non the\ncorridor", LIGHT, NAVY, 9)
# problem
box(ax, 0.895, 0.62, 0.10, 0.26, "crashes\n& injury\nseverity", "#F7E9E9", "#B4534F", 9)

arrow(ax, (0.222, 0.80), (0.503, 0.78))
arrow(ax, (0.222, 0.61), (0.503, 0.68))
arrow(ax, (0.472, 0.80), (0.503, 0.74))
arrow(ax, (0.472, 0.61), (0.503, 0.66))
arrow(ax, (0.722, 0.74), (0.753, 0.74))
arrow(ax, (0.877, 0.74), (0.893, 0.74))

ax.text(0.02, 0.24,
        "Read right to left: the problem is produced by behaviour; behaviour is produced by determinants;\n"
        "determinants are what the programme actually targets — and the environmental agents are part of the model,\n"
        "not background. Every arrow is a Step 2 performance objective; every determinant is a Step 3 target.",
        fontsize=9.5, color="#4A5563", linespacing=1.5)
fig.tight_layout(pad=0.4)
fig.savefig(f"{OUT}/model.png", facecolor="white")
plt.close(fig)

# ---------------------------------------------------------------- map of the case location
def deg2num(lat, lon, z):
    n = 2 ** z
    x = int((lon + 180.0) / 360.0 * n)
    y = int((1.0 - math.asinh(math.tan(math.radians(lat))) / math.pi) / 2.0 * n)
    return x, y


def tile(lat, lon, z, nx=4, ny=3):
    x0, y0 = deg2num(lat, lon, z)
    x0 -= nx // 2
    y0 -= ny // 2
    imgs = []
    for j in range(ny):
        row = []
        for i in range(nx):
            url = f"https://tile.openstreetmap.org/{z}/{x0+i}/{y0+j}.png"
            req = urllib.request.Request(url, headers={"User-Agent": "StudyBot/1.0 (course assignment; university use)"})
            for attempt in range(3):
                try:
                    row.append(Image.open(io.BytesIO(urllib.request.urlopen(req, timeout=25).read())).convert("RGB"))
                    break
                except Exception as e:
                    if attempt == 2:
                        raise
        imgs.append(row)
    w, h = imgs[0][0].size
    canvas = Image.new("RGB", (w * nx, h * ny))
    for j in range(ny):
        for i in range(nx):
            canvas.paste(imgs[j][i], (i * w, j * h))
    return canvas


m = tile(50.8798, 4.7005, 15, nx=4, ny=3)
m.save(f"{OUT}/map_leuven.png")
print("figures:", sorted(os.listdir(OUT)), "| map", m.size)
