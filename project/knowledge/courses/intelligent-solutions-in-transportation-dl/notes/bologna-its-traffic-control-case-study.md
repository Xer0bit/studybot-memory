# Bologna: an integrated traffic control platform, red-light enforcement and parking enforcement

Source: knowledge/courses/intelligent-solutions-in-transportation-dl/text/civitas-case-study-intelligent-transport-systems-bologna.pdf.txt

> Intelligent transport system (ITS) instruments can provide concrete and efficient solutions to many traffic problems.

## Summary
A CIVITAS case study (27 September 2012) on how Bologna used ITS as the delivery mechanism for mobility policy, not as a showcase. Three measures carry the story: the Cisium platform integrating signals, access gates, bus priority and information; Stars, camera enforcement of red-light running; and Scout, GPS-and-camera enforcement of illegal parking. The outcomes (45% fewer accidents and severe injuries; 55% less illegal parking) come with candid lessons on maintenance, testing effort and acceptance.

## Key ideas
- Context drives the technology: 380,000 inhabitants over 140.85 km², a medieval centre of narrow streets and porticoes that remains the focus of public life. Cramped space plus high demand produces pollutant emissions, fine particulate matter above acceptable levels, and conflict between users.
- Policy frame: the Urban Traffic Master Plan (June 2007) targets circulation, road safety, pollution and noise, and energy savings. ITS is described as fundamental to implementing it — regulation and enforcement are the instruments.
- Programme frame: Bologna took part in **CIVITAS MIMOSA** (2008–2012) with Funchal, Gdansk, Tallinn and Utrecht — 69 activities across five cities. Bologna ran 19 measures with five partners, cost €6,596,648.12, requested EC contribution €4,071,283.59.
- **Cisium** is the integrating layer: "an integrated platform in a distributed environment called the Cisium traffic control centre" that connects the municipality's ITS systems, controls most traffic lights within a metropolitan scope, and aims at optimal real-time traffic management.
- Stated functionalities: centralised signal control through sensors and signal equipment; integration with limited-traffic-zone and bus-lane gates; integration with the real-time bus control centre for prioritisation; information through more than 40 variable message signs; real-time traffic information by web, SMS, email, GPS and car navigation.
- What it does with inputs: receives online data from sensors, calculates dynamic variation of signal phases and bus prioritisation, and uses congestion or accident events to generate redirection routes and suggest alternatives to car use — Park & Ride, cycle paths.
- Congestion detection uses a new algorithm based on modified data from the bus control centre and the traffic lights; a statistical database shows traffic evolution and actual permit use in limited traffic zones, feeding back into access policy.
- Implementation was as much organisational as technical: fine-tuning traffic models, evaluation, a dissemination campaign, software refinement, testing and bug fixing, and configuration of cartography, signal topology, indicators, subsystem integration, VMS and bus travel times. Bologna was the first Italian city to supply traffic data to Google.
- **Stars** (red-light enforcement): a camera in a protective housing at the junction detects red-light running; photographs go to the municipal police, officers validate, then fines are sent automatically and images retained for legal complaints. Reported effect: better code compliance, and accidents plus severe injuries down **45%**.
- **Scout** (parking enforcement): cameras with GPS help police fine vehicles parked illegally on bus routes — photograph, automatic number-plate recognition and fine activation, with an on-board GPS fix so position can be established and disputed fines defended. Reported effect: illegal parking down **55%**, less congestion, better bus regularity.
- Lessons: the measures are complex in software; the system records data types that are not always comparable; testing and fine-tuning cost more money and time than scheduled; the control centre took long analysis and algorithm development.
- Internal capability is not substitutable: internal personnel's daily work cannot be replaced by consultants, and local technicians repeatedly supplied the logical solution to the software company because they knew the traffic context.
- Maintenance is the underestimated cost: maintaining systems and on-street equipment is resource-demanding and indispensable over the system's life; Bologna created a dedicated department for all ITS installations, a major contribution to success.
- Acceptance is a design constraint: the municipality had to consider social acceptance of both policies and ITS, creating a dialogue among differing views, with political support decisive.
- Transferability needs coverage of a large part of the network, and the cost/benefit ratio is favourable; copying cities must handle communication, since fines are easily read as revenue-raising.
- Next steps: stronger integration and geographic analysis with business-intelligence tools, to plan "with more scientific criteria". Extending Stars is desired but risky — up-scaling could challenge acceptability and damage the municipality's reputation, an open political question.

## Definitions
- **Cisium:** Bologna's distributed traffic control centre platform integrating signal control, access gates, bus priority, VMS and traveller information.
- **Stars:** the automatic red-light enforcement system — junction camera, police validation, automatic fine issuance.
- **Scout:** the mobile parking enforcement system using cameras, GPS positioning and automatic number-plate recognition.

## Connects to
- [[introduction-to-ist]] - Rome's access control is the same measure family; Bologna adds the platform and enforcement detail.
- [[its-business-case-business-model-framework]] - maintenance, testing effort and acceptance are exactly the costs a business case must carry.
- [[atis-and-smart-cities]] - traveller information, VMS and data sharing with a mapping provider.

## Review
1. What problem does Cisium solve that separate systems could not, and name four of its functionalities.
2. Describe the Stars enforcement chain and its reported effect on accidents and severe injuries.
3. How does Scout establish the position of a parked vehicle, and why does that matter legally?
4. Which two lessons concern organisational capability rather than technology?
5. Why is up-scaling Stars described as a risk?
