# Intelligent Solutions in Transportation — Cheat Sheet Book

## T01 · What makes a transport solution intelligent
CORE: A solution is intelligent when data about users or conditions drives an action that produces a better journey.
- Four elements must connect: problem, information, action, outcome; remove one and the chain breaks.
- "Intelligent" is context-aware and problem-oriented; human-like reasoning is neither required nor achievable.
- ADAS assists and keeps the human in the loop; level 4/5 autonomy is constrained by trust, not sensors.
- Information has value only at the decision point, early enough to change route, time or mode.
- A Leuven autonomous shuttle project failed for lack of public interest.
DEF: intelligent solution — captures information about people, vehicles or environment, acts on it and improves the user's journey | context-aware solution — tuned to one user or problem, so no single design fits all | ADAS — senses the environment and takes or supervises control while the human stays in the loop
FORMULA: entities -> data about them -> analysis -> action -> outcome
Q: Name the four elements of an intelligent transport solution and explain why removing one breaks the chain.
TRAP: Equating intelligent with autonomous or human-like reasoning.

## T02 · Three strategic options and what construction costs
CORE: Building is the most expensive and least available response; operating existing infrastructure better is usually cheapest.
- Option 1 construct: adds physical capacity, limited by land, geometric design, delivery time and disruption.
- Option 2 reduce traffic: demand management and modal shift, limited by whether viable alternatives exist.
- Option 3 use existing infrastructure better: ITS raises effective capacity and reliability; all three mix.
- US evidence: about 1 to 10 million dollars per lane-mile, 1.5-9.4 million across six projects.
- Rail expansion faces hurdles comparable to new highways, so investment, capacity and access must be compared.
DEF: physical capacity — maximum flow a link or junction carries under ideal, uninterrupted conditions | effective capacity — the share of physical capacity actually usable once losses are removed
FORMULA: construction cost ~ 1-10 million USD per lane-mile
Q: Why is construction the weakest of the three options, and what limits the other two?
TRAP: Quoting the US per-lane-mile range as a universal price.

## T03 · Effective capacity: losses and the recovery loop
CORE: Usable capacity sits far below nominal because five kinds of disruption stack on each other.
- Losses stack: incidents, work zones, weather, special events and disasters; bands are conceptual, not proportional.
- Historical: incidents may cause up to 50% of peak-period congestion; 1 min clearance means 4-5 min backup.
- Work zones: Caltrans reported about 20% of highways under construction at the time cited.
- Recovery loop: detect disruption, coordinate a response, act by controlling or informing, review measured recovery.
- ITS automates all four steps, informing users early enough to change route or mode.
DEF: effective capacity — usable share of physical capacity once incidents, work zones, weather and events are removed | operational loop — detect, coordinate, act, review: the four-step sequence ITS automates
FORMULA: 1 min clearance delay -> 4-5 min backup (historical claim)
Q: List the five capacity-loss sources and the four recovery steps.
TRAP: Reading the capacity-loss bands as fixed percentages.

## T04 · The five functional areas
CORE: Five acronyms organise the field, but real applications span several areas at once.
- ATMS: network operations and traffic management centres, plus roadside weather sensing at Snoqualmie Pass.
- ATIS: traveller decisions, advice and warnings, letting users change route, departure time or mode.
- CVO: freight compliance through electronic permits, cross-agency data and weigh-in-motion screening.
- APTS: vehicle location, passenger information and bus signal priority. AVCS: adaptive cruise control.
- The taxonomy is a teaching device, not a partition of real systems.
DEF: CVO — commercial vehicle operations: electronic permitting, data exchange and roadside screening for freight | APTS — advanced public transport systems: vehicle location, passenger information, transit priority | AVCS — advanced vehicle control systems: in-vehicle sensing and control such as adaptive cruise control
Q: Which area covers weigh-in-motion screening, and which covers adaptive cruise control?
TRAP: Forcing a real project into exactly one of the five boxes.

## T05 · Three international case studies: Oyster, Aalborg, Rome
CORE: Each case ties one function to a measured outcome, and every figure is historical rather than current guidance.
- London Oyster 2003: contactless stored value and season tickets, setup about EUR 300 million.
- Oyster scale: 2.9 million cards and 2.2 million trips per day; Underground 27%, bus 18% share.
- Aalborg: EU THERMIE, 9 car parks and 3,000 spaces, 39 variable message signs, 7,750 hours saved per year.
- Aalborg: first-time failures down to 9%, 3% more car-driving visitors, emissions and energy down 0.1%.
- Rome: 23 entry points, EUR 2 for non-permit holders, 10-15% less traffic, 6% more public transport use.
DEF: Oyster card — Transport for London contactless stored-value and season card introduced in 2003 | variable message sign — roadside display used for parking guidance, speed limits and hazard warnings
Q: For Rome, state the enforcement chain and the two reported outcomes.
TRAP: Presenting these historical percentages as current or universal.

