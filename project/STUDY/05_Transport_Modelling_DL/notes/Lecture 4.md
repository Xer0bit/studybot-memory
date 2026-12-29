# Trip Distribution 2: The Gravity Model

**Course:** Transport Modelling_DL, 2026-2027
**Source:** recorded lecture, `05 - Lecture 4` (6,504 words)
**Use:** exam only, 100 per cent of the mark, closed book, online, pass at 10/20, non-programmable calculator allowed. Expect one numerical part (cost function, base matrix, cost band) and one discussion part (advantages, sparsity, external zones).

## The borrowed physics

Newton's law: the force of attraction between two bodies is proportional to the product of their masses and inversely proportional to the square of the distance between them,

`F = G * (m1 * m2) / d^2`

The gravity model replaces masses with measures of trip activity and distance with a measure of separation, and estimates a constant.

| Attempt | Form | What it adds |
|---|---|---|
| 1, 1955 | `Tij = alpha * (Pi * Pj) / Dij^2` | production of both zones as mass proxies, centroid to centroid distance, `alpha` to estimate |
| 2 | `Tij = alpha * (Oi * Dj) / Dij^n` | attraction replaces the second production; exponent `n` ranges from **0.6 to 3.5**; two parameters |
| 3 | `Tij = alpha * Oi * Dj * f(cij)` | distance replaced by a generalised cost and a deterrence function |

Attempt 1 was too simplistic because a zone that produces many trips need not attract many. Attempt 2 fixes the asymmetry: `Oi` is production from `i`, `Dj` attraction to `j`. Attempt 3 is the rigorous version used in practice.

Cost (deterrence) functions:

| Form | Expression | Parameters |
|---|---|---|
| Exponential | `f(cij) = exp(-beta * cij)` | `alpha`, `beta` |
| Power | `f(cij) = cij^(-n)` | `alpha`, `n` |
| Combined | exponential times power | `alpha`, `beta`, `n` |

As cost rises, `f(cij)` falls, so fewer trips go between the zones. Exponential and power fall monotonically for every `beta` shown (the graph reads `-1`, `-0.01`, `-0.3`). The **combined** function is a skewed bell: it rises while trip cost is between 0 and about 10 minutes, then falls sharply after that threshold. Very short trips are not penalised, slightly longer ones are tolerated, beyond about ten minutes deterrence bites.

So the numerator carries attraction and the cost function carries deterrence, and the balance of the two produces the matrix.

## What cost means

`cij` is a generalised cost, not necessarily money: distance only, travel time only, monetary cost only, or a linear combination of the three. The lecture's graph expresses cost in minutes, so the monetary part has been converted to time. The matrix is also called the **skim matrix**, the **level of service matrix** or the cost matrix; the names are interchangeable and all mean zone to zone cost.

## Constrained form

The proportionality constant is replaced by two balancing factors:

`Tij = Ai * Oi * Dj * f(cij) * Bj`

`Ai` is the origin specific balancing factor, `Bj` the destination specific one (growth factors in Lecture 3, balance factors here). Both margins are enforced, so you iterate exactly as in Furness: set all `Bj = 1` and update `Ai`, then set all `Ai = 1` and update `Bj`, until convergence. The gravity model as taught is therefore **always doubly constrained**, which is its main disadvantage.

## The worked example

Given: exponential cost function with `beta = 0.10`; cost matrix in minutes (`c11 = 3`, `c12 = 11`); target productions and attractions from stage 1; total trips 1,962.

