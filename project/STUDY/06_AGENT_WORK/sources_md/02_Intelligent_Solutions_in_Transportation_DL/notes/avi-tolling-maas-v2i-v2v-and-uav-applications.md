# AVI/tolling, MaaS, V2I, V2V and UAV applications in ITS

Source: knowledge/courses/intelligent-solutions-in-transportation-dl/text/IST_Les5.pptx.txt

> A vehicle passage becomes a charging record.

## Summary

Prof. Ansar Yasar's "Intelligent transport systems – How various technologies work" deck walks through five ITS technology families in turn: automatic vehicle identification (AVI) and road charging, Mobility as a Service (MaaS), vehicle-to-infrastructure (V2I), vehicle-to-vehicle (V2V), and UAVs in transportation. Each part ends on the same question pattern: what useful output does the technology produce, and what decision follows from it.

## Key ideas

### 1. AVI and road charging
- Three-step pipeline: **detect** (a vehicle is present) → **classify** (car, bus or truck) → **identify** (it carries this plate or tag).
- Number-plate reading: **capture** a clear image → **read** the plate characters → **match** the correct account. ANPR image capture happens at speed, and one passage typically triggers several checks.
- Electronic tag and roadside reader: the **TAG/OBU** carries the identifier, the **READER** exchanges data at the roadside, the **ACCOUNT** receives a validated passage.
- Charging models define what must be measured: **point charge** (did the vehicle pass this point?), **entry–exit charge** (where did it enter and leave?), **cordon charge** (did it cross the zone boundary?), **road-segment charge** (which chargeable roads did it use?).
- Three ways to collect tolling evidence: **ANPR** (evidence = observed points/zones; main uncertainty = plate visibility and matching), **Tag/DSRC** (best suited to regular users at toll points; main uncertainty = equipment and compatibility), **GNSS + mobile data** (evidence = distance and road segments; main uncertainty = correct road assignment). For GNSS-based charging: locate the vehicle → match the road → apply the tariff.
- A charge is reviewable when it records WHEN (correct time), WHERE (correct location), WHICH (identifier and vehicle class) and PAID? (account and payment status).
- Two current charging policies cited: the **London Congestion Charge** (£18 standard daily charge during published charging hours) and the **Flanders truck charge** (CO₂ emissions surcharge, in force since 1 July 2026).
- **European Electronic Toll Service (EETS):** the user chooses a participating provider; the EETS provider manages the account and settlement; the toll charger applies the local charging scheme.
- A worked discussion case: plates "AB12 CDE" vs "AB12 GDE" differ by one character and point to a different account — the deck asks whether a penalty should be issued automatically, or whether the image, confidence, time, location and payment record should be reviewed first.

### 2. Mobility as a Service (MaaS)
- A complete journey can cross several services in one trip: home → walking → public transport → a shared vehicle → destination.
- The MaaS service loop: **plan** a feasible route → **book** an available service → **pay** with a valid ticket → **adapt**, i.e. get help after disruption.
- Four degrees of integration: (1) information — several modes in one planner; (2) transactions — booking and payment; (3) service offer — bundles or consolidated accounts; (4) public goals — incentives aligned with mobility policy.
- MaaS requires agreements between actors around a platform: **operators** supply transport and availability, the **authority** sets public goals and access rules, the **traveller** brings needs and preferences, and **payment/support** handles settlement and disruption handling.
- Three ways to pay for mobility: **per trip** (pay as you go), **per month** (a subscription or bundle), **work budget** (an employer mobility account).
- Example packages given: Pay-as-you-go (€0/month; city transit €2.50/trip, train €4.00/trip, bike/scooter €0.20/min, shared car €0.40/min); City (€90/month, unlimited transit, train €4.00/trip, 120 min bike/scooter, €0.40/min shared car); Connect (€150/month, unlimited transit and train, 240 min bike/scooter, €0.40/min shared car); Complete (€210/month, unlimited transit and train, 240 min bike/scooter, 200 min shared car).
- A multimodal-journey-to-campus table compares four route options by time and pay-as-you-go fare: A (walk+bus+tram+walk, 45 min, €2.50), B (bike+train+walk, 32 min, €6.00), C (shared car+train+walk, 37 min, €10.00), D (metro+scooter+walk, 33 min, €4.10).
- **Floya** (Brussels) is cited as a case on integration and operating costs: the app's end was announced for 31 December 2026. The deck poses the evaluation question directly — 10,000 downloads is not itself proof of improved mobility; what would prove it is travel time, reliable connections, fair access, car-kilometres and operating cost.

