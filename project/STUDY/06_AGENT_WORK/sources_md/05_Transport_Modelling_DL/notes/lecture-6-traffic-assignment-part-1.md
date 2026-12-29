# Lecture 6: traffic assignment – part 1

Source: knowledge/courses/transport-modelling-dl/text/Transport_Modelling__6_Traffic_Assignment_part_1.pptx.txt

> All trips between an origin-destination pair are allocated on the shortest path that connects this origin and destination

## Summary
Introduces Step 4 of the 4-step model, traffic assignment, starting from shortest-path search on a graph, the BPR resistance function, Wardrop's first principle of equilibrium, and two assignment algorithms: All-or-Nothing and Incremental Assignment (a first approach toward equilibrium assignment, with Method of Successive Averages named as the second).

## Key ideas
- The 4-step model is restated: Step 1 Generation (production & attraction), Step 2 Trip distribution, Step 3 Transport mode choice (modal split), Step 4 Traffic assignment.
- An example reference to the "Transport model Flanders" is used to motivate traffic assignment.
- Two types of traffic assignment are named for this part: All-or-Nothing and User equilibrium. Both depend on first finding the shortest path between an origin and a destination.
- A graph is defined as nodes/vertices plus edges; a small example graph with nodes A–F and edge costs (values 3, 2, 3, 5, 3, 2 appear on the example edges) illustrates the shortest-path problem.
- All-or-Nothing assignment: all trips between an OD pair are allocated to the single shortest path connecting that OD pair (no split across alternative routes).
- Key notation introduced: number of trips from i to j via route r; volume on link a (trips per unit of time); capacity of link a; travel time on link a; and a resistance function.
- The BPR (Bureau of Public Roads) function is named as the resistance function used to relate link travel time to link volume and capacity, with default parameter values referenced in the slide (the explicit BPR formula and its default α/β parameter values are shown as slide graphics, not as extracted text).
- Wardrop's 1st principle (1952) assumes all travellers have full knowledge of network resistances and perceive them identically. Under this assumption, traffic distributes itself across the network's links so that no traveller can reduce their own travel resistance by switching routes.
- Consequence of Wardrop's 1st principle: all used routes between an OD pair have the same (minimum) travel resistance, while any unused route between that OD pair has a higher travel resistance.
- A worked example contrasts a bypass route around a city centre with a route through the town centre, each governed by its own cost function; the equilibrium condition requires that for positive flows on both routes, their travel resistances must be equal, and this equality plus a total-flow constraint is used to solve for the equilibrium split (exact cost functions and solved split values are shown only as slide graphics).
- Because closed-form solutions are generally not available for realistic networks, the slides state that algorithms are needed, and that any proposed solution must be verified to be stable and to converge to Wardrop's equilibrium.
- Two algorithms for equilibrium assignment are named for the course: Incremental Assignment (IA) and Method of Successive Averages (MSA); only IA is developed in this part.
- Incremental Assignment procedure: split the total trip (OD) matrix into a sequence of proportional matrices (a typical example split given is [0.4, 0.3, 0.2, 0.1]); apply an All-or-Nothing assignment for each increment in turn; update link costs after each increment before assigning the next.
- Incremental Assignment disadvantages: it does not necessarily converge to Wardrop's 1st equilibrium, and once volumes are loaded in a given increment they are not revisited/decreased in later increments ("incorrect" volumes are not updated).
- Incremental Assignment advantages: it is easy to program, and the sequential loading can be interpreted as mimicking how traffic jams build up during peak hours.
- Worked example: 2000 trips are split into 4 increments of [0.4, 0.3, 0.2, 0.1], giving 800, 600, 400 and 200 trips respectively; new link costs are recalculated after each increment. The example demonstrates that this does not converge to the correct (Wardrop) equilibrium, though using smaller increments can bring the result closer to a correct solution.

## Definitions
- **Shortest path:** path between an origin and destination node with minimum total resistance/cost; starting point for every assignment type covered.
- **Graph:** a network represented as nodes/vertices and edges (links) connecting them.
- **All-or-Nothing assignment:** all OD trips are loaded onto the single shortest path, with no diversion to other routes.
- **BPR (Bureau of Public Roads) function:** the named resistance (volume-delay) function relating a link's travel time to its volume and capacity.
- **Wardrop's 1st principle:** under full knowledge and identical perception of network resistances, traffic self-distributes so no traveller can reduce their resistance by switching routes; all used routes between an OD pair then share the same (minimum) resistance, while unused routes have higher resistance.
- **Incremental Assignment (IA):** equilibrium-seeking algorithm that loads the OD matrix in successive fractional increments, re-All-or-Nothing-assigning and updating link costs after each increment.
- **Method of Successive Averages (MSA):** named as the second equilibrium assignment algorithm for this course; not developed in this part's extracted content.

## Formulas and rules
- Notation: trips i→j via route r; volume on link a (trips per time unit); capacity of link a; travel time on link a — used as inputs to the (unspecified in text) BPR resistance function with stated default parameter values.
- Wardrop equilibrium condition (as stated): for an OD pair with positive flow split between two routes, their resistances are equal; an unused route's resistance exceeds the resistance of any used route.
- Incremental assignment increments example: total matrix split by factors [0.4, 0.3, 0.2, 0.1]; for a 2000-trip example this gives loads of 800, 600, 400, 200 in sequence, each followed by an All-or-Nothing assignment and a link-cost update.

## Gaps
- The explicit BPR function formula and its default parameter values (shown on slide 7) are rendered only as equation graphics in the source; the extracted text preserves the surrounding labels but not the formula itself.
- The algebraic working of the bypass-vs-town-centre equilibrium example (slides 9–11), including the two routes' specific cost functions and the solved equilibrium flow split, is presented as slide graphics/equations not captured in the text extraction.
- The graph example on slide 5 (nodes A–F, edge values 3/2/3/5/3/2) is diagram-only; the exact edge-to-node mapping is not recoverable from the extracted text, only the set of edge-cost numbers.
- Method of Successive Averages (MSA) is named as the second equilibrium algorithm for the course but is not explained in this file — presumably covered in a later part.

## Connects to
- [[chapter-10-traffic-assignment]] — fuller treatment of equilibrium assignment, route choice, and the logit/correlation issues shared with mode choice.
- [[lecture-5-transport-mode-choice]] — Step 3 (mode choice) that precedes Step 4 (traffic assignment) in the 4-step model.
- [[lecture-4-distribution-gravity-models]] — upstream step whose OD matrix becomes the input trip table for assignment.

## Review
- State Wardrop's 1st principle and its two consequences for used vs. unused routes.
- Why must algorithmic solutions to traffic assignment be checked for stability and convergence?
- Walk through the Incremental Assignment procedure for a 2000-trip example split as [0.4, 0.3, 0.2, 0.1].
- List the advantages and disadvantages of Incremental Assignment, and explain why smaller increments improve the result.
