# ATIS and smart cities: turning traffic data into advice, and cities into coordinated systems

Source: knowledge/courses/intelligent-solutions-in-transportation-dl/text/ATIS.pdf.txt

> Static information helps form a plan. Dynamic information helps respond to change.

## Summary
A two-part lecture. Part 1 treats ATIS as a supply chain from observation to advice, then asks what happens to the network when everyone acts on it. Part 2 moves to smart mobility — dimensions, the seven-layer stack, and cases (SFpark, Suica/Oyster, Rio, Santander, Singapore). The theme: information changes behaviour, and changed behaviour can help or hurt the network.

## Key ideas
- ATIS and ATMS are coupled: ATIS informs route, mode or departure-time choice; ATMS manages the network through signals, incident response and control. Both change traffic conditions, so their effects must be assessed together — an ATIS that shifts demand is doing traffic management by other means.
- Collection options and weaknesses: helicopter observation (timeliness?), inductive loops (fixed-location coverage only), transponders with roadside units (needs equipment), phones, GPS and drones (variable coverage and quality). They coexist and complement each other.
- The supply chain: collect data → fuse sources → add useful meaning → deliver to the traveller → market the information. Data need interpretation before they are a service; fusion and meaning are where value is created or lost.
- Static information (routes, maps, schedules) supports planning; dynamic information (conditions, live schedules, incidents, roadworks, weather, parking) supports response.
- Three trip phases: before (plan, via web/phone/TV), during (adapt, in vehicle or station), after (review); personal devices unbundle information from fixed locations.
- Information flows both ways: advice outward, reports inward — explicit (calls, incident reports) and implicit (location, speed, toll records).
- The route-choice example is the core warning. A has capacity 60 and demand 70; B capacity 40 and demand 30 — excess 10. If 30 drivers switch, the allocation is 40/60 and excess rises to 20; if 10 switch it is 60/40 with excess zero. Undifferentiated advice concentrates demand on the alternative and makes the network worse.
- Adoption is not monotonic in benefit: the deck's simulation (Florian) plots travel time for equipped and unequipped drivers against the percentage equipped, and the two diverge. **Gaps:** the curve is a diagram only — no axis values, crossover point or data are given.
- Five quality-and-fairness issues: value and price, quality and cost, equity and privacy, safety and trust (distraction, misleading advice), and network performance (do individual choices improve or worsen congestion).
- Smart-city dimensions: mobility (movement of people and goods), economy, environment, governance and living. "Connected" describes infrastructure and exchange; "smart" describes what the city does with them — as in the flooded-street chain from weather data to road closure to updated advice.
- Smart-mobility responses map onto challenges: congestion → information, coordination and demand management; parking and freight → availability information and better allocation; weak transit or active travel → integrated planning; safety and environment → monitoring and sustainable choices; space and maintenance costs → more efficient use of existing resources.
- The stack has seven layers: physical infrastructure and mobility; digital infrastructure that collects and communicates; APIs as agreed interfaces; IT storing data; operational technology/ITS for operations and prediction; smart adaptation adjusting resources to demand. An API is an interface, not a database: the app requests parking availability and the API returns agreed fields (central garage: 12 spaces).
- Cases: **SFpark** measures occupancy, compares it with goals, publishes information and adjusts prices; **Suica** is prepaid e-money for transport and shopping, **Oyster** a TfL card with top-up and auto top-up; **journey planning** (Citymapper, Moovit) must include connections and the first/last leg; **shared mobility** separates bike sharing, car sharing (Zipcar) and ride booking (Lyft).
- **Rio de Janeiro**: 30 city agencies feeding one operations centre, with Waze and Moovit observations as complementary inputs. **Santander**: about 10,000 sensors.
- **Singapore**: automated MRT with distance-based fares, a contactless e-purse, map-based wayfinding, parking signs and TMC messages with dynamic alternatives; operationally, video and radar observation, 24/7 tunnel monitoring and fibre-optic heat detection; for accessibility, B-signals that cut bus waiting and Green Man Plus, giving eligible pedestrians more crossing time after a card tap.

## Definitions
- **ATIS:** the collection, fusion, interpretation and delivery of information supporting pre-trip and en-route travel decisions.
- **Static information:** planned, slowly changing information such as routes, maps and schedules.
- **Dynamic information:** current conditions — traffic, real-time schedules, incidents, roadworks, weather, parking availability.
- **API:** an agreed software interface through which one system requests data or functions from another; not the database itself.

## Gaps
- The ATIS adoption/travel-time graph has no axis values, sample size or model parameters.
- The stack diagram is labels without quantitative relationships.

## Connects to
- [[introduction-to-ist]] - ATIS as one of the five functional areas, and the traveller-information slides of the opening lecture.
- [[apts-advanced-public-transport-systems]] - the transit version: pre-trip, in-terminal and in-vehicle information.
- [[its-sustainable-development-asia-pacific]] - open data, Open APIs and the Seoul bus app as the same supply chain.

## Review
1. Draw the ATIS supply chain and say at which stage data become a service.
2. In the two-route example, why does sending 30 drivers to B increase excess demand, and what allocation is correct?
3. Distinguish static from dynamic information, and place each in the trip frame.
4. Why is "connected" not the same as "smart"?
5. Name the seven stack layers and the difference between an API and a database.
