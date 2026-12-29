# Lecture 1: transport system analysis and the four-step model

Source: knowledge/courses/transport-modelling-dl/text/Transport_Modelling__1_Introduction (1).pptx.txt

> Introduction: transportation system analysis, and structure of the traditional 4-step model

## Summary
Introduces the course arc and the traditional four-step transport model, showing how a zoning system, land-use data and coded networks are built into demand and supply inputs. Each of the four stages — trip generation, distribution, modal split and assignment — is defined by what it takes as given and what it produces, and the assignment stage closes the loop because link flows imply travel times that must match those used earlier.

## Key ideas
- Course sequence: introduction → production and attraction (with linear regression) → distribution → mode choice (with discrete choice models) → traffic assignment. The concepts feed one integrated transportation case shared by several first-semester courses.
- Transport system analysis follows Manheim (1979), *Fundamentals of Transportation Systems Analysis*; the model structure follows Ortúzar & Willumsen (2011), *Modelling Transport*, 4th ed.
- Input data exist for a base year and a future year: study-area data, zoning system (e.g. Belgian municipalities; Hasselt and Antwerp are the worked examples), land use (population, number of jobs, degree of urbanisation), transport networks (car, public transport), network attributes (max speed, length, capacity, number of lanes) and level-of-service matrices (travel times, costs).
- Zoning raises three design questions — why zones at all, how large a zone should be, whether all zones are the same size (see [[traffic-zone-guidance-taz-design]]).
- Network and zones must be explicitly connected: each zone has a centroid (blue in the Antwerp example) joined to the network by a connector (green).
- Production model: trips generated in a zone as a function of personal and environmental characteristics; independent of destinations; specified by time period (rush hour or not). A zone can generate trips and also attract them.
- Attraction model: trips attracted to a zone, independent of origin, as a function of employment, retail space and similar characteristics.
- Productions and attractions are trip-ends, not flows. Because departures and arrivals must match over a sufficiently long period, they are balanced before distribution.
- Distribution turns trip-ends into one or more OD matrices (one per motive or person group), coupling i and j by the ease — or resistance — with which the distance between them can be bridged. O = row, D = column.
- Modal split breaks the OD matrices down by mode, given personal characteristics and the available choices.
- Assignment (a route choice model) loads OD movements onto routes using route properties such as resistance; several routes are usually possible even for a single mode, and assignment is normally done separately per mode.
- Assignment produces link flows, hence travel times, which are compared with the times assumed in distribution and modal split to ensure consistency — so several iterations are needed.
- Software in use: TransCAD, Visum, OmniTrans.

## Definitions
- **Production model:** number of trips generated in a zone as a function of personal and environmental characteristics, computed independently of destination.
- **Attraction model:** number of trips a zone attracts, independent of origin, as a function of employment, retail space and similar characteristics.
- **Trip-end:** a production or attraction total; the output of trip generation, before any origin-destination pairing.
- **Balancing:** adjustment of productions and attractions so that total departures equal total arrivals across all zones over a sufficiently long period.
- **OD matrix:** two-dimensional table of trips, rows = origins (O), columns = destinations (D).
- **Modal split:** the distribution of trips over the available modes of transport.
- **Traffic assignment:** loading of OD movements onto network routes on the basis of route properties such as resistance.
- **Zone centroid / connector:** the point representing a zone in the network, and the artificial link that attaches it to the network.

## Formulas and rules
- Consistency requirement behind balancing: Σᵢ Oᵢ = Σⱼ Dⱼ = T over a sufficiently long period; if it does not hold, balance before distribution.
- Stage sequence: generation (Oᵢ, Dⱼ) → distribution (Tij) → modal split (Tij^k) → assignment (Vₐ).
- Feedback rule: assigned link flows imply travel times; compare with those used in distribution/modal split and iterate until consistent.
- Gaps: the slides carry several equations as embedded images (balancing factor, category model, growth-factor forms) that the extracted text does not reproduce; the algebra is recovered in [[lecture-2-production-and-attraction]] and [[chapter-4-trip-generation-modelling]].

## Connects to
- [[chapter-1-introduction-and-transport-planning]] — the book's fuller argument for this structure, and its critics.
- [[lecture-2-production-and-attraction]] — step 1 in detail.
- [[study-manual-transport-modelling]] — where each lecture sits in the schedule and how it is examined.

## Review
- What distinguishes a production from an attraction, and why are both called trip-ends?
- Why must the network and the zoning system be explicitly connected, and what two elements implement the connection?
- Why does the assignment stage force iteration of the earlier stages?
- Which inputs are needed for a base year and which for the future year?
- What does balancing guarantee, and which later stage depends on it?
