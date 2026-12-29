# Traffic Assignment, Part 2: MSA and the Braess Paradox

**Course:** Transport Modelling_DL (4327), 2026-2027
**Source:** recorded lecture, `05 - Lecture 8` (9,386 words)
**Use:** the second user equilibrium algorithm plus the two results that examiners like to ask about in words. MSA is a calculation, Braess is a derivation.

## Recap you must have in your head

- BPR travel time function: `t_a = t0_a * (1 + alpha * (V_a / Q_a)^beta)`.
- Wardrop first principle (user equilibrium): used routes between an origin and destination have **equal** travel time; unused routes may be higher.
- Convergence indicator: `delta = sum T_ijr * (C_ijr - C*_ij) / sum T_ij * C*_ij`, weighted by the traffic on each route and normalised by the total travel cost. Small delta means near equilibrium.
- Two algorithms under user equilibrium: **incremental assignment** and **method of successive averages (MSA)**.

## Method of successive averages

The difference from incremental assignment: you do **not** cut the matrix into 0.4, 0.3, 0.2, 0.1. You assign the **whole matrix** every iteration and then average.

Algorithm:

1. Set all link volumes to zero, so all resistances are free flow resistances.
2. Assign the **complete** matrix by all or nothing assignment onto the current shortest paths. The result is the auxiliary flow `F`.
3. New volume on each link:

```
V_n = (1 - phi) * V_(n-1) + phi * F_n
```

4. Recalculate the cost of every link with the BPR function using the new volumes.
5. Return to step 2 and repeat until the difference between the current and the previous volumes is small, that is until `delta` falls below the threshold.

`phi` is the weight. In MSA `phi = 1 / n` where n is the iteration number: 1 in iteration 1, 0.5 in iteration 2, 0.333 in iteration 3, and so on. In iteration 1, `1 - phi = 0`, so the previous volume is wiped out and `V = F`. In later iterations the past is progressively discounted.

**Frank-Wolfe** is the same scheme with `phi` fixed at 0.5 for every iteration. Because MSA lets `phi` fall with n, the name successive averages: each new volume is an average of what was there and what the assignment now wants.

The lecture states the property clearly: MSA **always converges** to user equilibrium, given a threshold to stop; incremental assignment does not guarantee it.

## Worked example: 2,000 trips, two routes

`C_T = 10 + 0.02 V_T` (town centre), `C_B = 15 + 0.005 V_B` (bypass). True equilibrium from equating the two: 600 and 1,400 at 22 minutes.

| n | phi | Shortest route now | V_T | V_B | C_T | C_B |
|---|---|---|---|---|---|---|
| 1 | 1 | town (10 < 15) | 2000 | 0 | 50.0 | 15.0 |
| 2 | 1/2 | bypass (15 < 50) | 1000 | 1000 | 30.0 | 20.0 |
| 3 | 1/3 | bypass (20 < 30) | 667 | 1333 | 23.3 | 21.7 |
| 4 | 1/4 | bypass (21.7 < 23.3) | 500 | 1500 | 20.0 | 22.5 |
| 5 | 1/5 | town (20 < 22.5) | 800 | 1200 | 26.0 | 21.0 |
| 6 | 1/6 | bypass (21 < 26) | 667 | 1333 | 23.3 | 21.7 |
| 10 | 1/10 | converges | 600 | 1400 | 22.0 | 22.0 |

Notice the **flip-flop**: the shortest route alternates between town centre and bypass from one iteration to the next, while the two costs close in on 22. That is the intended behaviour, not an error.

Stopping: you cannot run 300 iterations on a real network, where one iteration may take ten minutes. So `delta` is relaxed to whatever the study can afford. The lecture quotes 0.001 as typical when you want a strict equilibrium, and 0.1 or 0.01 when you want a usable answer in reasonable time. Two iterations are normally expected in the exam, which is enough for a marker to see that you can apply the weighting.

## Where the methods sit in the bigger picture

| Assumption | Consequence |
|---|---|
| all travellers know network conditions perfectly | **deterministic** assignment: all or nothing, user equilibrium |
| travellers have imperfect knowledge, so randomness enters | **stochastic** (non deterministic) user equilibrium |
| all vehicles assigned in the modelled hour reach their destination within that hour | **static** assignment (all of this course) |
| some vehicles are still on the network from the previous period | **dynamic** traffic assignment |

All or nothing on its own is unrealistic because infinite link capacity never exists, but it remains the building block of every equilibrium algorithm, which is why you must be able to do it.

## Braess paradox

The original network, all links one way, 1,000 vehicles per hour from O to D. Two routes: O-A-D and O-B-D, where `t_OA = 0.01 V_OA`, `t_AD = 15` (constant, many lanes), `t_OB = 15`, `t_BD = 0.01 V_BD`.

Equate the two used routes: `0.01 V_OA + 15 = 15 + 0.01 V_BD`, so `V_OA = V_BD`; with `V_OA + V_OB = 1000` the split is 500 and 500 and the travel time is **20 minutes**.

Now add a new link A-B with a large capacity and a constant time of **7.5 minutes**. Three routes exist: O-A-D, O-A-B-D, O-B-D. At user equilibrium all three used routes must be equal:

```
0.01 V_OA + 15 = 0.01 V_OA + 7.5 + 0.01 V_BD = 15 + 0.01 V_BD
```

From the first and third, `V_OA = V_BD`. Substituting into the middle equation: `0.01 V_OA + 15 = 0.02 V_OA + 7.5`, so `V_OA = 750` and `V_BD = 750`, `V_OB = 250`, `V_AB = 500`, `V_AD = 250`. Every route now costs **22.5 minutes**.

The added link made everybody **worse off**: 22.5 against 20 minutes, with the same 1,000 vehicles. That is the paradox: adding capacity to a network can raise the equilibrium travel time. Reported real cases in the lecture: a link removed in New York City, and a six lane road closed in Seoul. The only practical way to test for it is to run the network in simulation software (Omnitrans, TransCAD, EMME/2 are named) with and without the link, and compare.

## Rebound effect, the second reason road building disappoints

Increasing capacity on an existing link means more lanes, so `Q_a` rises. In the BPR function Q is in the denominator, so travel time falls immediately. But the faster link attracts traffic, `V_a` rises, and the travel time climbs back towards where it was. The intended reduction in travel time is partly or wholly eaten. The lecture calls this the **rebound effect** and pairs it with Braess as the two reasons why new road infrastructure does not automatically improve conditions. Capacity expansion by adding lanes is therefore the same argument as induced demand, expressed through the BPR function.

## Where students lose marks

- Applying the 0.4/0.3/0.2/0.1 split inside MSA. That is incremental assignment; MSA assigns everything each time.
- Using `phi = 0.5` for every iteration and calling it MSA. Constant 0.5 is Frank-Wolfe.
- Arithmetic slips in the table: recompute `C_T` and `C_B` from the two functions rather than copying intermediate costs. With `V_T = 1000`, `10 + 0.02 * 1000` is 30, not 40.
- Mixing volumes across the two routes so that they no longer sum to 2,000.
- In Braess, forgetting that the **new** link carries 500 vehicles, part of both the first and third route, and that conservation gives `V_OA = V_AD + V_AB`.
- Claiming Braess means all new roads are bad. It means you must test the network, not assume the improvement.
