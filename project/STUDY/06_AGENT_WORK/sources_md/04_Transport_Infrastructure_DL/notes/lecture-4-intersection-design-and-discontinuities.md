# Intersection design and discontinuities

Source: knowledge/courses/transport-infrastructure-dl/text/Lecture 4_Intersection Design & Discontinuities.pdf.txt

> Intersections: most dangerous locations on public roads

## Summary

Lecture 4 covers junctions — at-grade intersections, roundabouts, signals, interchanges and ramp complexes — and the discontinuities where lanes converge, diverge or change in number. Every choice removes, separates or slows a conflict point, and ramp geometry keeps the remaining conflicts at tolerable speeds.

## Key ideas

- An intersection must be noticeable from a distance, keep a free sight triangle (150 m along the main road, 50 m along the side road, reducible to 80 and 40 m), be self-explaining, and match design speed with radii.
- At-grade movements give elementary conflicts — crossing, convergence, divergence — built from the right turn, through movement and left turn. They are removed by deleting movements, by signals, or by channelisation.
- Without signals, conductors raise efficiency at lower intensities: a central conductor (refuge island) separates flows and serves crossing pedestrians and bus stops, and is not a median; a traffic controller (splitter island) directs vehicular traffic by marking, elevation or both.
- A controller fits a limited driveway and large area, a signal a wide driveway and small area. Type choice follows AVOC (safety analysis, traffic-planning context, capacity, space) and ATC², seven steps from data collection to countermeasures.
- Cyclists can decide the typology. Two configurations are rejected: right-priority with a continuous cycle path (side-street cars yield to main-street cars but not to cyclists), and a two-way cycle path where D7 ends at the intersection so cyclists wrongly assume priority.
- Roundabouts: traffic on the roundabout has priority. Mini 9–12.5 m radius, one lane; compact 12.5–20 m, one lane, cyclists on the roundabout; large above 20 m, multiple lanes, cyclists separated. Radial layouts are safer and force speed reduction, tangential ones need more space and are more dangerous.
- Outside the built-up area separated cycle paths get no priority. Interchanges join two motorways: four-arm (through roads at 45–90°, direct or semi-direct connectors) and three-arm; incomplete configurations cause cut-through traffic, uncertainty and extra travel time.
- Connection complexes combine entry and exit lanes, ramps and an at-grade intersection: diamond, dog-bone, half-cloverleaf, diverging diamond (two signal phases, traffic crosses to the "wrong" side) and roundabout interchange.
- Discontinuities are convergences, divergences or lane-number changes, dimensioned with gore, gap, acceleration and deceleration length and turbulence distance.

Gaps: diagram-only slides on conflict-point drawings, the intersection-type matrix, roundabout dimension drawings, capacity graphs and the coin interchange were not readable as text.

## Definitions

- **Conductor:** channelisation without signals; central conductor (refuge island) or traffic controller (splitter island).
- **Gore:** channelising line, a hatched marking that marks a convergence or divergence point.
- **Turbulence distance:** length over which traffic is disturbed around a discontinuity.

## Formulas and rules

- Signal desirability: i = pce/2 + P when pedestrians crossing the main road exceed half the side-road cars, otherwise i = pce. Inside the built-up area i ≥ 120·e^(−800/I) makes signals desirable and i ≥ 100·e^(−800/I) over the four busiest hours means they are usually present; outside the area, 100 and 80.
- One-lane roundabout, inside/outside the built-up area: outer radius 16.00/18.00 m, inner 10.50/12.75 m, lane 5.50/5.25 m, entry radius 12 m (8 m without splitter island), exit 15 m (12 m without), entry width 4.00 m, exit 4.50 m, extra drivable segment 1.50 m.
- La = (0.75·V0² − Vb²)/(254(a/g − p/100)) with a = 1.0 m/s²; Ld = (V0² − Va²)/(254(d/g + p/100)) with d = 1.5 m/s² comfortable or 2.5 m/s² hard, g = 9.81 m/s².
- At 0% slope: 120 → 70 gives La 125 m, Ld1 245 m, Ld2 145 m; 120 → 50 gives La 215 m, Ld1 305 m, Ld2 185 m.
- Turbulence lengths at 120/100/90/70 km/h (m): upstream of an entrance ramp 150/130/110/90, downstream 750/600/550/450; at an exit ramp reversed.
- Entrance ramp: converging lane 250 m plus 100 m wedge at 120 km/h (200/190/150 m at 100/90/70), 2% ≤ tan α ≤ 3%. Exit ramp: diverging lane 150 m plus 100 m wedge; a double-lane exit adds a 150 m taper.
- Merging: L1 200 m and L2 100 m upstream of the gore end, tan α ≤ 3%. Splitting at 120 km/h: L1 = L2 = 200 m, 3% ≤ tan α ≤ 4%, falling to 175/150/120/100 m with angles up to 10% at 50 km/h.
- Weaving: symmetrical 2+1 into 3 lanes needs 500 m at 120–90 km/h and 400 m at 70; 3+2 into 5 lanes 700 m; asymmetrical 1+2 into 3 needs 700/585/525/400 m.
- Lane termination: 100 m of lane reduction plus a 50 m hatched area (55 m at 50 km/h). Lane addition: 100 m wedge (55 m at 50 km/h), always on the left on motorways.

## Connects to

- [[lecture-1-intro-to-transport-infrastructure-and-road-classification]] - road category decides which junction types are admissible.
- [[lecture-2-alignment-design-and-design-speed]] - ramp geometry inherits sight, curve and gradient limits.
- [[lecture-3-cross-section-design]] - lane widths and medians carry into ramps.
- [[lecture-5-safe-infrastructure-design]] - junctions are where self-explaining design meets conflict points.

## Review

- Which elementary movements generate which conflicts?
- How does a central conductor differ from a median and from a traffic controller?
- When are traffic lights desirable inside versus outside the built-up area?
- Which roundabout type fits a residential area, and which a regional road outside the built-up area?
