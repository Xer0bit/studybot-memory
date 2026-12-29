# Work session 1: quantifying incident response, headway regularity and bus priority

Source: knowledge/courses/intelligent-solutions-in-transportation-dl/text/WS-Briefing.pdf.txt

> Delay avoided = current delay − ITS delay. Reduction (%) = avoided ÷ current × 100. The percentage is the saving per 100 units of current delay.

## Summary
A 90-minute group exercise converting three ITS actions into transport performance: faster incident clearance, more regular bus departures, and selective signal priority. Each task has a worked example and a closed-form method, repeated on fictional city data (Dubai or Hasselt) before the group recommends one intervention for a field trial.

## Key ideas
**Task 1 — incident response as a queue problem.** During the incident the queue grows at (arrivals − incident capacity); after clearance it shrinks at (normal capacity − arrivals). Worked example: 20 arrive and 15 pass per minute for 8 minutes, so 5 join per minute and the peak queue is 5 × 8 = 40. Clearance passes 30 against 20 arrivals, so 10 waiting vehicles leave per minute and 40 ÷ 10 = 4 minutes empties the queue. With steady growth and clearance the average queue is half the peak (½ × 40 = 20), so delay = 20 × (8 + 4) = 240 vehicle-minutes.
- The queue is a triangle — starts and ends empty — so peak × duration would double-count. Work in vehicles per minute: growth = (arrivals − incident capacity) ÷ 60; reduction = (normal capacity − arrivals) ÷ 60.
- Halving duration saves **more** than half the delay: the triangle loses height and width together, so delay scales with duration squared.
- Assumptions: no initial queue, constant flows, immediate capacity restoration, no diversion or upstream blockage, spare capacity after clearance.

**Task 2 — headway regularity as a waiting-time problem.** With random arrivals averaging one passenger per minute, a 6-minute gap collects 6 people waiting 3 minutes and a 14-minute gap collects 14 waiting 7: (6 × 3) + (14 × 7) = 116 person-minutes over 20 passengers = 5.8 minutes each. Regular 10-minute headways give half the gap, 5 minutes, so the saving is 0.8 minutes per passenger — 800 person-minutes per day at 1,000 passengers.
- Closed form: mean headway = sum of gaps ÷ 4; average wait = **sum of squared gaps ÷ (2 × sum of gaps)**. For 4- and 8-minute gaps: (16 + 64) ÷ (2 × 12) = 3.33 minutes.
- The square is the argument: a longer gap brings more passengers *and* makes each wait longer, so combined waiting grows with gap × gap ÷ 2. Waiting is driven by variability, not by the mean.
- No extra buses: AVL shows the actual gaps and dispatch adjusts departures to flatten them.
- Limits: random arrivals, repeating gaps, everyone boards the next bus, and terminal adjustments add no on-board delay here — holding an occupied bus would need that delay counted. Timetable-following passengers or a full bus change the result.

**Task 3 — signal priority as a person-time balance.** One event: 20 bus passengers save 30 seconds each = 600 person-seconds. Cross street: 15 vehicles × 1.2 people = 18 people waiting 20 seconds longer = 360 person-seconds. Net 600 − 360 = 240 person-seconds, or 4 person-minutes.
- Compare people's time, not vehicles' time: a bus carries more people than several cars, which is why the net can be positive while the cross street is delayed. Keep the sign — positive means people save time, negative means total delay rises.
- It is a decision input, not a decision: propose a **selective** rule on bus load, lateness or a cap on the cross-street queue. A late bus does not automatically justify priority, and a positive saving does not prove safety.
- The controller needs bus position, predicted arrival and signal state, must stay within permitted timings, and must honour pedestrian clearance. Priority modifies timings; pre-emption interrupts the sequence.

**Reporting standard.** Two results with units, one assumption, one test measurement, one practical concern and how the trial handles it; different units and time bases cannot be ranked by number alone. The inputs obey the pre-reading's rule: a count is not a flow, and recall and precision must both be checked.

## Definitions
- **Average queue:** mean waiting vehicles over the episode; for a triangular profile, half the peak.
- **Headway:** the time gap between consecutive buses at a stop.
- **Average wait:** half the headway with random arrivals; over unequal gaps, Σg² ÷ (2Σg).
- **Person-seconds:** the common currency for comparing a saving for many bus passengers against a delay for few car occupants.

## Connects to
- [[apts-advanced-public-transport-systems]] - headway keeping against bunching and signal priority as APTS functions.
- [[ist-capacity-losses-recovery-and-international-case-studies]] - the capacity-loss argument these calculations quantify.
- [[traffic-detector-measurement-quality-recall-precision-and-sampling]] - where the numbers going into these models come from, and how they are validated.
- [[work-session-2-video-analytics-assessment]] - the same discipline on measured video counts.

## Review
1. Reproduce the worked example: peak queue, clearing time, average queue, total delay.
2. Why does halving incident duration more than halve the delay, and what breaks if capacity equals demand after clearance?
3. Compute the average wait for gaps of 4 and 8 minutes, and explain why the mean gap alone is insufficient.
4. In the priority example, what is the net benefit in person-minutes, and which two quantities would flip its sign?