## T06 · APTS: the transit problem and fleet management
CORE: Operators cannot answer three basic questions, and fleet management exists to answer them.
- Level of service: cost, travel time, total journey time, reliability, comfort, safety, security and accessibility.
- Three unanswered questions: where the buses are, how many board and alight where, which traffic conditions apply.
- Fleet management has six parts: AVL, operations software, communication, GIS, passenger counters, signal priority.
- AVL barriers: cost, control-centre customisation and above all driver acceptance, the "big brother" objection.
- Counters: equipping 10% of the fleet samples 10% of trips, which manual checking cannot do.
DEF: APTS — systems making public transport more reliable and convenient and giving travellers better operational information | AVL — computer-based vehicle tracking by a location technology, reported to a dispatch centre | APC — on-board counting of boardings and alightings tagged with the stop
FORMULA: equipped fleet share = sampled trip share (10% of fleet -> 10% of trips)
Q: List the six fleet-management components and one implementation barrier for two of them.
TRAP: Buying AVL hardware and declaring the fleet problem solved.

## T07 · APTS: priority, traveller information and fare media
CORE: Priority is justified in people per hour, not vehicles per hour, and it costs cross-street delay.
- Priority modifies normal signal timing for a vehicle class; pre-emption interrupts the sequence, typically for emergencies.
- Treatments: passive priority, early green, green extension, actuated transit phase, phase insertion, phase rotation.
- One bus with 100 passengers removes at least 50 cars at two occupants per car.
- Fare media trade cost against fraud: cash and tokens, paper passes, magnetic stripe, smart cards.
- Belgium taps in but not out, so alightings are inferred from a nominal 100-passenger capacity.
DEF: signal priority — modifying normal signal timing to favour a class of vehicles without interrupting the sequence | signal pre-emption — interrupting the normal signal sequence, for example for an emergency response | bus bunching — several buses arriving together after headway collapses, leaving long gaps behind
FORMULA: 100 bus passengers = 50 cars at 2 persons per car
Q: Distinguish priority from pre-emption and name four priority treatments.
TRAP: Calling pre-emption priority, or optimising vehicles instead of people.

## T08 · ATIS: turning traffic data into advice
CORE: Information changes behaviour, and changed behaviour can make the network better or worse.
- Supply chain: collect, fuse, add meaning, deliver, market; value is created or lost at fusion and meaning.
- Static information supports planning; dynamic information supports response during the trip.
- Three trip phases: before (plan), during (adapt), after (review); personal devices unbundle information from place.
- Route choice: A at 60 capacity and 70 demand, B at 40 and 30, excess 10.
- The correct shift is 10 drivers: 60/40, excess zero. Undifferentiated advice concentrates demand.
DEF: ATIS — collection, fusion, interpretation and delivery of information supporting pre-trip and en-route decisions | static information — planned, slowly changing information such as routes, maps and schedules | dynamic information — current conditions such as traffic, incidents, roadworks and parking availability
FORMULA: excess = demand - capacity; 10 drivers switch -> 60/40, excess 0 (30 switch -> 40/60, excess 20)
Q: Why does sending 30 drivers to route B make the network worse, and what shift is correct?
TRAP: Assuming any information improves network performance.

## T09 · Smart cities and the seven-layer stack
CORE: "Connected" describes infrastructure and exchange; "smart" describes what the city does with the data.
- Dimensions: mobility, economy, environment, governance and living.
- The note calls it a seven-layer stack but describes six: physical, digital, APIs, IT, operational technology, smart adaptation.
- An API is an agreed interface, not a database: it returns agreed fields, such as 12 free spaces.
- Rio de Janeiro: 30 city agencies feed one operations centre, with Waze and Moovit as complementary inputs.
- Singapore: automated MRT, distance-based fares, contactless e-purse, Green Man Plus longer crossing time.
DEF: API — an agreed software interface through which one system requests data or functions from another | smart adaptation — adjusting resources to demand, as when weather data closes a flooded road
FORMULA: connected = infrastructure + exchange; smart = action taken on the data
Q: Why is a connected city not automatically a smart city?
TRAP: Confusing connectivity with intelligence.

