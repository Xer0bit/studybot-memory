# Lecture 4: trip distribution with gravity models

Source: knowledge/courses/transport-modelling-dl/text/Transport_Modelling__4_Distribution_part_2 .pptx.txt

> The number of trips between 2 points is determined by the distance between those points

## Summary
Introduces the gravity family of distribution models: trips between i and j proportional to the trip ends and to a deterrence function of the cost of separation. Covers the historical sequence of specifications, the balancing factors that turn the model into a singly or doubly constrained one, the worked calibration procedure, and the practical pathologies — sparse matrices, external zones and intrazonal trips.

## Key ideas
- The model starts from Newton's law of universal gravitation; Casey (1955) proposed a first, deliberately simple form which the lecture labels too simplistic, and two further generalisations followed.
- The general form makes flows proportional to origin and destination trip ends and to a deterrence function f(cij) of the cost of separation — a generalised function of cost with one or more parameters.
- The deterrence function describes the relative willingness to make a trip as a function of travel cost. Cost may be expressed as distance, travel time, monetary cost, or a linear combination of these.
- Three standard deterrence functions: exponential, power, and combined (power times exponential). They differ in how well they reproduce the short-trip and long-trip ends of the observed trip length distribution.
- Single and double boundary conditions are handled by replacing the proportionality constant α with a set of balancing factors, which are interdependent and therefore require iteration — exactly the Furness logic.
- Procedure for a doubly constrained gravity model: set all Bⱼ = 1 and update Aᵢ; then use those Aᵢ to update Bⱼ; continue until convergence.
- Worked example in the slides: cost function exponential with β = 0.10 and a cost (skim) matrix in minutes; tolerance 1% against target trip ends; after four complete iterations the target/calculated ratios are all below the 1% threshold.
- The lecture stresses the order of operations: first build a matrix of cost-function values, then derive a base matrix by applying a growth-factor step based on total trips and the total cost-function value (a cell ratio), then iterate rows and columns. The base matrix is only the comparison basis; the iterations must reach the row and column targets.
- Trip length frequency distribution: the fitted matrix is read back against the original cost matrix and trips are summed into cost intervals (1–4, 4.1–8, 8.1–12, 12.1–16, 16.1–20, 20.1–24 min).
- Advantages: the policy relevance lies entirely in the cost function; no base matrix is required. Disadvantage: the calculations.
- Sparseness: with 500 zones (250 000 cells) and 2.5 million peak trips, the average cell holds ~10 trips, and many cells hold far fewer — observed matrices are mostly zeros.
- Zeros are not benign: adding a single trip to a zero cell (t₂₄) changes the matrix produced after ten iterations, showing how ill-conditioned the adjustment is when the prior matrix is sparse.
- Errors in the original data propagate into the predicted matrices.
- External zones: a model that depends on cost or distance is questionable for external-external and external-internal trips; the solution is to treat these trips separately.
- Intrazonal trips: only centroid costs enter, which is a rough approach.

## Definitions
- **Gravity model:** synthetic distribution model in which Tij is proportional to Oᵢ, Dⱼ and a deterrence function of the cost between i and j.
- **Deterrence (cost) function:** decreasing function of travel cost expressing the relative willingness to make a trip.
- **Skim matrix:** matrix of travel costs (times, distances, generalised costs) between all zone pairs, extracted from the network model.
- **Base matrix:** the first, unconstrained matrix built from cost-function values and a global growth factor; the starting point of the row/column iterations.
- **Trip length (time) frequency distribution:** number of trips falling in each cost or distance interval.

## Formulas and rules
- Casey's original form: Tij = α PᵢPⱼ / dij², with P population and α a proportionality factor.
- General gravity model: Tij = α Oᵢ Dⱼ f(cij).
- Deterrence functions: f(cij) = exp(−βcij) (exponential); f(cij) = cij^(−n) (power); f(cij) = cij^n · exp(−βcij) (combined).
- Balanced form: Tij = Aᵢ Oᵢ Bⱼ Dⱼ f(cij); with Aᵢ = 1/Σⱼ BⱼDⱼf(cij) and Bⱼ = 1/Σᵢ AᵢOᵢf(cij).
- Relaxation: set Bⱼ = 1 for all j, solve Aᵢ; use the Aᵢ to solve Bⱼ; iterate to convergence.
- Worked example parameters: exponential deterrence, β = 0.10, cost in minutes, stop at ≤ 1% deviation from target trip ends, achieved after 4 complete iterations.
- Cost-interval reporting: sum modelled trips over the cells whose skim cost falls in each interval.

## Connects to
- [[lecture-3-distribution-growth-factor-models]] — the growth-factor family this replaces when no base matrix exists.
- [[chapter-5-trip-distribution-modelling]] — derivation from entropy maximisation, calibration of β, tri-proportional fitting.
- [[work-sessions-distribution-exercises]] — four-zone doubly constrained gravity exercise and trip length frequency construction.

## Review
- Write the three deterrence functions and say which part of the trip length distribution each fits badly.
- Why must the balancing factors be computed iteratively rather than in one pass?
- What is the role of the base matrix, and how is it obtained before the first iteration?
- How do you convert a fitted OD matrix into a trip length frequency distribution?
- Why are external and intrazonal trips singled out as practical problems?
