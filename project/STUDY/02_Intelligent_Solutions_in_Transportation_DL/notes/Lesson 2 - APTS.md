# Lesson 2 - APTS

**Course:** Intelligent Solutions in Transportation_DL, 2026-2027
**Source:** recorded lecture, `Les2_APTS` (about 14,000 words)
**Use:** advanced public transportation systems in note form, for the written evaluation.

## The question it answers

How does ITS improve public transport? First establish what is wrong with public transport: "if I don't understand your problem, I don't know how to improve it". The frame is level of service parameters, which double as the data points an ITS is built around.

## Level of service parameters

| Parameter | Meaning in the lecture |
|---|---|
| Cost | at $20 a ride students and poorer groups will not use the best transit in the world |
| Travel time | it must beat the car; what counts is **total journey time** origin to destination, including **first mile and last mile** |
| Reliability | a bus scheduled at 9:00 is there at 9:00 |
| Comfort | clean, seated, not crushed |
| Safety and security | safety of vehicle and environment; security is not feeling endangered on board or at the station |
| Accessibility | ease of use and of reaching the platform, usability for mobility impaired people; an unreachable stop makes the service useless |

The order changes with the individual, the city and the authority. First and last mile are the legs between home or office and the stop, depending which end you start from.

## Why public transport struggles

Structural, not national: the issues apply to rich and poor cities.

- **Financially cash poor**, subsidised just to run from A to B, which is why private services appeared and either died or succeeded.
- **Not known for innovation**: De Lijn, the Flemish bus company, is named. Smart people, technology not easily adopted.
- **Public sector dominated**, exposed to political pressure (an extra line to make votes count) and to strikes. Dutch "staking" is vocabulary you need; another strike was announced for 9 October.
- **Poor public image**: transit is "for poor people", so people will not use it even where service is excellent. Also poor service, unreliability, overcrowding, poor information, safety and security.
- **First and last mile safety**: a perfect service is useless if reaching the stop means risking your life.
- **Not market oriented**, so no effort to capture riders; information not on time; **intermodal connections not obvious** even where they exist; low density land use leaving areas under-covered.

## Where is my bus

The biggest bus problem is knowing where the bus is: five, ten, twenty minutes away, or never. That decides when you leave and whether a train or taxi is better today. The second is **how many are on board and where they get on and off**, that is **boarding and alighting**.

- **Headway keeping:** maintaining a set interval between two buses on the same origin to destination. Without it, twenty buses arrive with five passengers, then one bus with twenty.
- **Bus bunching:** buses converging into a platoon, what headway keeping exists to prevent.

## What APTS delivers

Operator side: operational efficiency, lower cost (no large bus on an empty route), **fleet productivity**, **labour productivity**, route planning, **preventive maintenance** before the oil expires.

Customer side: travel time **and** reliability (a 10 minute trip that takes 15 minutes half the time is not a 10 minute service), headway control, green light and **traffic signal priority**, connections within and between modes, security, static and dynamic information, **electronic fare payment**.

## Fleet management and AVL

Fleet management bundles locating the fleet, communicating with it, counting passengers, monitoring safety and giving drivers a terminal. The core is the **AVL (automated vehicle location)** system, computer based vehicle tracking.

- **GPS**, the current default.
- **Signposts with odometer interpolation**: point to point beacons identifying the bus at signposts 1, 2, 3, translated into a map position.
- **Ground based radios**, older.
- **Dead reckoning**: position and direction estimated from the known network, for tunnels and closed spaces.

Data goes from vehicle to control centre, with feedback to the driver through a **mobile data terminal**, now embedded in the on-board unit rather than the old panel where drivers pressed F1 to F4 at each stop. Three AVL challenges: **expensive**, though falling from GPS units the size of a laptop to two centimetres; **time consuming** to customise and embed; and hardest, **unacceptable to drivers**, who read it as big brother monitoring. Drivers used to be "the king", free to stop for a sandwich regardless of schedule or passengers, so they must be nudged. His conclusion: technology gets easier every year, the human problem does not.

## Software, run cutting and service analysis

**Run cutting** divides the service day among drivers, who have human and legal limits on hours: the 24 hour service is split into shifts with optimised handover points, plus driver scheduling, vehicle assignment and training. Formerly done on a very large sheet of paper.

**Transfer connection protection** is a guaranteed connection: feeder in at 9:05, next out at 9:07, the connection holds and the passenger completes the chain by 9:45. Like flight connections, where one hour at a very large airport such as Istanbul is close to a guaranteed miss.

**Itinerary planning** offers the best connections, respecting preferences (a connection too tight is not offered), with text and now visual directions, including which level to go up to transfer.

**Service based analysis** is the fixed line problem. A fixed line between A and B costs from a couple of hundred thousand to millions regardless of use. At **30 percent full** the bus is **70 percent empty** and money is lost, but the line still runs. Method: find over- and under-utilised routes, remove redundant lines, replace them with **flexible or paratransit lines**. In the worked corridor occupancy runs 80, 70, 70 and only 20 percent on the outer section: cut the weak section, keep the strong axis, run small feeders from minor towns, operated privately, Uber-like, by shared vans or pre-booked "Bell bus" concepts. Hence also the claim that a **100 passenger bus removes at least 50 cars** at two people per vehicle: a congestion argument, not a profit one, since the service is subsidised.

