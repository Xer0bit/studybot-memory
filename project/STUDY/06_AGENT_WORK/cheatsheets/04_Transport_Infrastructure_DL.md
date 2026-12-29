# Transport Infrastructure — Cheat Sheet Book

## T01 · Introduction to transport infrastructure and road classification
CORE: A road is correct only when its form expresses its function; classification keeps through, regional and access traffic apart.
- Legal speed regimes: motorway 120 km/h grade-separated; limited-access 120 km/h at-grade signals; outside built-up 90/70; inside 50/30.
- Numbering: E European connector, A motorway, N regional, R ring, B motorway access.
- Capacity uses intensity, capacity, PCE and I/C; below 0.8 means virtually no congestion.
- Design runs necessity analysis, pre-preliminary design, preliminary design, then design.
- The optimum minimises total cost, not build cost; a Steiner network is cheap but costly to use.
DEF: Access density — number of nodes where the user can access or leave the network, in space and time | Network density — connections or their length between nodes per unit surface, e.g. per km2 | I/C ratio — intensity divided by capacity, used as an indicator of traffic-flow quality
FORMULA: I/C = intensity / capacity
FORMULA: 2200 PCE/lane/h holds only under optimal conditions: 3.50 m lanes, undisturbed flow, good weather, daylight
Q: Which speed regimes apply to motorways, limited-access roads, and roads inside and outside the built-up area?
Q: Why is a Steiner network not automatically the optimal network?
TRAP: Assuming minimum construction cost yields the optimal network.

## T02 · Alignment design and design speed
CORE: Design speed is the master parameter: every geometric element follows from it and from the sight distance it demands.
- Four speeds: limit, design, operational and 85th-percentile; the limit lies below design speed.
- Three sight criteria: anticipation, road course, stopping; the last two are mandatory.
- Observation point: inner lane, eye height 1.20 m, 1.25 m from the left edge marking.
- Tangents bounded 2V or 4V < L < 20V; radii above 40,000 m replace a tangent.
- Curve speed ratios: 1-0.8 safe, 0.8-0.6 rather safe, 0.6-0.4 dangerous.
DEF: Design speed — the speed at which a road is designed, comfortable and safe everywhere, curves included | Clothoid — transition curve with R x L = A^2, giving a linear change of curvature | Stopping sight — sight length needed to stop before downstream stopped traffic
FORMULA: L = prt*V0/3.6 + (V0/3.6)^2/(2*g*(fi + p/100)), with g = 9.8 m/s2
FORMULA: Rmin = V0^2/(127*(n*fd + i/100)); clothoid required when R < 4000 m at 120 km/h
Q: What separates design speed, speed limit and 85th-percentile speed?
Q: Why is a clothoid only applied below a certain radius?
TRAP: Treating speed limit, design speed and 85th-percentile speed as interchangeable.

## T03 · Cross-section design
CORE: Every width traces back to a vehicle dimension, a design speed, a drainage need or a safety function.
- Design vehicle 2.55 m wide, 4.00 m high; 11.00 m long with a mono frame.
- Lane width 3.50 m at every design speed; truck vertical free space 5.7 m.
- Outward order: carriage lane, edge marking, buffer strip, emergency lane, outer edge.
- Embankment at 12.5% or less is drivable; 25% and above needs a guardrail.
- Superelevation drains water, absorbs centrifugal force, improves curve visibility; always toward the inner side.
DEF: Roadway — the paved carriage lanes plus longitudinal markings plus curve widening | Emergency lane — hard shoulder for course correction, escape and rescue, maintenance room and road-type recognition | Safety strip — buffer strip plus stop lane, or emergency lane plus stop lane
FORMULA: maximum superelevation 2.5% on main roads, up to 7% elsewhere; at least 2.5% for drainage
FORMULA: spatial slope = sqrt(i1^2 + i2^2), admissible between 2.5% and 9.0%
Q: What separates a buffer strip, an emergency lane and a safety strip?
Q: When does an embankment become an obstacle requiring a guardrail?
TRAP: Assuming superelevation slopes outward; in a curve it slopes to the inner side.