## T10 · Traffic flow sensors: definition, history and system layers
CORE: This note is definitional only: it covers what a sensor is, not how each technology performs.
- Sensor: a device indicating presence or passage of vehicles and providing data that supports traffic management.
- Three layers: transducer, electronics, software; data become traffic information only at the third.
- Classification criteria vary: length, height, weight, number of axles, special classes such as emergency vehicles.
- Physical phenomena: mechanical pressure, opacity, geomagnetism, reflection, electromagnetic induction, vibration.
- First sensor: 1928, Philadelphia, a microphone on a pole switching a traffic light.
DEF: traffic flow sensor — device indicating presence or passage of vehicles and providing data supporting traffic management | transducer — the part transmitting and receiving, or only receiving, energy from the detection zone
FORMULA: active sensor transmits energy and reads the return; passive receives naturally available energy only
Q: Define a traffic flow sensor and name three physical phenomena used to classify sensor types.
TRAP: Treating a technology name as a full specification of what it measures.

## T11 · Loops, magnetometers, radar and infrared
CORE: Each family trades accuracy against installation cost and its ability to see a stopped vehicle.
- Loops: best count accuracy and unaffected by rain, fog and snow, but need a pavement cut.
- 1.5 m x 1.5 m is a common loop size; loops installed close together need different oscillator frequencies.
- Magnetometers are passive, detecting the magnetic anomaly of ferrous metal; some suit bridge decks.
- Radar: 1-30 cm wavelength, 1-30 GHz. CW Doppler cannot detect stopped vehicles; FMCW can, with length bins.
- Active infrared gives multiple beams for position, speed and class but fails in fog below 6 m visibility.
DEF: magnetometer — passive sensor detecting the magnetic anomaly a ferrous vehicle causes in the Earth's field | Doppler effect — the frequency change of the reflected radar signal | FMCW — frequency modulated continuous wave radar, able to measure range and stationary presence
FORMULA: c = f x lambda, with c = 3 x 10^8 m/s
Q: Which radar type detects stopped vehicles and lane occupancy, and which cannot?
TRAP: Buying "radar" or "magnetic" and assuming presence detection.

## T12 · Infrared, ultrasonic, acoustic, video and Bluetooth detectors
CORE: Overhead and imaging sensors give rich data but depend on mounting height, weather and software.
- Ultrasonic transmits 25-50 kHz pressure waves; pulse width 0.02-2.5 ms, repetition typically 33-170 ms.
- Pulse ultrasonic infers presence from a measured distance other than that to the background road surface.
- Video image processing can replace several loops, cover several lanes and read licence plates.
- Video needs 9-15 m mounting height, street lighting at night, and suffers from shadows and occlusion.
- Bluetooth and WiFi detectors sample detectable devices only, so flow needs a justified sampling model.
DEF: video image processing — cameras plus a microprocessor and software converting imagery into traffic flow data | passive infrared — sensors that transmit no energy of their own
FORMULA: speed = beam separation distance / time to traverse the two beams
Q: How does a pulse ultrasonic sensor distinguish a vehicle from the bare road surface?
TRAP: Reporting Bluetooth device counts as total vehicle flow.

## T13 · Measuring detector quality: count, flow, recall and precision
CORE: A correct total can hide a badly wrong detector; recall and precision expose it.
- Keep six quantities apart: count, flow, spot speed, time occupancy, presence, classification or load.
- Flow is count divided by observation time; a five-minute sample per hour is a rate, not a forecast.
- Validate by event matching: recall is the share of reference vehicles detected, precision the share correct.
- A good passage count proves nothing about speed, class or stopped presence.
- Total cost decides: installation, power, communications, cleaning, calibration, spares, removal.
DEF: flow — vehicle count divided by observation time, usually per hour | time occupancy — the proportion of an interval during which the detection zone is occupied | precision — the share of reported detections that are correct
FORMULA: flow = count / observation time; recall = true positives / reference vehicles; precision = true positives / reported detections
Q: Why can a total count be right while the detector is badly wrong?
TRAP: Assuming a fixed detection percentage for Bluetooth flow.

