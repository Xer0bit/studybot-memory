# Work Session 5: Traffic Assignment Recipes (Incremental and MSA)

**Course:** Transport Modelling_DL (4327), 2026-2027
**Source:** work session, `05 - Work Session 5` (10,489 words)
**Use:** the two user equilibrium algorithms worked on one small network. This is the closest rehearsal you get for the assignment question, so reproduce both tables once by hand.

## The network and demand

| Link | Travel time function |
|---|---|
| A to C | `1 + 0.001 V` |
| C to E | `2 + 0.01 V` |
| B to D | `1 + 0.001 V` |
| D to C | `3.4 + 0.001 V` |
| D to E | `11.5` (high capacity, constant) |
| E to X | no resistance given, treat as 0 |

All links one way. Demand: **A to X = 100 vehicles per hour**, **B to X = 500 vehicles per hour**.

Routes: A to X has only one, A-C-E-X. B to X has two, B-D-C-E-X and B-D-E-X. Where only one route exists all traffic goes on it, there is nothing to choose.

## Recipe A: incremental assignment, proportions 0.4, 0.3, 0.2, 0.1

1. **Split the demand**: A to X gets 40, 30, 20, 10; B to X gets 200, 150, 100, 50.
2. **Iteration 1, all volumes zero**, so every cost is the constant term: A-C-E-X = 1 + 2 = 3; B-D-C-E-X = 1 + 3.4 + 2 = 6.4; B-D-E-X = 1 + 11.5 = 12.5. Shortest for B to X is B-D-C-E-X.
3. **All or nothing assignment** of the first proportion: 40 on A-C-E-X, 200 on B-D-C-E-X. Link volumes: AC 40, CE 240, BD 200, DC 200, DE 0.
4. **Update costs** with the BPR functions: A-C-E-X = `(1+0.04) + (2+2.4) = 5.44`; B-D-C-E-X = `1.2 + 3.6 + 4.4 = 9.2`; B-D-E-X = `1.2 + 11.5 = 12.7`.
5. **Repeat** with the next proportion, adding to the volumes already there.

| Iter | Assigned AX / BX | Route used | V_AC | V_CE | V_BD | V_DC | Cost AX | Cost B-D-C-E | Cost B-D-E |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 40 / 200 | C-E route | 40 | 240 | 200 | 200 | 5.44 | 9.2 | 12.7 |
| 2 | 30 / 150 | C-E route | 70 | 420 | 350 | 350 | 7.27 | 11.3 | 12.85 |
| 3 | 20 / 100 | C-E route | 90 | 520 | 450 | 450 | 8.29 | 12.5 | 12.95 |
| 4 | 10 / 50 | C-E route | 100 | 600 | 500 | 500 | 9.10 | 13.4 | 13.0 |

**Result**: all 500 vehicles from B to X end up on B-D-C-E-X, costing 13.4, while B-D-E-X would cost 13.0 and carries nothing. The two used and unused routes have not converged, which is the known limitation. If more traffic had to be assigned, the next increment would switch to the bypass, but the matrix is exhausted.

## Recipe B: method of successive averages, same network

1. **Iteration 1**: all volumes zero, same shortest paths, but assign the **whole** matrix, no proportions: A to X 100, B to X 500 on B-D-C-E-X. `phi = 1/1 = 1`, so `V = F`; the previous volume is wiped out. Link volumes: AC 100, CE 600, BD 500, DC 500, DE 0. Costs 9.1, 13.4, 13.0.
2. **Delta check** for the B to X pair: least cost `C* = 13.0`,

```
delta = [ 500*(13.4 - 13.0) + 0*(13.0 - 13.0) ] / [ 100*9.1 + 500*13.0 ]
      = 200 / 7410 = 0.027
```

3. **Iteration 2**: the shortest B to X route is now B-D-E-X at 13.0, so `F` puts all 500 there. `phi = 1/2`:

```
V = (1 - 0.5) * V_previous + 0.5 * F
```

A-C-E-X: `0.5*100 + 0.5*100 = 100`. B-D-C-E-X path: `0.5*500 + 0.5*0 = 250`. B-D-E-X path: `0.5*0 + 0.5*500 = 250`. Link volumes: AC 100, CE 100 + 250 = 350, BD 250 + 250 = 500, DC 250, DE 250. Costs: 6.6, 10.65, 13.25 as listed in the session. Delta rises to about 0.109; that first rise is normal for MSA.
4. **Iteration 3**: `phi = 1/3`. B-D-C-E-X: `250*2/3 + 500*1/3 = 333.3`; B-D-E-X: `250*2/3 + 0 = 166.7`. So DC 333.3, DE 166.7, CE 100 + 333.3 = 433.3.
5. Continue to **iteration 6**, where delta falls below **0.01** and the two B to X route times are within a minute of each other (13.08 and 12.48 in the session's table). More iterations shrink the gap further. The lecture's point: after the initial wobble, delta falls monotonically, which is the property that makes MSA reliable.

## Trap list

- **Splitting the matrix inside MSA**, or assigning the whole matrix inside incremental assignment. That single confusion is the most common error.
- Using `phi = 0.5` every iteration in MSA. Constant 0.5 is Frank-Wolfe.
- **Shared links.** BD and CE carry the sum of the route volumes that use them. In iteration 2 of MSA the BD link carries 250 + 250 = 500. Counting a route's volume twice on the shared approach is what produces the slightly high 13.25 for the bypass route; recompute `1 + 0.001*500 + 11.5 = 13.0` and state your link volumes, the marker follows the method.
- Forgetting that A to X has a single route, so no choice, no equilibrium, all of it always goes through AC and CE.
- Assigning to the shortest path from the **old** costs after updating volumes. Costs first, then choice.
- Delta without the weights: it is `T_ijr (C_ijr - C*_ij)` in the numerator and `T_ij C*_ij` in the denominator, using the **least cost** for each origin destination pair, not the average.
- Reporting a solution as converged when delta is 0.1. State the threshold you are working to.