## T04 · Intersection design and discontinuities
CORE: Every junction choice removes, separates or slows a conflict point; ramp geometry keeps the remaining conflicts at tolerable speeds.
- Sight triangle 150 m main road, 50 m side road, reducible to 80 and 40 m.
- Elementary conflicts: crossing, convergence, divergence, built from right turn, through and left turn.
- Roundabout traffic has priority; mini 9-12.5 m one lane, large above 20 m multiple lanes.
- Cyclists can decide the typology; separated cycle paths outside the built-up area get no priority.
- Discontinuities: gore, gap, acceleration length, deceleration length and turbulence distance dimension them.
DEF: Conductor — channelisation without signals; central conductor (refuge island) or traffic controller (splitter island) | Gore — hatched channelising marking that marks a convergence or divergence point | Turbulence distance — length over which traffic is disturbed around a discontinuity
FORMULA: i = pce/2 + P when pedestrians crossing the main road exceed half the side-road cars, else i = pce
FORMULA: La = (0.75*V0^2 - Vb^2)/(254*(a/g - p/100)), a = 1.0 m/s2; Ld = (V0^2 - Va^2)/(254*(d/g + p/100))
Q: When are traffic lights desirable inside versus outside the built-up area?
Q: How does a central conductor differ from a median and from a traffic controller?
TRAP: Calling a central refuge island a median; a conductor is not a median.

## T05 · Safe infrastructure design
CORE: Because users inevitably err, safety is built into a self-explaining and forgiving environment rather than demanded from them.
- Clear zone 3.5 m single-lane regional, 7 m federal, 10 m motorway; widens with design speed.
- Three axioms: 6 seconds (100-300 m), field of view, perceptual logic.
- Effect comes only from dramatic redesign with landscaping; minor changes have no effect.
- Order: remove or relocate the object, then breakable support, only then a barrier.
- Curbs do not redirect on impact and add a second collision.
DEF: Self-explaining road — an environment that elicits safe behaviour by design, through a limited set of recognizable road categories | Psychological sight distance — depth of driving space the driver supposes to have completely registered | Frangible pole — a pole designed to collapse or break away on impact; slip-base or deformable
FORMULA: containment level N1 below 80 km/h; N2 normal, H1 or H2 higher, H4a very high from 80 km/h
Q: What is the priority order of measures for a danger zone?
Q: Why do minor changes in the road environment have no safety effect?
TRAP: Believing small cosmetic changes improve safety; only dramatic redesign works.

## T06 · Road capacity, I/C ratio and design principles of a new road
CORE: Capacity is 2200 PCE/lane/hour only under optimal conditions, and the I/C ratio judges the quality of flow.
- 2200 PCE/lane/hour needs 3.50 m lanes, undisturbed flow, good weather, daylight, no restrictions.
- Trucks over 12 m count as 2 PCE; light trucks 9-12 m count as 1.5.
- I/C below 0.8 means virtually no congestion; above 1 congestion is structural.
- Regional road: mostly regional traffic, 10% freight, or more than 500 vehicles/day.
- New-road study fixes direction, intensity, status, design speed, lanes, paths and parking.
DEF: Capacity — the maximum traffic volume a road can handle, expressed in PCE per hour | PCE — passenger car equivalent, the unit in which mixed traffic is expressed | Intensity — the number of vehicles passing a given road section per hour or per day
FORMULA: I/C = I / C; below 0.8 no congestion, approaching 1 congestion, above 1 structural
FORMULA: PCE factors: L > 12 m -> fpae = 2; 9 m < L < 12 m -> fpae = 1.5
Q: Under which conditions does the 2200 PCE/lane/hour figure hold?
TRAP: Quoting 2200 PCE/lane/hour as a universal capacity for any motorway lane.

## T07 · Road safety analysis (AVOC)
CORE: AVOC clusters crashes at one intersection or section, scores them 5-3-1, and loops hypotheses until a measure is found or none is.
- 5-3-1 scoring at victim level: 1 point light injury, 3 severe, 5 death; VRU victims (pedestrian, cyclist, moped) get points x1.7.
- Black spot: 5-3-1 score above 15 within 3 years; Flanders counted 258 such intersections in 2019-2021.
- Thresholds to start analysis: Dutch >= 10 crashes in 3-5 years or >= 5 similar; Flemish >= 3 crashes in 3 years.
- Six-step loop: collect/enrich data, process into maneuver diagrams, find coherent relations, set hypotheses, test them, define measures or end the study.
- Measures must fit road function, target only the crash cause, respect side effects and budget: infrastructural, sensibilization or enforcement.
DEF: AVOC — Aanpak van VerkeersOngevallenConcentraties, meso-level crash-cluster analysis | Black spot — a location scoring over 15 on the 5-3-1 scale within 3 years | Maneuver diagram — per-crash diagram built from victim accounts to compare crash types
FORMULA: score = 1L + 3H + 5D, VRU victims' points x1.7; black spot when score > 15 in 3 years
Q: Why are VRU victims weighted x1.7 in the 5-3-1 score, and what happens if a hypothesis cannot be confirmed?
TRAP: Scoring crashes instead of victims — the 5-3-1 method counts every victim in a crash, not the crash itself.