## T14 · Video analytics: detector, tracker, ground plane and zones
CORE: Counts and speeds come out of a chain in which every link can fail, so each number needs an error source.
- Four components: object detectors, object tracking, the BEV map, counting and observation zones.
- A detection returns class, location and confidence; counts, flows and delays are constructed downstream.
- Track IDs change or fragment, and both inflate counts: one person crossing a line can be counted twice.
- Counting is an ID-event rule: one ID crossing a line produces one count.
- The road-contact point maps onto a calibrated ground plane, turning pixels into metres.
DEF: track ID — the identifier given to a tracked object; its stability decides whether counts are one per object | road-contact point — where a road user touches the ground, the anchor for mapping into ground coordinates | calibration — the transformation from image pixels to ground coordinates in metres
FORMULA: speed = change in ground distance / change in time, both derived from the calibration
Q: Why does an unstable track ID produce a count error, and in which two ways does it appear?
TRAP: Treating a tool's count as a measurement without replaying the video.

## T15 · Work session 1: queue, headway and person-time arithmetic
CORE: Three closed-form calculations rank ITS interventions: queue delay, waiting time and person-seconds.
- Queue: 20 arrive and 15 pass per minute for 8 minutes; peak 5 x 8 = 40.
- Clearance passes 30 against 20 arrivals, removing 10 per minute, so 40 / 10 = 4 minutes.
- Average queue is half the peak, so delay is 20 x (8 + 4) = 240 vehicle-minutes.
- Waiting: gaps of 6 and 14 minutes give 5.8 minutes each; regular 5-minute headways save 0.8 per passenger.
- Priority: 600 person-seconds saved against 360 lost gives a net 240, or 4 person-minutes.
DEF: average queue — mean waiting vehicles over the episode; half the peak for a triangular profile | person-seconds — the common currency for comparing many bus passengers against few car occupants
FORMULA: peak queue = (arrivals - incident capacity) x duration; average wait = sum(g^2) / (2 x sum(g))
Q: Reproduce the worked example: peak queue, clearing time, average queue and total delay.
TRAP: Multiplying peak queue by duration, which double-counts the triangle.

## T16 · Work session 2: reporting a measured count
CORE: A number can be right for the exported data and still be unusable as a wider traffic finding.
- 12 crossings on line L1 with 10 cars gives a car share of 83.3%.
- Observed flow rate is count divided by observation duration, and the duration must be reported.
- A count line covers one movement; it cannot represent the whole junction.
- Dwell time is leave minus enter; 25 visits averaging 2.71 s suggests pass-through, not waiting.
- Report sequence: measure, calculate, validate against the recording, conclude with one limitation.
DEF: count line — a virtual survey line across one movement, counting each crossing once by class and direction | composition — class shares of counted road users as percentages of crossings on that line | dwell time — leave timestamp minus enter timestamp for one track in one zone
FORMULA: car share = (10 / 12) x 100 = 83.3%; dwell time = leave - enter
Q: Why is a directional count from a single line not a statement about the whole junction?
TRAP: Reading time in a zone as pedestrian signal delay.

## T17 · Bologna: integrated control, enforcement and lessons
CORE: ITS worked in Bologna as the delivery mechanism for policy, and the decisive lessons are organisational.
- City: 380,000 inhabitants over 140.85 km squared, with a medieval centre of narrow streets.
- Cisium integrates signal control, access gates, bus priority, 40+ variable message signs and traveller information.
- Stars enforces red lights: camera, police validation, automatic fines; accidents and severe injuries down 45%.
- Scout uses cameras, GPS and number-plate recognition; illegal parking down 55%.
- Lessons: testing and fine-tuning cost more than planned, and maintenance is the underestimated cost.
DEF: Cisium — Bologna's distributed traffic control platform integrating signals, access gates, bus priority, signs and information | Stars — automatic red-light enforcement: junction camera, police validation, automatic fine | Scout — mobile parking enforcement using cameras, GPS position and number-plate recognition
FORMULA: Cisium = signal control + access gates + bus priority + 40+ VMS + traveller information
Q: Describe the Stars enforcement chain and its two reported effects.
TRAP: Budgeting for purchase but not for maintenance and staff capability.

## T18 · The ITS business case: content, structure, governance
CORE: ITS is analysed as engineering and evaluated as projects, never as a business, so no mass market formed.
- Of roughly 2,400 literature hits, business and economics account for only 1.79%.
- The term ITS dates from the 1991 US Intelligent Vehicle Highway Systems Act.
- That programme had six thrusts; the course taxonomy drops Advanced Rural Transportation Systems.
- Framework: content (line of business), structure (how activities interlock), governance (delegation and accountability).
- Critics prefer multicriteria analysis to cost-benefit analysis because ITS investment differs from physical investment.
DEF: business model — the logic of how a business creates and captures value, linking vision to operations | content — the line of business the firm undertakes | governance — delegation of the line of business, division of labour and accountability
FORMULA: 1991 six thrusts = ATMS + ATIS + AVCS + CVO + APTS + ARTS; the course uses five
Q: Name the three framework elements and give one ITS example of a change in each.
TRAP: Presenting a benefit-cost ratio as a business case.

