# Traffic Assignment, Part 1: All or Nothing and User Equilibrium

**Course:** Transport Modelling_DL (4327), 2026-2027
**Source:** recorded lecture, `05 - Lecture 6` (10,171 words)
**Use:** stage four of the four step model, described in the lecture as the most difficult stage. Formulas here are exam material.

## Definition and inputs

Traffic assignment loads the origin destination matrices onto the road network and returns, for **each link**, the traffic volume in the modelled time period.

Inputs: one OD matrix **per mode** (from modal split) and one **network per mode** (car network, public transport network, bicycle network).

Output: link volumes, usually expressed as a **V/C ratio**, vehicle over capacity, also written VOC. Green means volume below capacity, yellow and orange mean close to it, red means at or over capacity. Capacity is the number of vehicles a link can accommodate per hour; roughly **1,800 to 2,000 vehicles per hour per lane**, and it rises with the speed limit of the road.

Time period is decided **before** any modelling: a morning peak OD matrix gives peak hour volumes, an all day matrix gives all day volumes. You cannot mix the two.

## Graph language you must use

- **Node** (vertex): a junction or a zone connector.
- **Edge** (link): the road between two nodes, carrying a **weight**, which is the resistance: distance or travel time, normally free flow travel time.
- **Route**: a combination of links from origin to destination. A route is not a link.
- **Centroid and dummy link**: zones live on a different layer from the network. The zonal centroid is joined to a network node by a **dummy link** (also called connecting link), which carries no real travel time. All trips from the zone enter the network through it. This connects the zonal layer of the first three stages to the network layer.

## All or nothing assignment

Definition: **all trips between an origin destination pair are allocated to the shortest path** connecting them.

Assumption: every link has **infinite capacity**, so no congestion develops and the shortest path never changes. Free flow behaviour, and the intuition of a driver who knows the network is empty.

Worked check from the lecture: two routes from A to F. Route A-B-C-D-E-F costs 3 + 2 + 3 + 3 + 2 = 13 units; route A-B-E-F costs 3 + 5 + 2 = 10 units. The 1,000 vehicles that want A to F all use A-B-E-F. The other route carries nothing. 
The weakness: capacity is never infinite. Speed limits, incidents and a queue at an exit ramp all remove effective lane capacity, so travel time must depend on volume.

## The BPR resistance function

The link resistance function, also called the Bureau of Public Roads function or travel time function:

```
t_a = t0_a * ( 1 + alpha * ( V_a / Q_a )^beta )
```

- `t0_a` free flow travel time, the **minimum** time on the link, a function of distance and speed limit. You can never travel faster than this.
- `V_a` volume on the link, vehicles per unit time.
- `Q_a` capacity of the link, same unit.
- `V_a / Q_a` the V/C ratio.
- `alpha`, `beta` calibration parameters per link; the lecture quotes defaults `alpha = 0.5` and `beta = 4`.

Expanded, it is the free flow time plus free flow time multiplied by a congestion term. If volume is zero the second part vanishes and `t_a = t0_a`. As soon as vehicles appear the travel time rises, and once V/C passes 1 it rises very fast. Because `V_a` is unknown before assignment, the function forces an **iterative** procedure: assign, find volumes, update times, reassign.

## Wardrop first principle (user equilibrium), 1952

Assumption: **all travellers have full knowledge of network resistance and perceive it identically**. Strong, but needed.

Statement: traffic distributes itself so that **no traveller can reduce travel resistance by choosing a different route**. Consequences:

- all **used** routes between an origin and destination have the **same** resistance;
- **unused** routes may have a higher resistance.

## Solving a small network: two routes

Town centre route `C_T = 10 + 0.02 V_T`, bypass `C_B = 15 + 0.005 V_B`, total `V = 2,000`. Equate the two used routes and add the conservation equation:

```
15 + 0.005 V_B = 10 + 0.02 V_T
V_B + V_T = 2000
```

Substituting `V_T = V - V_B` gives `V_B = 0.8 V - 200`, which only has meaning for positive volumes, so `V` must exceed `200 / 0.8 = 250`. At `V = 2000`: `V_B = 1400`, `V_T = 600`, and both costs equal **22 minutes**.

Check: `10 + 0.02 * 600 = 22` and `15 + 0.005 * 1400 = 22`.

## Convergence measure (delta)

For large networks you cannot equate routes by hand, so you compute a weighted gap:

```
delta = sum over i,j,r of T_ijr * ( C_ijr - C*_ij )  /  sum over i,j of T_ij * C*_ij
```

`T_ijr` trips from i to j on route r, `C_ijr` cost of that route, `C*_ij` cost of the least cost route between i and j (the equilibrium cost), `T_ij` total trips. Small delta means used routes have nearly equal cost. Set a threshold and stop when delta falls below it.

## Incremental assignment

1. Split the total matrix into **proportions**: typically 0.4, 0.3, 0.2, 0.1.
2. All or nothing assignment of the first proportion.
3. **Update link costs** with the BPR function using the volumes now on the links.
4. Repeat for the next proportion, adding volumes to the existing ones.

Worked on the same two route network with 2,000 trips:

| Increment | Trips | Route chosen | V_T | V_B | C_T | C_B |
|---|---|---|---|---|---|---|
| 0 | 0 | none | 0 | 0 | 10.0 | 15.0 |
| 1 (0.4) | 800 | town centre | 800 | 0 | 26.0 | 15.0 |
| 2 (0.3) | 600 | bypass | 800 | 600 | 26.0 | 18.0 |
| 3 (0.2) | 400 | bypass | 800 | 1000 | 26.0 | 20.0 |
| 4 (0.1) | 200 | bypass | 800 | 1200 | 26.0 | 21.0 |

Final answer 800 and 1,200 against the true equilibrium of 600 and 1,400, with costs 26 against 21. Delta = `800 * (26 - 21) / (2000 * 21) = 0.095`, far above any acceptable threshold. The method is easy to program and shows how queues build up in the peak, but the result is **not** a converged Wardrop equilibrium. Smaller increments, for example ten of 0.1, do better.

## Where students lose marks

- Swapping volume and capacity in the BPR fraction, or using a positive `beta` for travel time inside a utility.
- Forgetting that `t0` is a **minimum**: adding a congestion term to distance instead of to time.
- Equating the two route cost functions but forgetting the second equation `V_B + V_T = V`.
- Reporting an incremental assignment result as if costs were equal on both routes. They are not, and the lecture says so.
- Assigning the whole matrix in one go under incremental assignment, or applying the proportions inside MSA (that is the next lecture).