1. Convert every cost into a cost function value: `f(c11) = exp(-0.10 x 3) = exp(-0.3) = 0.74`. Continue for all cells and sum the matrix: the total cost function value is **5.71**. He confirms the arithmetic in answer to a student: `e` is about 2.718 and `2.718^(-0.30) = 0.74`, so use the `exp` key and not 2.7.
2. Build the base matrix from the cost function, since there is no observed OD matrix. `cell ratio = total trips / total f(cij) = 1962 / 5.71 = 343.6` trips per unit of cost function value, then `t11 = 0.74 x 343.6 = 254.39`. Repeat for every cell; those numbers form the base matrix whose totals are the comparison.
3. Iterate as in the doubly constrained growth factor model, `Ai = Oi(target) / row sum` then `Bj = Dj(target) / column sum`, alternating. Four complete iterations were run, with acceptance defined as a **maximum 1 per cent** difference between computed and target row and column totals. The ratio of target to computed is the check to quote.
4. Cost band question. "Total trips by cost interval" means: use the **cost matrix** to find which cells fall in the band, then add those cells of the **final predicted matrix**. Worked band 1 to 4 minutes: `c11 = 3` is in the band, giving `t11 = 156.09`; the other cell he places in the band gives `t12 = 203.40`; the answer reported is `359.9` trips. The method is what matters: locate cells on the cost matrix, sum trips on the final matrix.

## Advantages and disadvantages

**Advantages**

- It is built on the cost function, so it responds to the transport system. Remove a bus route between two zones and travellers shift to car or taxi, the cost rises and the model cuts the trips between those zones. The growth factor model cannot do this, which is why this is the model for policy work and long term planning.
- **No base matrix is required.** Only the cost matrix plus the productions and attractions from stage 1.

**Disadvantages**

- It is always doubly constrained, so it needs iterative solution rather than one calculation.
- Three parameters to estimate with the combined form, and `n` is bounded to 0.6 to 3.5.

## Practical considerations

**Sparsity.** A 500 zone study area gives a 500 x 500 matrix, about **250,000 cells**. With around **2.5 million** peak period trips the average cell holds only about **10 trips**, and the distribution is very uneven: residential to high employment pairs carry many, most carry few, some are structurally zero.

**Zeros propagate.** Any factor times zero stays zero. In his example a row with target 460 has a base sum of only 50 because of zeros; after 10 iterations cell 2 to 2 has grown to 388.1 while every other cell in the row is still zero, and after 20 iterations the 460 is reached with the rest still zero. Add a single trip to cell 2 to 4 and the same iterations give 339 for 2 to 2 and about 119 for 2 to 4. One added trip reorganises the matrix, so the base matrix must be right: errors propagate, they do not average out.

**The same hazard applies here,** since the gravity base matrix comes from the cost function: a very low cost gives a very high `f(cij)` and an implausibly large cell, while a very high cost (200 minutes appears in the example) gives an `f(cij)` near zero and a cell that stays near zero forever.

**External zones.** Trips with one or both ends outside the study area are handled separately: **E to I**, external to internal, trips entering the city, and **E to E**, external to external, trips passing through the study area on its roads without starting or ending in a modelled zone. Cost based models are questionable for these because the cost matrix has no proper cost for an outside zone, but they must be included, otherwise the study area is an island and the congestion they cause at assignment is understated.

**Intra-zonal trips.** With centroid to centroid distance, the cost from zone `i` to itself is **zero**, which maximises `f(cij)` and dumps a wrong, oversized share on the diagonal. Use average observed travel time within the zone, or cost, or another deterrence parameter. For very large study areas the practice is to ignore intra-zonal trips, leaving the diagonal of both matrices at zero.

## Typical exam question shapes

1. Write the three successive formulations and say what each adds.
2. Compute `f(cij)` for a cell with `beta = 0.10` and cost 3 minutes, then that cell's trips given 1,962 trips and a total cost function value of 5.71.
3. Given a cost matrix and a cost band, compute the trips in that band from the final matrix.
4. Compare growth factor and gravity models on policy sensitivity and data requirement, and explain with the zeros example why base matrices must be checked.

## Where students lose marks

- Dropping the minus sign in `beta`, so deterrence grows with cost.
- Dividing the wrong way when building the base matrix: total trips over total `f(cij)`, then that ratio multiplies each `f(cij)`.
- Reading the cost band off the trip matrix. The band is defined on the cost matrix.
- Saying the gravity model needs a base OD matrix. It needs a cost matrix; the base matrix is derived from it.
- Ignoring external external trips because they touch no zone, or reporting a diagonal computed with distance as cost.