## T19 · ITS for sustainable development in Asia and the Pacific
CORE: ITS is argued as a development instrument, supported by quantified traffic, carbon and economic benefits.
- Urbanisation: 54% of the world is urban, two thirds by 2050, an added 2.5 billion people.
- Korea reports a 15-20% rise in average speed from ITS services.
- Transport accounts for 22% of energy-related CO2 emissions, 74% of it from road.
- DSRC: 5.9 GHz, 10-75 MHz band, 300 m range, for tolling, traffic data and vehicle links.
- Seoul's night buses came from 5 million trips and 30 million smartphone records, reaching 6,079 daily users.
DEF: DSRC — dedicated short range communication, a 5.9 GHz standard for tolling, traffic data and V2X links | V2X — vehicles exchanging movement and hazard information with each other and with infrastructure | C-ITS — cooperative ITS: stations communicating to advise or facilitate actions beyond stand-alone systems
FORMULA: transport share = 22% of energy-related CO2; road share of that = 74%
Q: Give three quantified benefit claims and the region or country behind each.
TRAP: Quoting one country's percentage as a general law.

## T20 · Dhaka: the latecomer advantage and a staged architecture
CORE: A city without legacy ITS can import proven technology and build it in during road construction.
- Latecomer advantage: adopt proven systems, integrate while building, reuse the cellular network.
- Dhaka: about 12 million residents, road about 8% of the area, average speed about 8 km/h.
- Congestion costs about USD 520 million a year; the fleet grows more than 10% a year.
- Modal split 2005: 22% walking, 29% rickshaw, 31% transit, 18% private.
- Plan: find cost-effective problems, name stakeholders and a champion, select service packages, evaluate.
DEF: latecomer advantage — importing proven ITS and integrating it during construction, avoiding trial-and-error costs | service package — a deployment bundle of functions delivering one service that solves one problem | champion — the stakeholder identified to lead and sustain the deployment
FORMULA: deployment = (1) problem areas, (2) stakeholders + champion, (3) service packages, (4) periodic evaluation
Q: Name the three parts of the latecomer advantage and the four deployment steps.
TRAP: Buying technology where maintenance capacity is missing; Dhaka's control room collapsed.

## T21 · Course framing and assessment
CORE: An administrative note only: it fixes the course angle and assessment rules, with no technical content.
- Transport is framed as an intelligent system built on data, digital technology, automation and decisions.
- Slides are the main reference; the study guide holds objectives, planning and assessment rules.
- Regular students work in groups of two to four; distance-learning students work individually.
- Deadlines: register the topic by 19 October, submit the presentation by 26 October.
- Two guest speakers, one industry and one academic; email replies within two to three working days.
DEF: course task — an integrative presentation taking an international view of intelligent transportation | study guide — the official document holding objectives, assessment rules and planning
Q: State the group rules and both October deadlines, including how distance learners differ.
TRAP: Looking for examinable technical content in the course introduction.

## T22 · Pressure-sensitive detectors and weigh-in-motion (WIM)
CORE: Pressure sensors detect vehicles by mechanical force on the road surface, and several of the same sub-types double as weigh-in-motion (WIM) technology.
- Pneumatic tube: a passing vehicle pushes air inside a surface-laid rubber tube, engaging a switch; one tube counts axles, two spaced tubes give speed; cheap but wears fast and can affect driver behaviour.
- Piezoelectric cable: deformation of piezoelectric material in a coaxial cable generates a small charge (friction-sourced charge is triboelectricity instead); reliable, not expensive, but needs a cut into the road surface to install.
- WIM family: piezoelectric cables, capacitance mats, bridge WIM (strain gauges on the bridge structure itself), bending plates (strain gauges) and hydraulic load cells — all measure weight while the vehicle keeps moving.
- Mechanical contact plates are also used to count transit boardings/alightings, not just road axles.
DEF: Weigh-in-motion (WIM) — pressure-based sensors measuring vehicle or axle weight as it passes, without stopping it | Piezoelectric material — generates a small electric charge when mechanically deformed | Triboelectricity — the same charge effect when caused by friction rather than deformation
Q: Why can two pneumatic tubes (or two piezoelectric cables) measure speed when one can only count axles, and which sensor type doubles as a transit boarding counter?
TRAP: Treating all pressure sensors as simple counters — several (piezoelectric, bridge, bending plate, hydraulic) are WIM systems measuring weight, not just presence.

