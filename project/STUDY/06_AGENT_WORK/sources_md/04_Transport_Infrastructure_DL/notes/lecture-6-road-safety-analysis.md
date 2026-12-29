# Road safety analysis (AVOC)

Source: knowledge/courses/transport-infrastructure-dl/text/Lecture 6_Road Safety Analysis.pdf.txt

> AVOC = "Aanpak van VerkeersOngevallenConcentraties"

## Summary

Lecture 6 covers AVOC ("Traffic Crash Concentration Approach"), the Flemish/Dutch method for finding and analysing clusters of traffic crashes at the meso level (one intersection or road section), to identify unsafe hotspots, find similarities between crashes, and decide whether the infrastructure or use of a location can be improved. The lecture has two parts: data collection and analysis, followed by the course assignment.

## Key ideas

- AVOC goals: find unsafe hotspots, find similarities in crashes, assess whether the infrastructure or use of an intersection can be improved.
- Data collection must correctly register all crashes, distinguishing material damage, injuries and death, with minimal input error and all essential information collected. Origin is police data: roughly 100% of injury crashes are captured, but coverage of material-damage-only crashes is unknown.
- Crash-amount thresholds for further analysis: Dutch approach ≥ 10 crashes in 3–5 years OR ≥ 5 similar crashes; Flemish approach ≥ 3 crashes in 3 years.
- The 5-3-1 scoring method works at the victim level: 1 point per light injury (L), 3 points per severe injury (H), 5 points per death (D); score = 1L + 3H + 5D. Victims who are vulnerable road users (pedestrian, cyclist, moped user) get their points multiplied by 1.7, to give more weight to crashes with VRUs and compensate for their likely underregistration.
- Black spot definition: score > 15 within 3 years. The Flemish Road Administration counted 258 such intersections in 2019–2021; black spots get priority for intersections.
- Analysis process (six steps): collect and enrich data, process data, identify coherent relations, set up hypotheses, test hypotheses, identify measures.
- Step 1, collect data: police reports (type of crash, date/hour, exact location, status of those involved, technical observations such as weather and road condition, aggravating circumstances e.g. DUI, trajectories); enrich with likely cause, speeds, road user at fault, and a maneuver diagram; add traffic data (function/use of the road, priority rules, traffic intensities if known, terrain knowledge) and other input (road manager, resident complaints).
- Step 2, process data: build a maneuver diagram per report based on accounts of those involved, distinguishing day/night, type of road user, injury, road condition and direction; daily tracking minimises work when crash data is requested later. Maneuver symbols cover persons involved (car, pedestrian, cyclist, moped user, motorcyclist, truck, bus, tram, animal), consequences (deaths, injuries, material damage, none), lighting (night, twilight, day), vehicle condition (moving, stationary, backing up, braking, accelerating, skidding) and road/other conditions (snow/ice, wet, dry, had a stop sign, had a red light, DUI alcohol/drugs, obstacle).
- Step 3, identify coherent relations: start from maneuver diagrams and the crash list (type of crashes, amount of injuries and status, month/day/hour), search for similarities and identify the dominant crash type(s).
- Step 4, set up hypotheses: for each crash type, ask why the conflict happens. Described as the most difficult part of the process, because (too) many variables must be considered, fragmentation must be watched for, and sometimes a hypothesis is not even possible.
- Step 5, test hypotheses: look at the most common crash situation and test it in theory or by observation, keeping same time, road condition/weather and road users; watch intersection design, behaviour and number of road users, and intensities. A site visit is used to observe user behaviour (speed, positioning, braking/stopping/accelerating manner, vehicle categories); photo or video reporting is useful but not essential.
- If a hypothesis is not sufficiently certain, supplementary research can be started: checking police report accounts (confidential), interviewing those involved or surveying residents, asking the road manager, or observing conflicts directly.
- Step 6, define measures: measures can be infrastructural, sensibilization (awareness), or enforcement. Measures must conform to the road function, be aimed only at the crash causes, account for potential side effects (e.g. longer waiting times may cause traffic jams), follow guidelines, and respect budget.
- The overall AVOC process is a loop: collect data → process data → identify relations → set up hypotheses → test hypotheses → if hypothesis incorrect, do supplementary research and loop back to identify relations; if hypothesis is correct, define measures and end the study; if incorrect even after supplementary research, end the AVOC study with no measures defined.

