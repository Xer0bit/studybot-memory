# Lecture 2 (recorded): APTS — public transport problems, fleet management, priority and payment

Source: knowledge/courses/intelligent-solutions-in-transportation-dl/text/Les2_APTS(1).mp4.txt

> the biggest problem that I had or still have in many parts of the public transportation system for buses is where are my buses, where is the bus right now

## Summary
The lecture works outward from the passenger: what a user judges a transit service on, what is structurally wrong with operators, and which information is missing before ITS can help. It then walks the APTS building blocks — fleet management and AVL, operations software, communication, GIS, passenger counting, signal priority, traveller information and fare media — with Belgium, London, Toronto and Uganda as contrast cases. Two threads run through it: the measurement problem (tap in, no tap out) and the human problem (driver acceptance, privacy law, language, fare dodging). APTS closes as a collection of systems whose product is trust.

## Key ideas
- "Intelligent" is subjective and city-dependent, so the lecture starts from problems, not technology.
- Level-of-service parameters, in his order: **cost** (a perfect service at $20 a ride still fails), **travel time**, **total journey time** including first and last mile, **reliability**, **comfort**, **safety and security**, plus **accessibility** — of vehicle, platform and system for mobility-impaired users — added from the class. The order is not fixed; context reorders it. These are also the data points to collect.
- Structural issues, not country-specific: cash-poor and subsidised, slow to adopt technology (the Flemish operator De Lijn [?]), public-sector dominated, lines added under political pressure, strike-prone (*staking* [?], another on 9 October), poor infrastructure, and an image problem — "not a service for me".
- Also first/last-mile gaps (his own case: a good service he cannot reach), no market orientation, information not on time, unclear intermodal connections, sprawl. Target: cost- *and* service-oriented at once.
- Three questions no operator can answer without ITS: where are my buses now, how many board and alight where, what are the traffic conditions. Operations answer them by headway keeping against **bus bunching**, arrival-time and routing information, static or real-time.
- Levers on the supply side: operational efficiency, fleet productivity, driver hours per route, route planning, preventive maintenance triggered on board. On the service side: travel time *and* its reliability ("I cannot promise 10 minutes and deliver 15"), headway control, signal priority, connection information, security, easy payment.
- **Fare dodging:** gates and barriers (New York's prison-like gates) cost access, maintenance and money; or trust plus random fines, as in Japan where gates stay open. Payment must fit the rider — Toronto demanded exact $2.50 into a weighing box, Uganda moved to cards and phones.
- **Fleet management** is AVL plus operations software, communication, GIS, counters and signal priority. AVL is a location technology (GPS; formerly signposts with odometer interpolation, ground radio, dead reckoning in tunnels) reporting to a control centre and feeding a cab terminal — once F1–F4 buttons, now embedded and invisible.
- AVL barriers: cost, control-centre customisation, and above all **driver acceptance** — the "big brother" objection from drivers who were kings of their bus. Hardware gets cheaper; people do not.
- Operations software: route planning, **run cutting**, driver scheduling, vehicle assignment, training — once done on paper. Plus **transfer connection protection** (a guaranteed connection, as in aviation; an hour at Istanbul is a 99.99% miss), disruption data fed back into decisions, and itinerary planning with visual transfer directions.
- **Fixed-route economics:** a line costs a couple of hundred thousand to millions regardless of use; at 30% occupancy, 70% is empty, yet it runs. A European project found 20% occupancy on outer segments: cut that tail for **paratransit and flexible lines** — private operators, Uber-like services, shared vans, pre-booked "Belbus" [?].
- Communication carries voice and data to the centre and enables pre-emption, limited by spectrum and standards. **GIS** answers "who needs what, from where, to where, when" for planning, demographics and accessibility.
- **Passenger counters** tag each boarding and alighting with a stop: cheaper than checkers, no human error, a few percent force-checked. London taps out because the fare depends on the exit; Belgium does not, so alightings are inferred from a nominal 100-passenger capacity — saturated buses stay invisible. Cameras are cheap; privacy law is the blocker.
- **Signal priority** serves buses, trams and emergency vehicles. The stated reason is level of service and modal shift, the hidden one network efficiency: 100 passengers is 50 cars off the road. Priority modifies timing (green early or extended, request from a kilometre ahead via AVL, or a local controller); pre-emption interrupts the sequence, all-red except the emergency approach. Cost: cross-street delay, hence network-wide data and simulation.
- **Traveller information:** pre-trip (itinerary, real-time, multimodal — critical when journeys are multimodal), in-terminal/wayside (arrival estimates on monitors and VMS, platform), in-vehicle (stop announcements, transfers). Language is the concrete case: Antwerp/Anvers, Ghent/Gand, two names per city.
- **Fare media:** cash (costly to process, theft), paper passes (labour, stock like currency), magnetic stripe (erasure, fraud), smart cards (a £5 card is absurd for one trip). The direction is the bank card — Oyster gone in London, any NFC Visa taps in and out. The hidden motive is **data**: identified riders, anonymised data sold to marketing.

## Definitions
- **Headway keeping:** a fixed interval between successive buses on the same origin–destination pair.
- **Bus bunching:** several buses arriving together after headway collapses, leaving long gaps behind.
- **AVL:** computer-based vehicle tracking by a location technology, sent to a dispatch centre and fed back to the driver.
- **APC:** on-board counting of boardings and alightings, tagged with the stop.
- **Transfer connection protection:** guaranteeing that a connecting service is reachable or waits.
- **Signal priority / pre-emption:** priority modifies normal timing for a vehicle class; pre-emption interrupts the sequence.

## Numbers and facts mentioned
- **100 passengers** on a bus removes at least **50 cars** at two per car.
- Toronto: exact **$2.50** in coins; Uganda: **2,000 shillings** cash fare.
- Oyster: **£5** per card, replaced in London by contactless bank cards.
- Istanbul: **1 hour** connection, **99.99%** miss rate.
- GPS hardware: **laptop-sized** to **2 cm**; priority request from **1 km** ahead.
- Strike on **9 October**; **20+ years** in Belgium; announcements in **three languages**.

## Connects to
- [[apts-advanced-public-transport-systems]] - the slide deck for this lecture; this note is the spoken version with the class discussion.
- [[introduction-to-ist]] - supplies the "what is intelligent" framing the lecture keeps invoking.
- [[ist-international-case-studies-london-oyster-aalborg-parking-guidance-rome-access-control]] - Oyster in detail, including the fare logic behind tap-out.
- [[atis-and-smart-cities]] - traveller information beyond transit; same static/dynamic split.
- [[work-session-1-its-intervention-calculations]] - quantifies headway regularity and bus priority, the two levers named here.

## Review
1. List the level-of-service parameters in the lecturer's order and explain why context reorders them.
2. Why does Belgium tap in but not tap out, what does the operator lose, and how are alightings estimated instead?
3. Distinguish signal priority from pre-emption and name two architectures for delivering it.
4. What is the case for replacing an under-used fixed route with paratransit, and what evidence comes first?
5. Which three fleet questions need answering, and which component answers each?
