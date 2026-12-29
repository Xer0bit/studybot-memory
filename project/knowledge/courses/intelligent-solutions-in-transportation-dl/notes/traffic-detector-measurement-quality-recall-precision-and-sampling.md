# Traffic detector measurement quality: quantities, recall and precision, and the cost boundary

Source: knowledge/courses/intelligent-solutions-in-transportation-dl/text/Traffic_Detectors_Pre_Reading.pdf.txt

> Compare detector records against an independent reference, such as carefully checked video or manual observations. Match individual events whenever possible. A correct match is a true positive. A missed vehicle is a false negative. An extra or duplicate detection is a false positive.

## Summary
The pre-reading for the detector work session shifts attention from hardware to evidence: what a device physically registers, which quantity that becomes after processing, and how the result should be validated before it is used. It supplies the vocabulary (count, flow, spot speed, occupancy, presence, classification) and the two error measures the workshop report is graded on.

## Key ideas
- A sensor system has three layers: a **transducer** responding to a physical effect, **electronics** processing the signal, and **software** interpreting it. Data become traffic information only at the third layer.
- Processing can fail before the sensing does: road-tube pressure pulses must be grouped into vehicles, and a camera's images must be located, tracked and classified before a count exists.
- **Active** sensors transmit energy and examine the return (radar, active infrared, pulsed ultrasonic). **Passive** sensors receive naturally available signals (acoustic arrays, passive infrared, magnetic). "Passive" describes the sensing principle, not the power requirement.
- Six quantities must be kept apart: vehicle count, flow, spot speed, time occupancy, presence, and classification/load — each with its own failure mode.
- Flow is count divided by observation time, "often expressed per hour". A short period expressed per hour is a **rate**, not a forecast of the next hour.
- Spot speed describes one location or a short baseline; segment travel time needs observations over a longer route. A vehicle can pass a detector quickly and then queue at a downstream signal, so the two describe different experiences.
- Time occupancy depends on vehicle length, zone length and speed at once; a detector triggered only by movement may lose a stopped vehicle entirely.
- The technology name is an incomplete specification. A continuous-wave Doppler radar measures moving traffic and cannot establish stationary presence; suitable FMCW equipment can measure range and stationary presence. A search-coil magnetic detector needs movement; some magnetometers retain a presence indication. An active laser scanner can measure geometry; simple passive infrared cannot.
- Validation is event matching, not total comparison: a total count can hide errors when missed vehicles and extra detections cancel.
- **Recall** is the share of reference vehicles detected correctly; **precision** is the share of reported detections that are correct. They answer different questions, and an installation can be excellent on one and poor on the other.
- Validation must match the intended use: a good passage count does not establish accurate speed, correct class or reliable stopped presence. Classification tests must include uncommon classes; weight estimates need a reference weighing system across relevant loads and speeds.
- Test the conditions that cause failure: darkness, glare, rain, fog, road spray, queueing, adjacent vehicles, different vehicle types. Mounting height, viewing angle and zone geometry can matter as much as the sensing principle, and daylight results do not transfer to night.
- Total cost, not equipment price, decides: installation may need pavement cutting, traffic management or an overhead structure; operation needs communications, power, cleaning, calibration, spares and access. Compare every option over the same service period and cost boundary, because a physically unsuitable installation cannot be rescued by a low price.
- Above-road equipment avoids pavement cuts but still needs mounting, power and communications; in-road equipment interacts with pavement condition and resurfacing.
- Bluetooth/WiFi observations are a **sample of detectable devices**: some vehicles carry several, some none, and people outside vehicles are also detected. They support travel-time analysis, but total flow needs a justified sampling model — a fixed detection percentage must not be assumed.
- Privacy is a design constraint: images, plates and persistent identifiers reveal travel patterns, so minimise, restrict access and prefer aggregate outputs.

## Definitions
- **Transducer:** the element converting a physical effect (pressure, inductance, reflection, radiation) into a signal.
- **Flow:** vehicle count divided by observation time, usually per hour; distinct from count and from a forecast.
- **Time occupancy:** the proportion of an interval during which the detection zone is occupied.
- **Recall:** the share of reference vehicles that the system detects correctly.
- **Precision:** the share of reported detections that are correct ones.
- **Cost boundary:** the items included in a comparison (equipment, installation, running, maintenance, removal) over a stated service period.

## Connects to
- [[traffic-detectors-types-and-technology-trade-offs]] - the lecture this reading supports: families, capabilities, strengths and weaknesses.
- [[magnetic-radar-and-infrared-detectors-types-and-capabilities]] - CW-Doppler versus FMCW, and active versus passive, applied per family.
- [[work-session-1-its-intervention-calculations]] - the calculations that consume these counts and flows.
- [[video-analytics-introduction]] - software-side version of the same validation problem: track IDs, missed detections, double counts.

## Review
1. Why can a total count be correct while the detector is badly wrong, and which two measures expose this?
2. Distinguish count, flow and spot speed, and explain why flow from a five-minute sample is a rate rather than a forecast.
3. Give one example of a technology pair that shares a name but differs in presence detection.
4. What must a classification test include that a passage-count test does not?
5. What assumption must be justified before Bluetooth counts become total vehicle flow?