## Worked example (from the lecture)

- Black-spot scoring example: 8 crashes in 2021–2023 — 3 material damage, 3 light injuries (2 cyclists, 1 moped rider, 2 car drivers — note: the slide lists more victims than crashes, i.e. victim-level counting), 1 severe injury (1 motorcyclist), 1 death (1 car driver). Score = ((3×1.7) + (2×1)) + (1×3) + (1×5) = 15.1 > 15 → black spot.
- Hypothesis-testing example for a signalized intersection:
  - Hypothesis 1: despite traffic signals, the intersection is not conflict-free, because turning traffic must give way to traffic going straight ahead, and traffic that just passed several conflict-free signals creates an expectation of no further conflicts → hypothesis confirmed correct.
  - Hypothesis 2: inappropriate speed of traffic from the R71 — speed limit is 50 km/h by sign C43, the intersection is close to another signalized intersection, there is too little space to reach high speeds except from the direction of Kuringen, and speed measurements showed no problems → hypothesis incorrect.
  - Hypothesis 3: poor visibility and/or confusion of direction of arrow traffic lights (green vs red) — traffic signals to the left from the direction of Kuringen are not separated from traffic going straight ahead, but maneuver diagrams show no conflicts with traffic driving through red lights → hypothesis judged incorrect as of now, more research on behaviour needed.

Gaps: several slides are diagram/photo only and were not readable as text — the data-collection illustration (p.7), black-spot location map (p.11), the day-of-week/hour crash-distribution table figures beyond the numeric percentages already transcribed, and the "identify coherent relations" illustration slides (pp. 20–22, 25) could not be described from text; the assignment content referenced in the table of contents ("2. Assignment") was not present as readable text in this extract.

## Definitions

- **AVOC:** "Aanpak van VerkeersOngevallenConcentraties" (Traffic Crash Concentration Approach) — a method of grouping/clustering traffic crashes at the meso level (one intersection or road section) to find unsafe situations.
- **5-3-1 scoring method:** victim-level crash severity score: 1 point per light injury, 3 per severe injury, 5 per death; victims who are vulnerable road users (pedestrian, cyclist, moped user) have their points multiplied by 1.7.
- **Black spot:** a location where the 5-3-1 score exceeds 15 within a 3-year period.
- **Maneuver diagram:** a per-report diagram built from accounts of those involved, using standard symbols for road users, consequences, vehicle condition and road condition, used to find similarities across crashes.

## Formulas and rules

- Crash threshold for analysis: Dutch approach ≥ 10 crashes in 3–5 years OR ≥ 5 similar crashes; Flemish approach ≥ 3 crashes in 3 years.
- Black spot score: 1L + 3H + 5D > 15 in 3 years, with VRU victims' points ×1.7.

## Connects to

- [[lecture-5-safe-infrastructure-design]] - forgiving/self-explaining design concepts explain why certain crash types recur at hotspots identified by AVOC.
- [[lecture-4-intersection-design-and-discontinuities]] - AVOC's worked example is a signalized intersection, where conflicting movements and expectation effects are analysed.
- [[lecture-7-speed-management]] - inappropriate/excessive speed is one of the hypotheses tested in AVOC crash analysis, and speed measurement is a tool shared between both lectures.

## Review

- What is the difference between the Dutch and Flemish thresholds for starting a crash-cluster analysis?
- How is a black spot defined, and why are VRU victims weighted ×1.7 in the scoring?
- What are the six steps of the AVOC analysis process, in order?
- In the worked intersection example, why was Hypothesis 1 confirmed but Hypotheses 2 and 3 not?
- What options exist if a hypothesis cannot be confirmed with enough certainty?
