# APTS: fleet management, traveller information and electronic payment

Source: knowledge/courses/intelligent-solutions-in-transportation-dl/text/2-APTS.pptx.txt

> APTS is collection of advanced intelligent systems which are used to make PT more reliable, convenient with higher efficiency and to provide travelers a greater access to information on system operations

## Summary
APTS are three subsystems — fleet management, traveller information and electronic payment — set against the chronic weaknesses of public transport. Each is broken into components and implementation problems, tied together by the throughput rule: people per hour, not vehicles per hour.

## Key ideas
- Level of service is defined by cost, travel time, total journey time, reliability, comfort, safety and security.
- The diagnosis is structural: transit is usually subsidised and cash-poor, public-sector dominated, politically exposed, not innovative, with poor labour relations and a poor image ("not the service for me"); ridership is partly captive and sprawl marginalises the service. The objective is double — save money **and** improve service, i.e. more efficient (cost-oriented) and more effective (service-oriented).
- Three facts an operator needs: where the buses are in real time; how many board and alight where; what traffic conditions prevail on the route. Three functions follow: headway keeping against **bus bunching**, arrival-time information, and route information.
- **Fleet management** has six components: automatic vehicle location (AVL), transit operations software, communication system, GIS, automatic passenger counters (APC) and traffic signal priority.
- AVL is computer-based tracking: a location technology (GPS; signpost/odometer interpolation; ground radio such as Laron C; dead reckoning) plus transmission to a dispatch centre, with a cab terminal for driver feedback. Barriers: cost, lengthy dispatch customisation, driver acceptance of monitoring.
- Operations software covers route planning, "runcutting", driver scheduling and vehicle assignment; CAD with AVL enables real-time control. Applications: **Transfer Connection Protection** (whether a connection can still be made); **service restoration** from daily statistics where bunching or interlining propagates delay; **itinerary planning** with maps and transfer directions; **service-based analysis** of running time, headway and variability.
- The communication system carries voice and data between vehicles and the centre, control commands (pre-emption requests, short-range priority links) and train control. Barriers: technology pace, spectrum availability and policy change, third-party dependence.
- GIS is the visualisation layer — "who needs what from where to where and when" — for modelling, demographics and route monitoring.
- APCs count boardings and alightings per stop with location attached: cheaper, better quality, no manual checkers, and sampling power — equipping 10% of the fleet samples 10% of trips, which manual checking cannot achieve.
- **Signal priority is not pre-emption.** Priority *modifies* normal operation for a class of vehicles; pre-emption *interrupts* the sequence, typically for emergencies.
- Treatments: passive priority, early green (red truncation), green extension, actuated transit phase, phase insertion, phase rotation, adaptive control. Architectures: local intersection TSP (bus or detector talks to that signal) versus street-network TSP (AVL locates the bus and sends the request).
- The rule is to maximise **people per hour**, not vehicles per hour: benefit is lower bus travel time and better schedule adherence, cost is cross-street delay.
- Traveller information is static (route maps, schedules, fares) or dynamic (delays, real-time arrivals), fed by one continuously updated database and delivered by web, kiosk, email, radio/TV or handheld devices.
- Three delivery categories: **pre-trip** (service information, itinerary planning, real-time and multimodal information); **in-terminal/wayside** (arrival estimates from AVL on monitors and VMS, sometimes audio); **in-vehicle** (automated announcements of stops, transfers and points of interest — support for disabled and unfamiliar passengers, and when crowding blocks the view).
- Four fare media, each a cost/fraud trade-off: **cash and tokens** (simplest, most used, costliest to process, theft-prone); **paper passes** (cheap stock, combinable with magnetic strip, but labour-intensive and fraud-prone); **magnetic stripe cards** (proven, cheap, many uses, but complex equipment, erasure-prone, unreliable, more fraud); **smart cards** (secure, contactless, large memory, microprocessor validation — but unit cost rules out single rides).
- Smart card families: contact, contactless (RFID), hybrid and multi-application (several interfaces, stored rides, time-based rides, stored-value purses, loyalty and discounts on one card).

## Definitions
- **APTS:** advanced systems that make public transport more reliable and convenient and give travellers better access to information on system operation.
- **AVL:** computer-based tracking of vehicle position using a location technology plus transmission to a dispatch centre.
- **Signal priority:** modification of normal signal timing to favour a class of vehicles without interrupting the sequence.
- **Signal pre-emption:** interruption of the normal signal sequence, e.g. for an emergency response.
- **Automatic passenger counter (APC):** a sensor system recording boardings and alightings per stop with location attached.

## Connects to
- [[introduction-to-ist]] - APTS is one of the five functional areas; this lecture fills in the box.
- [[ist-international-case-studies-london-oyster-aalborg-parking-guidance-rome-access-control]] - Oyster as the payment-medium case behind smart cards.
- [[atis-and-smart-cities]] - traveller information beyond transit: static/dynamic split, journey planning, smart ticketing.
- [[work-session-1-its-intervention-calculations]] - Task 2 and Task 3 quantify headway regularity and bus priority, the two APTS control levers.
- [[traffic-detectors-types-and-technology-trade-offs]] - the detection hardware behind APC.

## Review
1. List the six components of a fleet management system and one implementation barrier for two of them.
2. Explain the difference between signal priority and pre-emption, and name four priority treatments.
3. State the rule that justifies giving a bus extra green time, and the cost it imposes.
4. Compare magnetic stripe and smart cards on reliability, fraud and suitability for single rides.
