# Introduction to transport infrastructure and road classification

Source: knowledge/courses/transport-infrastructure-dl/text/Lecture 1_Intro to TI and Road Classification.pdf.txt

> The road should be appropriate for all types of road users.

## Summary

Lecture 1 builds the course vocabulary: who uses the road, how networks are structured, how roads are classified (legally, by number, functionally), how capacity is quantified, and the four-step procedure for designing a new road. The argument is that a road is only correct when its form expresses its function — the classification hierarchy keeps through, regional and access traffic apart.

## Key ideas

- Road users split into VRUs (pedestrians, cyclists, moped riders, motorcyclists) and motorised non-VRUs (car occupants, bus and truck drivers, special vehicles such as agricultural or construction vehicles); the space provided must suit all of them.
- The space a user needs is set by the nature of traffic — lane or path width, road surface, alignment, curve radius, tangent length, speed, slopes — and by user behaviour.
- Network characteristics: nodes, connection nodes and connections; access density, network density, and hierarchy (layers for long high-speed trips, short low-speed trips, and the connections between them).
- Optimal networks trade manager costs against user costs. A Steiner network for 1000 points gives minimal building costs but high user costs; the optimum is the minimum of the total-cost curve, not of either component.
- Open network structures leave end points unconnected and suit transport directed at one central point (relatively high speeds); closed structures connect end points and suit multiple centres (lower speeds).
- Legal classification fixes the speed regime: motorway 120 km/h with grade-separated junctions; limited-access road 120 km/h with at-grade signalised intersections; outside the built-up area 90/70 km/h; inside 50/30 km/h.
- Numbering: E (European connector), A (motorways), N (regional and provincial), R (ring roads), B (access roads to motorways), plus unnumbered roads.
- Two orthogonal functional axes organise the hierarchy: access control versus mobility, and the hierarchy of movement. Buchanan (1963) shows that a system of direct connections to the centres produces through traffic in city centres; ring roads and, further, a tangential structure avoid it.
- Capacity is described by intensity, capacity, PCE and the I/C ratio. An I/C ratio below 0.8 means virtually no congestion; above 1 congestion is structural.
- Design proceeds in four steps: necessity analysis, pre-preliminary design, preliminary design, design.

Gaps: diagram-only slides on optimal network shapes, functional-classification matrices, the Buchanan network diagrams, motorway lane types and the multimodality map were not readable as text.

## Definitions

- **Access density:** number of nodes where the user can access or leave the network, in space and time.
- **Network density:** number of connections (or their length) between nodes per unit surface, e.g. per km².
- **Intensity:** the number of vehicles that pass a given road section per hour or per day.
- **Capacity:** the maximum traffic volume a road can handle.
- **PCE:** passenger car equivalent, the unit in which mixed traffic is expressed so that trucks are counted in car units.
- **I/C ratio:** intensity divided by capacity, used as an indicator of traffic-flow quality.
- **Pre-preliminary design:** the stage in which several possible routes are recorded and evaluated against existing documents, maps and plans.

## Formulas and rules

- Standard motorway capacity: 2200 PCE/lane/hour, valid only under "optimal conditions": undisturbed flow, working-day commuters, design per the guidelines, lane width 3.50 m, no disturbance in the vertical alignment, no upstream or downstream restriction, good weather, good road surface, daylight, no traffic-management measures other than signalling.
- PCE factors: trucks L > 12 m → fpae = 2; light trucks 9 m < L < 12 m → fpae = 1.5.
- I/C interpretation: well below 1 → no jam expected; below 0.8 → virtually no congestion; approaching 1 → congestion under unfavourable conditions; above 1 → structural congestion.
- Regional road criterion: mostly regional traffic and/or 10% freight traffic, or more than 500 vehicles/day.
- Decision and advisory levels: European main road (Europe decides, Flanders advises), Flemish main road (Flanders / transport region), regional road (Flanders / transport region), interlocal road (transport region / municipality), local collector and local access road (municipality / transport region).
- Necessity analysis outputs: direction of the new road, assumed intensity and nature of traffic, status and associated design speed, number of lanes, cycle path, footpath, parking.
- Preliminary-design guidelines: VWI (Guideline for Road Infrastructure, European motorways section), Guideline for Safe Roads and Intersections, ROA for motorways, RONA for non-motorways.
- Final design package: ground plan, longitudinal profile, cross-sections at regular intervals, groundwork, expropriation plan.

## Connects to

- [[lecture-2-alignment-design-and-design-speed]] - design speed, fixed here as an output of the necessity analysis, is the master parameter of alignment design.
- [[lecture-3-cross-section-design]] - the number of lanes and the lane width decided here are dimensioned there.
- [[road-capacity-i-c-ratio-and-design-principles-of-a-new-road]] - a narrower treatment of the same capacity quantities and design stages.
- [[lecture-4-intersection-design-and-discontinuities]] - junction type is chosen from exactly this road-category hierarchy.

## Review

- Why is a Steiner network not automatically the optimal network?
- Which speed regimes belong to motorways, limited-access roads, and roads inside and outside the built-up area?
- Under which conditions does the 2200 PCE/lane/hour figure hold?
- What distinguishes access density from network density?
- Which four design steps precede construction, and what is produced in each?