### 3. Vehicle-to-infrastructure (V2I)
- The connected intersection has four elements: roadside unit, signal controller, vehicles, and trusted messages.
- Two link types: **direct** (vehicle ↔ roadside unit, a nearby exchange over a compatible radio link) and **network** (vehicle ↔ network ↔ service, a wider-area exchange through an operator network).
- Four message types, each carrying different information: **CAM** (the sending station's own state), **DENM** (an event or hazardous condition), **SPATEM + MAPEM** (signal timing and intersection geometry), **CPM** (objects perceived by another station).
- A signal message must match the right lane: MAPEM identifies the intersection geometry and allowed connections; the signal group identifies the relevant movement; SPATEM describes that movement's state and timing (with timing uncertainty); validity checks (age, position, intended turn) must be made before the message is used.
- Worked signal-advice example: a vehicle 150 m from the stop line, green starting at 18 s. At 36 km/h (10 m/s), 150 ÷ 10 = 15 s to the stop line — arrives **before green**. At 27 km/h (7.5 m/s), 150 ÷ 7.5 = 20 s — arrives **during green**.
- Bus signal priority request cycle: **request** (a permitted vehicle asks for priority) → **evaluate** (the controller checks the rules) → **grant or refuse** (conflicting movements remain protected).
- Cited scale figure: 525 operational roadside units on the Austrian motorway network at the end of 2025, as an example of operational C-ITS in Europe.
- When mobile network coverage disappears, direct local links may still exchange local messages even though network services become unavailable.

### 4. Vehicle-to-vehicle (V2V)
- V2V lets vehicles share information a driver cannot see directly — e.g. a building can block sight while a suitable radio link still carries the warning.
- Three-step pattern: **share** (a station reports its state or event) → **check** (freshness, plausibility and relevance) → **act** (warn the driver or support a validated function).
- Example application: **cooperative adaptive cruise control (CACC)** — local sensors measure gaps, and shared motion information can support coordinated vehicle following.
- Network dynamics: sparse traffic can break V2V links; dense traffic can overload the radio channel ("neighbours keep changing").
- Radio families are not automatically compatible: **ITS-G5** (direct link, IEEE 802.11-based access — a deployed European access family); **LTE-V2X** (direct link, LTE sidelink/PC5 — direct V2X began in 3GPP Release 14); **NR-V2X** (direct link, New Radio sidelink — began in Release 16).
- The name "DSRC" needs regional context: in Europe, 5.8 GHz CEN DSRC is used for tolling (OBU + roadside reader), while the 5.9 GHz band is the ITS-G5/cooperative-ITS safety-communication context — terminology varies by region.
- Message trust check has three parts: **authentic?** (who is authorised to send it), **plausible?** (does it agree with other evidence), **private?** (how much tracking does it enable) — a validly signed message can still carry wrong data.
- Message age rises between updates, and at a given speed (the deck's example: 25 m/s) that age translates into a growing position uncertainty.

### 5. UAVs in transportation
- An aerial view becomes useful evidence once calibrated; traffic monitoring, incident response and inspection use different mission designs.
- Calibration pipeline before any measurement: **stabilise** (correct camera motion) → **track** (link vehicle observations across frames) → **georeference** (map pixels to metres) → **validate** (check against reference measurements).
- Worked speed-from-video example: scale = 120 m ÷ 2400 px = 0.05 m/px; distance = 600 px × 0.05 = 30 m travelled between t = 0 s and t = 2 s; speed = 30 m ÷ 2 s = 15 m/s × 3.6 = **54 km/h**. Compared against a reference speed of 52 km/h, the absolute error is 2 km/h.
- Short time intervals amplify position error: the deck gives a speed-error bound at ±0.5 m position error (as a function of interval, in km/h) without stating the exact values.
- Other UAV uses: crash-scene documentation (capture the scene, establish scale, combine the evidence) and infrastructure inspection (a visible anomaly needs an engineering interpretation, not just an image).
- Multi-drone missions need coordination: **task** (area, timing, image quality) → **assign** (payload, battery, availability) → **hand over** (continuity and overlap) → **adapt** (lost link, low energy or new restriction).
- EU drone operations follow mission risk in three categories: **open** (within open-category limits, VLOS, normally within 120 m), **specific** (outside open-category limits, requires an appropriate authorisation route), **certified** (highest-risk operations, requiring certification and licensing).
- Mission feasibility rests on three checks: **aircraft** (energy reserve and weather limits), **operation** (airspace, people and contingencies), **evidence** (calibration, privacy and data security).
- Passenger UAVs (no pilot on board — distinct from piloted eVTOL air taxis) face four challenge areas: safe flight (redundancy, safe landing), energy (payload, reserve, weather), operations (vertiports, charging, airspace), acceptance (noise, cost, public trust).

### Synthesis
- The deck's closing scenario — a crash with a blocked bus route — asks what each system should do next: observe and verify, warn approaching traffic, update travel options, and reconcile any charging dispute.
- Five technologies, different outputs and next decisions: AVI/tolling → validated passage → apply or review a charge; MaaS → feasible journey → choose and support travel; V2I → road/signal information → advise or prioritise; V2V → vehicle state or event → warn or support control; UAV → scene/trajectory evidence → assess the transport problem.
- Three retained questions: identity (which identifier is this?), journey (can the traveller complete the trip?), cooperation (who needs this information now?).

## Definitions
- **ANPR:** Automatic Number Plate Recognition — capturing, reading and matching a vehicle's plate to an account.
- **OBU:** On-Board Unit — the in-vehicle tag/device that carries the identifier read by a roadside reader.
- **EETS:** European Electronic Toll Service — a single-provider model letting a user pay tolls across participating networks via one chosen provider.
- **MaaS:** Mobility as a Service — a platform-mediated model for planning, booking, paying for and adapting a multimodal trip.
- **CAM / DENM / SPATEM / MAPEM / CPM:** the cooperative-ITS message set — Cooperative Awareness Message (own state), Decentralized Environmental Notification Message (event/hazard), Signal Phase and Timing / MAP messages (signal timing and intersection geometry), Collective Perception Message (objects perceived by another station).
- **CACC:** Cooperative Adaptive Cruise Control — gap control combining local sensors with shared vehicle motion information.
- **ITS-G5 / LTE-V2X / NR-V2X:** three non-interoperable direct-link radio families used for V2X, based respectively on IEEE 802.11, LTE sidelink (PC5), and 5G New Radio sidelink.

## Gaps
- The short-interval speed-error bound (slide 55) is presented as a chart only; the actual km/h values at ±0.5 m position error are not given in text.
- The ATIS-style adoption-curve and several illustrative images (ANPR capture slide, tag/reader diagram, connected-intersection diagram, braking-value diagram, neighbour-link diagrams, Floya app imagery) are diagram/photo-only slides with no describing text.
- Exact figures for "approx. 50%" device-detection coverage, or for how MaaS settlement/disruption handling works mechanically, are not detailed beyond the role labels given.

## Connects to
- [[atis-and-smart-cities]] - the ATIS/ATMS supply chain and smart-mobility layers this deck's AVI, MaaS and V2I sections apply to specific technologies.
- [[apts-advanced-public-transport-systems]] - signal priority (request/evaluate/grant here) parallels the priority-vs-pre-emption distinction and AVL-based priority architectures there.
- [[traffic-detectors-types-and-technology-trade-offs]] - video-based detection underlies both VIP sensors there and the UAV video-calibration pipeline here.

## Review
1. Name the three-step AVI pipeline and the three ways of collecting tolling evidence, with one "main uncertainty" for each.
2. Distinguish point, entry–exit, cordon and road-segment charging, and say what each requires measuring.
3. List the four degrees of MaaS integration and the three ways of paying for mobility.
4. What is the difference between CAM, DENM, SPATEM/MAPEM and CPM messages, and why must a signal message be checked against lane geometry before use?
5. Reproduce the UAV speed-from-video calculation (scale → distance → speed) and state the error against the 52 km/h reference.
6. Name the three EU drone risk categories and one example condition for each.