**Communication and GIS.** Communication carries voice and data between vehicles and operation centres and is the precondition for **preemption**, telling the signal control centre that a vehicle approaches. Constraints: spectrum cost, no standardisation between countries, frequency policy, third party data of uncertain accuracy. **GIS** answers who needs what, from where to where, when: if a handful want a bus at 7:00 and a hundred at 8:00, the short leg may suit a bike, e-scooter, stepper or autonomous pod, and demographic layers show where stops must be accessible, lit and child friendly.

## Counting passengers: the tap out question

**Automatic passenger counters** count boarding and alighting, are location equipped, cut the cost of ridership data and remove human error; a small random percentage of trips is force checked to validate.

Comparison: **tap in and tap out** (London, Netherlands) against Belgian **tap in only**. Habit and resistance aside, the reason is **fixed against variable fare**: London needs the exit point for a distance based fare, Belgium uses flat or **zonal** fares where one price covers any trip inside a zone. The cost is missing alighting data, which overcrowding control needs to send the right size of bus.

Operators infer alighting: 20 boarded, assume 15 to 20 got off, tempered by observed capacity, though a bus nominally holds 100 and at peak the count and the crowding do not match. Cameras and AI counters are cheap, but this is Europe: privacy law forbids filming passengers without consent, and safety cameras may not be repurposed for counting. Information quality stays the weak link: "I could be as bad as a guess by a random number".

## Signal priority versus preemption

- **Signal priority** works within normal operation: the bus arrives, the signal goes green, ideally first. It can be given in advance from the control centre, using GPS to predict arrival a kilometre out and turning the light green before the bus stops.
- **Signal preemption** interrupts normal operation: every other direction goes red except the movement the emergency vehicle needs.

Priority serves buses and trams for level of service and emergency vehicles because seconds decide outcomes. It scales from **local intersection** (controller talks directly to the bus), to **street level** (AVL predicts the trajectory and transmits to signals on the route), to **network level**.

The side effect is the analytical core. Holding green for the bus stops the cross street: congestion is removed on the corridor and created on the cross street, and on a main bus route the cross traffic may never get through. Bus lanes do not solve it, since buses share the same at grade network. The answer is not construction, which ITS exists to avoid, but **global data collection** plus simulation: decide how often and how long to change signals from observed flows by time of day, tested on a **digital twin** with real data and users. Rule of thumb: **maximise persons per hour, not vehicles per hour**. Benefit: lower travel time, better reliability for buses. Negative impact: cross street delay.

## Traveller information

A transit system is only as good as the information it gives potential users. Data goes to a central system for analysis at helicopter view, then back to travellers, control centres and fleets by website, email, television, handheld device and phone.

1. **Pre-trip**, before leaving home: service information, schedule, itinerary, which platform or stop, then real time and multimodal information. Most valuable for multimodal journeys, where the gap kept between modal shifts is a risk decision.
2. **In terminal or wayside**: which stop, how many waiting, when the bus comes, on video monitors and **variable message signs** connected to live databases.
3. **In vehicle**: all stops and stations announced, transfer possibilities, points of interest, on monitors, phone or tablet. This is inclusion: it serves visually impaired passengers, people unfamiliar with route or language, and everyone on a crowded bus whose view outside is blocked.

The language argument: Belgium has two names for most cities (Antwerp and Anvers, Leuven and Louvain, Ghent and Gand, Liège and Luik, Namur and Namen), announcements were historically monolingual, and a traveller changing in Brussels can miss a connection asking twenty people which name belongs to which city. Airport and international stations now announce in Dutch, French and English. Ease of communication is part of level of service.

## Fares and payment

- **Cash and tokens**: simplest, most widely used, but most expensive to process, exposed to fraud and fake notes, unsafe for drivers, needing collection infrastructure and bank pick-ups.
- **Paper and magnetic strip tickets**: expensive to print, labour intensive, stock treated like currency, fraud prone, and the strip is wiped by magnetic interference.
- **Smart cards**: secure data transfer, no physical connection for contactless, more validation points so less fraud, high reliability, no card jammed in a reader. The user pays: an Oyster card cost an extra **five pounds** even for one trip.

The direction is to drop dedicated cards for the **bank card**: NFC enabled and tied to a unique identity, so tap in and tap out charges the same as an Oyster without top-up, with contractual arrangements between card schemes and the operator covering a customer with no funds. London has moved to contactless bank cards.

**Fare dodging**: hard barriers and gates, which obstruct legitimate users and cost a lot in mechanical maintenance as gates open and close all day, or trust everyone plus random checks and fines. Japan is cited as a high trust society where gates stay open.

Stated goals: lower the operational cost of fare collection, increase revenue and ridership, increase automation and security, improve data capability, with balance protection, auto load and theft protection as customer benefits. The undeclared goal is **data**: an identified subscription user beats an anonymous kiosk ticket because demographics and trip patterns allow far more optimisation, and anonymised data can lawfully be sold to marketing companies. Multi-application cards point the same way: a national ID with an NFC chip that is also a debit card, a payment card and an identity document.

## What to do with this

For the evaluation: name the level of service parameter, name the system, state the data it needs, state the cost and the side effect, state how you would measure success. Every system here has a side effect, which separates analysis from description: priority shifts congestion to the cross street, tap out data collides with privacy and zonal fares, AVL collides with driver trust, cameras collide with consent. For the closed book exam: the six parameters, the two priority rules and their difference, the three information categories, the AVL technologies, and the definitions of headway keeping, bus bunching and transfer connection protection.
