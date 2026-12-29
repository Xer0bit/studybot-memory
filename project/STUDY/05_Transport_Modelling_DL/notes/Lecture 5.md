# Transport Mode Choice (Modal Split)

**Course:** Transport Modelling_DL (4327), 2026-2027
**Source:** recorded lecture, `05 - Lecture 5` (4,819 words)
**Use:** stage three of the four step model. Every exam question on modal split is a calculation, so learn the two routes (simultaneous and sequential) as procedures.

## Where this stage sits

Stage three answers: **which vehicle did the individual use to travel from zone i to zone j?** The lecture uses three names for the same stage, transport mode choice, trip mode choice and modal split (the transcript says "model split" throughout; the correct term is modal split). Previous stages produced a single total matrix; this stage has to break that total into one matrix per mode.

Two families of method:

| Family | What happens | Tool |
|---|---|---|
| Simultaneous distribution and modal split | distribution and modal split in one combined step, second and third stage merged | gravity model with one cost function per mode |
| Sequential distribution and modal split | distribute first, then split | discrete choice model (random utility) |

## Simultaneous: one cost function per mode

In the plain gravity model the deterrence function was `exp(-beta * Cij)`. Here `Cij` is replaced by the mode specific travel time `TTij`, and a mode specific constant is added:

```
f_ij(mode) = k_mode * exp(-beta_mode * TT_ij)
```

Values given in the lecture: car `k = 0.8`, `beta = 0.05`; bike `k = 1.5`, `beta = 0.178`. These were calibrated on the observed shares of car and bike in the study area, they are not derived in the lecture.

Why two curves matter: the bike curve is **steeper**. At long travel times the bike cost value collapses towards zero, so almost no bike trips are distributed between those zones, while the car curve is flatter and keeps a usable value. So instead of one curve you now carry one curve per mode.

The procedure:

1. Build a **cost function matrix per mode** (car matrix, bike matrix).
2. **Sum the modes cell by cell** to get one combined cost matrix. You are back to the gravity problem you already know.
3. Apply the **doubly constrained growth factor (updating) technique** to the combined matrix: base matrix = total trips / sum of cost values multiplied into each cell, then iterate row and column factors until production and attraction targets are met within tolerance.
4. **Disaggregate** each final cell back to modes using the mode specific cost values of that cell:

```
trips_car(i,j) = T(i,j) * f_car(i,j) / ( f_car(i,j) + f_bike(i,j) )
```

5. The remainder is bike. The two matrices then sum to the total matrix.

## The worked example in the lecture

Two zones A and B. Productions 100 (A) and 80 (B); attractions 75 (A) and 105 (B); total 180. Interzonal times equal in both directions for both modes, so the matrix is symmetric. Cost values read off the curves: A to A car 0.7059, bike 0.61598; A to B car 0.623, bike 0.10387. Summed matrix total 4.079 (the lecture also reads 4.097 and 4.09 at different points, use whichever appears on your sheet). Base matrix uses `180 / 4.097` as trips per unit of cost value, multiplied into each cell. Then doubly constrained iterations until the largest difference is within 1 per cent. Finally, for each cell, `53.88 * 0.7059 / (0.7059 + 0.61598)` gives the car trips and the rest are bike.

Note the arithmetic check: `0.8 * exp(-0.05 * 5) = 0.623`, which reproduces the A to B car value. The A to A value 0.7059 corresponds to a shorter intrazonal time. Do not try to re-derive the functions inside the exam, take the skim values as given and use them consistently.

## Sequential: random utility and the logit model

Random utility theory assumes the individual derives utility from each alternative and chooses the one with the **highest utility**. Utility has three groups of arguments:

- **person characteristics**: age, gender, income, driving licence, education, full time or student status;
- **alternative specific characteristics**: flexibility of car, access and egress walk for bus, number of transfers, travel time per mode, cost or fare, fuel;
- **trip characteristics**: distance, trip purpose (work, shopping, other).

Utility specification per mode, with an error term for everything the modeller cannot observe:

```
U_car  = alpha_car  + beta_income * income + beta_tt * TT_car  + error
U_bus  = alpha_bus  + beta_transfers * transfers + beta_tt * TT_bus + error
```

Only **differences** in utility matter, so one alternative is taken as the reference and its alternative specific constant is set to zero. The error terms are assumed Gumbel distributed across individuals, which yields a closed form:

```
P(i) = exp(U_i) / sum over j of exp(U_j)
```

This boxed equation is the **multinomial logit** model (MNL), one functional form among several discrete choice models. The denominator never changes, only the numerator.

Sign check before you compute: travel time and travel cost coefficients must be **negative**, transfers negative, income either sign.

Demonstration in the lecture: a high income traveller, one bus transfer, car 15 minutes, bus 30 minutes gives utilities 2 (car), 1 (bus), 0.5 (bike) and probabilities 0.628, 0.231, 0.140. Add 5 to all three utilities and they become 7, 6, 5.5, yet the probabilities are unchanged. That is the proof that only utility differences enter, and the reason a reference alternative can be set to zero.

## Where students lose marks

- Forgetting to **sum** the mode cost matrices before running the doubly constrained iterations. The targets 180, 75 and 105 are totals for all modes, not per mode.
- Splitting with `f_car` alone instead of `f_car / (f_car + f_bike)`, so the mode matrices no longer add up to the total.
- Mixing the two families: a utility equation belongs to the sequential method only, never inside the gravity updating loop.
- Reporting probabilities that do not sum to 1, or a positive coefficient on travel time.
- Quoting a mode share without saying which matrix cell it refers to. The share is cell specific because the cost values are cell specific.
