# Alignment design and design speed

Source: knowledge/courses/transport-infrastructure-dl/text/Lecture 2_Alignment Design & Design Speed.pdf.txt

> Design speed is the speed at which a road is designed, i.e., a car can drive comfortably and safely at that speed everywhere (including curves).

## Summary

Lecture 2 derives road geometry from one parameter — design speed — and checks it against three sight requirements plus horizontal and vertical curve criteria. Every geometric element follows from the design speed and from the sight distance that speed demands.

## Key ideas

- The road axis is a spatial curve split into a horizontal and a vertical plane; design speed is the master parameter, with technical, optical and safety requirements added.
- Four speeds must not be confused: speed limit, design speed, operational speed and 85th-percentile speed. The limit lies below the design speed; the design speed reflects the speed most drivers choose.
- Three sight criteria: anticipation (view of elements informative for the driving task), road course sight (continuous view of the alignment) and stopping sight (downstream stopped traffic). The latter two are mandatory; anticipation sight is what good design adds.
- Observation point: inner lane, eye height 1.20 m, lane width 3.50 m — 1.25 m from the left edge marking in a left turn, 2.25 m from the right edge marking in a right-hand bend.
- Long tangents are monotonous and exhausting: radii above 40,000 m replace them, and straight length is bounded below by 2 or 4 × design speed and above by 20 × design speed.
- Successive curves must not demand too large a speed change: a ratio of 1–0.8 is safe, 0.8–0.6 rather safe, 0.6–0.4 dangerous.
- Transition curves (clothoids) smooth the build-up of centrifugal acceleration, host the superelevation change, give an even change of curvature and apply lane widening gradually; they are required when R < 4000 m at 120 km/h (2700 at 100, 2000 at 90, 800 at 70, 300 at 50).
- Vertical alignment: slopes are limited by traffic class, about 3% is common on major roads and 4–5% only over short lengths; without superelevation at least 1% is needed for drainage. Crest and sag curves are circular, their radii must not be too small, and no horizontal trajectory change should coincide with a crest.
- Combinations to avoid: tangent + tangent, and tangent + crest/sag on a straight road. Curve-on-curve is usable; crest and sag may follow directly.

Gaps: diagram-only slides on minimum curve length (crest, sag, tunnels) and on the composition of curves were not readable as text.

## Definitions

- **Design speed:** the speed at which a road is designed, i.e. a speed at which a car can drive comfortably and safely everywhere, curves included.
- **Sight length (sight distance):** distance between the observation point (driver's eye) and the viewpoint (the point looked at).
- **Stopping sight:** sight length needed to stop before downstream stopped traffic.
- **Clothoid:** transition curve with R × L = A², giving a linear change of curvature.

## Formulas and rules

- Stopping sight: L = prt·V0/3.6 + (V0/3.6)²/(2g(fi + p/100)), with g = 9.8 m/s², p negative on descent and positive on ascent.
- Normative sight lengths at 120/100/90/70/50 km/h (m): anticipation 335/265/230/165/110, road course 165/135/120/80/40, stopping 260/170/135/80/40, with fi = 0.32/0.36/0.38/0.44/0.48.
- Grade effect at 120 km/h: 293 m on a steep descent, 260 m level, 236 m on a steep ascent.
- Tight curves take the sight length of the lower speed after the curve (120 → 70 needs 350 m, 100 → 70 225 m, 70 → 50 115 m); lane termination 345/250/210/140/90 m.
- Minimum radius from sight: Rmin = Lz²/(2(√(dz+dw) + √(dz+dc))²) with dz = 1.05, dw = 1.25, dc = 2.30 m → 3050/1300/850/290/80 m.
- Tangents: 2V or 4V < L < 20V; minima 480/400/360/280/200 m between same-direction curves and 240/200/180/140/100 m between opposite-direction curves, maxima 2400/2000/1800/1400/1000 m; minimum circular curve length 100/85/75/60/40 m.
- Motorway radii: 40,000 m to replace a tangent, 4000 m with counter superelevation, 1500 m at 2.5% superelevation, 3000 m for right-turning curves at interchanges.
- Non-motorways: Rmin = v²/(g(fs+i)) = V0²/(127(n·fd + i/100)), fd = 0.10/0.12/0.13/0.16/0.18, n = 0.50–1.00; at i = −2.5% this gives 4000/2700/2000/800/300 m, at i = 5% 750/480/350/180/85 m.
- Clothoid: A ≥ R1/3 (sight) and A ≤ R1 (upper limit); Amin 270/205/175/95/60 m.
- Vertical curves: crest Lmin = AS²/(200(√h1+√h2)²), sag Lmin = AS²/(120+3.5S), each inverted to 2S − (denominator)/A when S > L. Appearance: V < 60 km/h or A < 2% → 60 m, else 2V; comfort (sag only) Lmin = AV²/395.
- Crest radii 11400/7600/6000/2700/700 m; sag 22800/15200/12000/5400/1400 m desired, 5700/3800/3000/1350/350 m minimum.
- Slopes: 3% over 1300 m at 120–90 km/h, 4% over 700 m at 70–50; bridges and tunnels 5%/500, 6%/350, 7%/250 m; intersections limit approaching slopes to 4%.

## Connects to

- [[lecture-1-intro-to-transport-infrastructure-and-road-classification]] - supplies the road category and status that fix the design speed.
- [[lecture-3-cross-section-design]] - curve widening and superelevation transitions are the cross-sectional counterpart.
- [[lecture-4-intersection-design-and-discontinuities]] - ramp and merging sight distances reappear as discontinuity geometry.
- [[lecture-5-safe-infrastructure-design]] - psychological sight distance explains why geometrically sufficient sight can still be perceptually poor.

## Review

- What separates design speed, speed limit and 85th-percentile speed?
- Which three sight criteria exist, and which are mandatory?
- Why is a clothoid only applied below a certain radius?