## T23 · AVI/tolling, MaaS, V2I, V2V and UAVs
CORE: Five ITS technology families share one pattern — detect/share a signal, check it, then act or charge on it — applied to tolling, mobility platforms, intersections, inter-vehicle warnings and drone evidence.
- AVI/tolling pipeline: detect, classify, identify; evidence comes from ANPR (plate visibility risk), Tag/DSRC (equipment/compatibility risk) or GNSS+mobile (road-assignment risk); charging models are point, entry-exit, cordon or road-segment.
- MaaS loop: plan, book, pay, adapt; four integration degrees (information, transactions, service offer, public goals); three payment models (per trip, per month, work budget).
- V2I connected intersection: roadside unit, signal controller, vehicles, trusted messages; message types CAM (own state), DENM (hazard event), SPATEM+MAPEM (signal timing/geometry), CPM (perceived objects).
- V2V pattern: share, check (authentic/plausible/private), act; radio families ITS-G5, LTE-V2X and NR-V2X are not mutually compatible; sparse traffic breaks links, dense traffic overloads the channel.
- UAV calibration pipeline: stabilise, track, georeference, validate; worked speed-from-video example gives 54 km/h against a 52 km/h reference (2 km/h error); EU risk categories are open, specific, certified.
DEF: ANPR — Automatic Number Plate Recognition, capture-read-match to an account | EETS — European Electronic Toll Service, one provider settling tolls across networks | CACC — Cooperative Adaptive Cruise Control combining local sensors with shared motion data
FORMULA: UAV speed-from-video: scale = 120 m / 2400 px = 0.05 m/px; distance = 600 px x 0.05 = 30 m in 2 s; speed = 15 m/s = 54 km/h
Q: Walk through the AVI three-step pipeline and name the main uncertainty for each of the three tolling-evidence methods.
TRAP: Assuming a validly signed V2V message is automatically correct — authenticity, plausibility and privacy are three separate checks.

## NUMBERS TO QUOTE
- Construction cost: roughly 1 to 10 million dollars per lane-mile
- Six US highway projects: 1.5-9.4 million dollars per lane-mile
- Incidents' share of peak-period congestion: up to 50%
- One minute of clearance delay: 4-5 minutes of backup
- Highways under construction (Caltrans): about 20%
- London Oyster setup cost: about EUR 300 million
- Oyster daily use: 2.9 million cards and 2.2 million trips per day
- Aalborg parking guidance: 9 car parks, 3,000 spaces, 39 variable message signs
- Aalborg time saved: 7,750 hours per year
- Rome access control: 23 entry points, EUR 2 for non-permit holders
- Rome outcomes: 10-15% less traffic, 6% more public transport use
- One bus of 100 passengers: at least 50 cars at two occupants per car
- Induction loop size: 1.5 m x 1.5 m is a common standard
- Microwave radar: 1-30 cm wavelength, 1 to 30 GHz
- Ultrasonic frequency: 25-50 kHz
- Bologna outcomes: accidents and severe injuries down 45%, illegal parking down 55%
- ITS literature that is business or economics: 1.79% of about 2,400 hits
- Korea speed gain from ITS: 15-20%
- Transport share of energy-related CO2: 22%, of which 74% is road
- Dhaka congestion cost: about USD 520 million a year
- London Congestion Charge: GBP 18 standard daily charge
- Flanders truck charge: CO2 emissions surcharge, in force since 1 July 2026
- EU C-ITS scale example: 525 operational roadside units on the Austrian motorway network, end of 2025
- V2I worked timing example: vehicle 150 m from stop line at 36 km/h arrives before green (15 s); at 27 km/h arrives during green (20 s)
- UAV speed-from-video worked result: 54 km/h vs 52 km/h reference, 2 km/h error
- Floya (Brussels) MaaS app end date: 31 December 2026

## TOP TRAPS
- Equating "intelligent" with autonomous or human-like reasoning.
- Quoting historical case-study percentages as current or universal.
- Reading the capacity-loss bands as fixed proportions of capacity.
- Calling signal pre-emption priority, or optimising vehicles instead of people.
- Treating a correct total count as proof that a detector is accurate.
- Assuming any traveller information improves network performance.
- Treating a benefit-cost ratio as a business case.
- Budgeting for ITS purchase but not for maintenance and staff capability.
