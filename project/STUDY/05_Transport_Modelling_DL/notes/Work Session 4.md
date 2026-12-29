# Work Session 4: Modal Split and Discrete Choice Recipes

**Course:** Transport Modelling_DL (4327), 2026-2027
**Source:** work session, `05 - Work Session 4` (3,909 words)
**Use:** two exam recipes, simultaneous distribution plus modal split with a gravity core, and a sequential modal split with a logit model. The session opens by insisting it is the **simultaneous** method, not the sequential one.

## Recipe 1: simultaneous distribution and modal split

**Given.** Two zones A and B, cost function values for **car** and for **bike** for all four cells (already computed from the mode specific deterrence functions), which are the skim matrices. Target productions and attractions summing to **150**, already balanced.

**Asked.** The distribution matrix, then the car matrix and the bike matrix.

**Method.**

1. **Aggregate the modes.** Add the car and bike cost value in each cell to get a single combined matrix. You now have a plain gravity problem and no longer carry modes.
2. **Total the cost matrix**: sum all four cells, 3.90441 in this exercise.
3. **Trips per unit of cost value**: `150 / 3.90441 = 38.42`.
4. **Base matrix**: multiply each cell of the combined cost matrix by 38.42.
5. **Doubly constrained iterations** on the base matrix: origin factors, then destination factors, alternately, until the largest difference from target is under 1 per cent. The lecture states the exam will not need more than three iterations.
6. **Disaggregate to modes**, cell by cell, using the original mode specific values:

```
T_car(i,j) = T(i,j) * f_car(i,j) / ( f_car(i,j) + f_bike(i,j) )
T_bike(i,j) = T(i,j) - T_car(i,j)
```

For example, the A to A cell of the final matrix holds 71.05 trips; multiply by the car share of that cell to get the car trips and give the remainder to the bike. Doing this for all four cells produces two 2x2 matrices that add up to the total matrix.

**Why aggregate first.** The question that comes up in the session: could you not run two base matrices, one per mode? No, because the productions and attractions you are given are **totals for all modes**; the trip generation stage never distinguished car from bike. Only after distribution can the total be split, and the split uses the mode specific cost values.

**Trap list.** Running the iterative process separately per mode and then discovering the two matrices do not sum to the target matrix. Forgetting to sum the modes, which leaves you with two under filled matrices. Using the combined value in the split formula instead of the per mode values, which gives shares that do not sum to one. Carrying too few decimals through the iterations. Reporting the base matrix as the final matrix before the 1 per cent test is met.

## Recipe 2: logit modal split (sequential)

**Given.** Three alternatives, car, taxi and bus. Utility specifications:

```
U_car  = alpha_car  + beta_park * PARK + beta_tt_car * TT_car
U_taxi = alpha_taxi + beta_tt_taxi * TT_taxi
U_bus  = 0            (reference alternative)
```

with `alpha_car = 1`, `alpha_taxi = 2`, `beta_park = +2`, and a negative coefficient on travel time of the order of `-0.11` for car. PARK is a dummy: 1 if parking is available at the destination, 0 otherwise. TT in minutes.

**Asked.** (a) A person travelling to the city centre, car and taxi both 15 minutes, parking available nearby: the probability of choosing each alternative. (b) The same, with no parking at the city centre.

**Method.**

1. Insert the scenario into the utilities. With parking available, `PARK = 1`:

```
U_car = 1 + 2*1 - 0.11*15 = 1.35
U_taxi = 2 - 0.11*15 = 0.35
U_bus = 0
```

2. The quoted answer in the session is 0.715 car, 0.124 taxi, 0.159 bus. Those three numbers are reproduced exactly by `U_car = 1.5` and `U_taxi = -0.25`, that is by time coefficients of `-0.10` on car and `-0.15` on taxi. So the slide's worked answer uses those values. Use the coefficients printed on your own copy and carry them consistently, the method is what is being marked.
3. Exponentials and the logit formula, which is the same denominator for all three:

```
exp(1.5) = 4.482   exp(-0.25) = 0.779   exp(0) = 1.000   sum = 6.261
P_car  = 4.482 / 6.261 = 0.716
P_taxi = 0.779 / 6.261 = 0.124
P_bus  = 1.000 / 6.261 = 0.160
```

Check that they sum to 1. You can also get the last one as `1 - P_car - P_taxi`.
4. Part (b): set `PARK = 0`, so `U_car = 1 + 0 - 1.5 = -0.5`:

```
exp(-0.5) = 0.607   exp(-0.25) = 0.779   exp(0) = 1.000   sum = 2.386
P_car = 0.254   P_taxi = 0.327   P_bus = 0.419
```

Car falls, taxi rises, and the bus becomes the most likely alternative, which is the qualitative point the exercise is making: removing the parking supply shifts demand to taxi and bus.

5. **Applying probabilities to a matrix.** Because no person characteristics appear in the specification, the same probabilities apply to every trip in the study area. With 100 trips: 71.5 car, 12.4 taxi, 15.9 bus. Multiply the cell of the distribution matrix by the probability to obtain one matrix per mode. Any scenario can be tested the same way, for example a new road that cuts the 15 minutes, which raises the car probability.

**Trap list.** Reading the sign of a coefficient backwards. Travel time must reduce utility, park availability must raise the utility of car, so `beta_park` is positive. Using one denominator per alternative instead of the shared sum. Reporting utilities as probabilities. Forgetting that `U_bus = 0` because it is the reference alternative, then trying to "estimate" it. Applying the probabilities to a matrix that is not per mode, so the three mode matrices do not sum to the total. Mixing this sequential recipe into the gravity exercise above.

## Where the marks are

The session repeats the exam rule: the approach matters, not the last decimal. Show the aggregation, the factor, the iteration, the split formula, the utility equations, the exponentials and the normalisation, and label the units. A small arithmetic slip in a correctly structured answer costs little; a missing step costs a lot.
