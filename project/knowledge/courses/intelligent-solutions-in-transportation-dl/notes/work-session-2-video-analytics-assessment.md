# Work session 2: measuring flow, composition and pedestrian activity from video

Source: knowledge/courses/intelligent-solutions-in-transportation-dl/text/WorkSession2_Briefing.pptx.txt

> A measurement is not automatically a reliable traffic finding.

## Summary
A 90-minute group exercise using measured data from one Hasselt intersection. Groups are split between Case A (traffic flow and composition from a count line) and Case B (pedestrian activity from an observation zone), then compare what each indicator can and cannot establish. The assessed skill is not operating the tool: it is reporting a number with its observation period, its validation check and its limitation.

## Key ideas
- The traffic camera is treated as a **measurement instrument**: derive the survey instrument, collect results, then check the evidence against the recording.
- Four measurable outputs: a count line (road-user type and direction), a speed histogram at a count line, a zone (entries, exits, dwell time), and trajectories (positions and speed estimates).
- Case A procedure: position a count line across a selected movement and record its location and direction; read the counts per class (cars, bicycles, pedestrians); replay a short segment to compare manual observation with the counter.
- Worked example: 12 crossings on line L1, of which 10 are cars → car share = (10 ÷ 12) × 100 = 83.3%. Observed flow rate = count ÷ observation duration. The duration must be reported, or the flow is uninterpretable.
- Four questions that qualify any count: which movement does the line cover; can the result represent the whole junction; what happens if a track ID changes; are all road-user types detected equally well.
- Case B procedure: describe where zone Z1 sits and what entry into the zone means; read enter/leave timestamps for a pedestrian ID; interpret dwell time as leave time − enter time.
- Worked example: 25 pedestrian visits in Z1, mean dwell about 2.71 s. A mean of a few seconds is short for a crossing movement — it suggests tracks passing through the zone rather than waiting at the kerb, which is exactly why the slide warns that time in a zone is not waiting time.
- Zone dwell time is **not** a measured pedestrian signal delay. To claim delay you need the signal state and the arrival time relative to it.
- The validation table maps each measurement to its characteristic error and its check: directional count (missed or double-counted track → replay sample crossings); road-user class (car/bicycle/person mistaken → compare bounding boxes with video); zone entries (poor zone placement or track breaks → check boundaries and IDs); dwell time (includes walking through the zone → inspect entry/exit and movement).
- The decisive sentence for the report: a numerical result can be correct for the exported data and still be unsuitable for a wider conclusion. Internal validity is not external validity.
- Group comparison: both cases describe the same intersection but answer different questions — measured counts and proportions of movements through a line versus zone visits and dwell times of activity within an area, each with its own plausible management application.
- Report structure: measure (assigned line or zone, export results), calculate (at least two indicators with units and observation period), validate (check selected observations against the recording), conclude (answer the question, give one limitation and one next measurement), plus a two-minute explanation.

## Definitions
- **Count line (L1):** a virtual survey line across one movement; every track crossing it is counted once, by class and direction.
- **Composition:** the class shares of the counted road users, expressed as percentages of the crossings on that line.
- **Observed flow rate:** count divided by observation duration, with the duration stated.
- **Observation zone (Z1):** a bounded area on the ground plane recording entries, exits and dwell time per pedestrian track.
- **Dwell time:** leave timestamp minus enter timestamp for one track in one zone.
- **Track break:** a loss and re-acquisition of a road user producing two IDs; a cause of double counting or of a false entry/exit pair.
- **Validation:** replaying recorded video against the tool's output to check individual crossings, classes, zone boundaries or dwell events.

## Connects to
- [[video-analytics-introduction]] - the pipeline (detector, tracker, BEV, zones) that produces these outputs and its error sources.
- [[work-session-1-its-intervention-calculations]] - the modelling counterpart: queue delay, headway waiting and person-time comparison.
- [[traffic-detector-measurement-quality-recall-precision-and-sampling]] - recall and precision as the formal version of "check sample crossings".
- [[introduction-to-ist]] - why measured flow and composition matter: they are the information stage feeding control and advice.

## Review
1. Given 12 crossings on a line and 10 cars, state the car share and the two things you must still report.
2. Why is a directional count from a single line not a statement about the whole junction?
3. How is dwell time computed, and why is a 2.71 s mean dwell weak evidence of pedestrian delay?
4. Match each of the four measurements to its characteristic error and its check.
5. Give one indicator from Case A and one from Case B, and say what each cannot establish.
6. What four elements must the concluding section contain?
