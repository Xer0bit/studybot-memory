# Shortest Path: Dijkstra's Algorithm

**Course:** Transport Modelling_DL (4327), 2026-2027
**Source:** recorded lecture, `05 - Lecture 7` (9,034 words)
**Use:** every assignment method needs the shortest path first. This lecture supplies the algorithm and one fully worked table, which is the most likely place for an exam error.

## Why this lecture exists

All or nothing assignment and user equilibrium both start from the same question: which path from origin to destination has the least resistance? On a two route toy network you can see it. On a real network with thousands of links you cannot, so an algorithm is needed. Both assignment methods take the shortest path as their building block; the difference is only what happens afterwards.

Recap of the graph: **nodes** (vertices) and **edges** (links), each edge carrying a **weight**. On a road network the weight is distance or travel time, and when it is travel time it is the **free flow travel time**, the minimum time with no traffic interaction.

## Why the obvious rule fails

The slide states the intuitive rule: start at the start node, find the shortest link to another node, repeat until you reach the end. On the lecture's small graph this gives A-B-C-D-E-F: 3 + 2 + 3 + 3 + 2 = **13** units. But A-B-E-F costs 3 + 5 + 2 = **10** units. Greedy link by link selection picks the cheapest next link and misses the globally shortest path. Hence the algorithm.

## Dijkstra, 1956

Edsger Dijkstra, Dutch computer scientist, published the method in 1956. It solves the **single source shortest path problem**: you must know the origin, and the algorithm returns the shortest path from that origin to **every** other node. It is used far outside transport, and Google Maps solves exactly this problem, with link travel times either historical or updated in real time (which is why the suggested route can change mid journey).

## The six steps, as stated in the lecture

1. Mark all nodes unvisited, and place them in the unvisited set.
2. Assign to every node a tentative distance: **zero for the initial node**, infinity for all others.
3. For the current node, consider all of its unvisited neighbours and calculate their tentative distances **through** the current node.
4. Compare the newly calculated distance with the currently assigned one and keep the smaller.
5. When all unvisited neighbours of the current node have been considered, mark the current node **visited** and remove it from the unvisited set. A visited node is never checked again. If the destination node is now visited, stop.
6. Otherwise select the unvisited node with the **smallest** tentative distance, make it the current node and go back to step 3.

## The worked table (nodes A to H)

Notation: a distance with a subscript, `8A`, means "8 units, arriving from A". The visited node in each row is boxed. Infinite means no known connection yet.

| Row | Current | B | C | D | E | F | G | H |
|---|---|---|---|---|---|---|---|---|
| 0 | A | 8A | 2A | 5A | inf | inf | inf | inf |
| 1 | C | 8A | 2A | 4C | 7C | inf | inf | inf |
| 2 | D | 6D | visited | 4C | 5D | 10D | 7D | inf |
| 3 | E | 6D | visited | visited | 5D | 10D | 6E | inf |
| 4 | B | 6D | visited | visited | visited | 10D | 6E | inf |
| 5 | G | visited | visited | visited | visited | 8G | 6E | 12G |
| 6 | F | visited | visited | visited | visited | 8G | visited | 11F |
| 7 | H | all visited, stop | | | | | | 11F |

Mechanics worth watching: at row 2, D is reached from A at 5A, but through C it is 2 + 2 = **4C**, which is smaller, so the label is replaced. At row 3, E is reached from D at 4 + 1 = 5, better than 7C. At row 4, F through B would be 6 + 13 = 19, worse than 10D, so nothing changes: **you only overwrite when the new value is smaller.** At row 4 there is a tie, B and G both at 6, and the lecture takes B because of alphabetical order; taking G changes nothing in the answer.

## Reading the answer back

The subscript is the entire path. From H the label is `11F`, so the last link is F-H. F is `8G`, so G-F. G is `6E`, so E-G. E is `5D`, so D-E. D is `4C`, so C-D. C is `2A`, so A-C. Shortest path **A-C-D-E-G-F-H, total 11**. For A to F you stop at the F column: `8G`, hence A-C-D-E-G-F = 8. For A to B: label `6D`, D is `4C`, C is `2A`, so A-C-D-B = 6, beating the direct link of 8.

A compact alternative presentation uses three columns only: vertex, shortest distance from A, previous vertex. For example B: 3, previous vertex D. It gives the same information but needs continuous updating, so the full table above is safer in an exam.

## Connecting zones to the network

Stages one to three work at **zonal level**; assignment works at **network level**. The connection is the centroid plus a **dummy (connecting) link** to the nearest network node, possibly several nodes. All traffic leaving a zone enters through those dummy links. This is why the assignment stage can use the OD matrix from the previous stages at all.

## Where students lose marks

- Overwriting a label with a **larger** value. Only the smaller value survives.
- Continuing to expand a node that is already boxed. Visited means finished, never revisit.
- Forgetting that the source label is `0` at the origin, not the distance to the first neighbour.
- Losing the subscript, which destroys the backtracking and therefore the path, even when the distance is right.
- Reporting only the total distance when the question asks for the path.
- Assuming the algorithm needs the destination specified up front. It computes one origin to all nodes; the destination only tells you when to stop early.