## T08 · Speed management
CORE: Four steps order the response to speed — safe limits, information, road engineering, enforcement — because higher speed raises both crash risk and injury severity.
- Speeding is a factor in 10-15% of all crashes and 30% of fatal crashes.
- Safe speed by conflict: 30 km/h cars vs unprotected users, 50 km/h intersection side impact, 70 km/h head-on, >=100 km/h no head-on/side conflict possible.
- Step order: set appropriate limits, inform drivers, engineer the road to self-explaining principles, enforce by police as the non-structural backstop.
- Gate construction cut speed 1.1-4 km/h near the gate, sustained -4 km/h and an estimated -23% fatalities after 5 days.
- Transversal rumble strips before a curve cut speed 3.5-4 km/h, sustained similarly, an estimated -16% fatalities.
DEF: Dynamic speed limit — a limit that adapts to real-time weather or traffic conditions | Relative validity — a simulator reproduces the direction/size of a real effect without matching it exactly (absolute validity) | Traffic calming — speed reduction via psychological (risk perception) or physical (deflection) influence
FORMULA: contributing factor share: 10-15% of all crashes, 30% of fatal crashes
Q: Why is police enforcement called "not a structural solution," and which of the two case measures (gate vs TRS) cut speed more?
TRAP: Treating enforcement as a design fix rather than the time-and-place-limited backstop it is.

## T09 · Course organisation, learning outcomes and exam rules
CORE: Assessment is a 100% written closed book exam on the ANS platform, with a higher cut-off for the multiple-choice part.
- 108 self-study hours, including preparation for the written closed book exam.
- Multiple choice plus open-ended questions, taken online via the ANS exam platform.
- MCQ passing grade is not 15/30 but higher; the exact mark is in the study manual.
- Only the ANS simple calculator and ANS scratch paper; graphic calculators and AI prohibited.
- Online Q&A mid-to-late November via Blackboard Collaborate, recorded; submit questions in advance.
DEF: ANS platform — the online exam system, holding the only permitted calculator and the scratch paper | MCQ cut-off — the higher passing grade applied to the multiple-choice part, above 15/30
FORMULA: exam = written closed book, 100%, MCQ + open-ended; fail the MCQ threshold -> retake
Q: Which calculator may you use, and what happens if you miss the MCQ cut-off?
TRAP: Bringing a graphic calculator; only the integrated ANS simple calculator is allowed.

## NUMBERS TO QUOTE
- Standard motorway capacity: 2200 PCE/lane/hour
- I/C ratio for virtually no congestion: below 0.8
- Motorway speed regime: 120 km/h
- Speeds inside the built-up area: 50/30 km/h
- PCE factor for trucks longer than 12 m: 2
- PCE factor for light trucks 9-12 m: 1.5
- Design vehicle width and height: 2.55 m wide, 4.00 m high
- Lane width at every design speed: 3.50 m
- Vertical free space for a truck: 5.7 m
- Buffer strip minimum on motorways: 0.75 m
- Emergency lane width excluding marking: at least 3.75 m
- Curve widening applies from: R <= 300 m
- Maximum superelevation on main roads: 2.5%
- Clothoid required at 120 km/h: R < 4000 m
- Sight triangle at an intersection: 150 m main road, 50 m side road
- Mini roundabout radius: 9-12.5 m
- Clear zone on motorways: 10 m
- 6-seconds axiom distance: 100-300 m
- Deformable poles work up to: 80 km/h
- Self-study hours: 108
- Black spot threshold: 5-3-1 score over 15 in 3 years
- VRU victim weighting in 5-3-1 score: x1.7
- Flemish black-spot intersections 2019-2021: 258
- Speeding contributing factor: 10-15% of crashes, 30% of fatal crashes
- Safe speed by conflict: 30/50/70/>=100 km/h
- Gate construction sustained speed cut: up to 4 km/h, -23% fatalities
- TRS sustained speed cut: 3.5-4 km/h, -16% fatalities

## TOP TRAPS
- Assuming the cheapest construction (Steiner network) gives the optimal network.
- Using the speed limit as if it were the design speed of the alignment.
- Forgetting that superelevation slopes toward the inner side of a curve, never outward.
- Treating a central refuge island as a median.
- Expecting minor cosmetic roadside changes to improve safety.
- Quoting 2200 PCE/lane/hour without the optimal-conditions list.
- Mixing up access density (nodes) with network density (connections per area).
- Assuming a graphic calculator or AI tool is allowed in the ANS exam.
