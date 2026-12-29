# Trip Distribution 1: Growth Factor Models

**Course:** Transport Modelling_DL, 2026-2027
**Source:** recorded lecture, `05 - Lecture 3` (10,465 words)
**Use:** exam only, 100 per cent of the mark, closed book, online, pass at 10/20, non-programmable calculator allowed. The doubly constrained method is the most likely long calculation in the paper.

## Where we are

Stage 1 fixed the totals `Oi` and `Dj` and said nothing about where trips go. **Trip distribution** fills the cells of the OD matrix, coupling each trip to an origin destination pair.

| Family | Used when | Basis |
|---|---|---|
| Growth factor models | a historical OD matrix exists | scale the observed matrix by factors |
| Gravity model | no previous distribution exists | Newton's law of gravitation analogue |

The gravity model is Lecture 4. Notation first, because it carries through:

- `tij` is an entry of the **base** year matrix, `Tij` of the **forecast** year matrix.
- `i` is always origin, `j` always destination (attraction).
- `Oi = sum over j of tij`, varying the column and holding the row, so `O1 = t11 + t12 + ... + t1z`.
- `Dj = sum over i of tij`, varying the row and holding the column, so `D1 = t11 + t21 + ... + tz1`.
- If balanced, `sum(Oi) = sum(Dj)`. If not, **balance in stage 1 first**; balancing belongs to trip generation, not distribution.

## What growth factor models do

You hold the base year OD matrix and apply factors to its entries to get the forecast matrix. Historical information is necessary.

**Advantages.** Simple. It preserves the **observed trip pattern**: if zone 1 sent 50, 100 and 200 trips to zones 2, 3 and 4, it sends 60, 120 and 240 after a factor of 1.2, so the trend survives and only the numbers scale.

**Limitations.** It depends heavily on the observed pattern, so base matrix errors are carried forward. It does not consider changes in travel cost: build a road or install a toll and the method cannot react, because cost appears nowhere. So it is unusable for policy studies such as a new mode, and valid only for **short term** planning, two to three years. Using last year's matrix to forecast 2030 is wrong, since growth factors change every year.

## 1 Uniform growth factor model

`Tij = tau * tij` for every cell, one factor for the whole matrix:

`tau = (total trips in forecast year) / (total trips in base year)`

Worked: forecast total 1,962 and base total 1,635 give `tau = 1962 / 1635 = 1.2`. Every base cell is multiplied by 1.2: 5 becomes 6, 250 becomes 300. Row totals scale identically, so the forecast matrix reproduces the forecast productions provided the base matrix was consistent. Both totals are already known from stage 1.

## 2 Singly constrained growth factor model

One factor **per zone**, taken from the row or from the column, never both.

- Origin specific: `Tij = tau_i * tij`, with `tau_i = Oi(target) / Oi(base)`.
- Destination specific: `Tij = tau_j * tij`, with `tau_j = Dj(target) / Dj(base)`.

Singly constrained because you honour one margin only. Worked origin specific case: target productions 400, 460, 400 and 702 summing to 1,962, base row sums 355, 455 and so on.

- `tau1 = 400 / 355 = 1.127`
- `tau2 = 460 / 455 = 1.01`
- `tau3` and `tau4` the same way, so four factors.

Then apply row by row: `T11 = 5 x 1.127 = 5.63` and `T21 = 50 x 1.01 = 50.5`. The factor is constant along a row and changes between rows. The new matrix reproduces the target productions exactly, by construction, and the attractions fall where they fall.

Which one? Origin specific if you trust the production model, destination specific if you trust the attraction model, and practice trusts production. So an unused attraction total in an origin specific calculation is not an error: the constraint is one margin only, and the other margin's numbers are simply not inputs.

## 3 Doubly constrained growth factor model (Furness method)

Two factors per zone, one for production and one for attraction:

`Tij = Ai * Bj * tij`

`Ai` is the origin specific factor, `Bj` the destination specific one. A zone has two capabilities, producing and attracting, and they depend on different things, so a zone can grow as an origin and shrink as a destination. Both margins cannot be satisfied by one multiplication, so the factors must be found **iteratively**: this is the Furness method.

**Algorithm, as examined**

1. Check balance. In the worked case `O` = 900, 838, 550 summing to 2,288 and `D` = 499, 766, 1,023 summing to 2,288, so no balancing is needed.
2. **Part a.** Set all `Bj = 1`. Compute `Ai = Oi(target) / Oi(current)`, the current row sum, then apply `Tij = Ai * tij`.
3. **Part b.** Set all `Ai = 1`. Compute `Bj = Dj(target) / Dj(current)`, the column sum just obtained, then apply to that matrix.
4. Repeat as 2a, 2b, 3a, 3b until row and column totals are within tolerance of target. The tolerance is quoted as 1 per cent or 5 per cent; use 5 per cent for "consistent", and note the residual comes from rounding the factors.

**Worked numbers**

Targets `O` 900, 838, 550 and `D` 499, 766, 1,023; base row sums 998, 715, 930.

Iteration 1a: `A1 = 900/998 = 0.90`, `A2 = 838/715 = 1.17`, `A3 = 550/930 = 0.59`, all `Bj = 1`.

- `T11 = 546 x 0.90 x 1 = 491.4`
- `T12 = 354 x 0.90 x 1 = 318.6`

After 1a the row totals are close to target (898.2 against 900, 836.55 against 838, 548 against 550) but the column totals are far off: 640 against 499, 837.42 against 766, 806.01 against 1,023.

Iteration 1b: `B1 = 499/640 = 0.78`, `B2 = 766/837.42 = 0.91`, `B3 = 1023/806.01 = 1.27`, all `Ai = 1`.

- `T11 = 491.4 x 0.78 = 383.29`
- `T13 = 88.2 x 1 x 1.27 = 112.01`
- `T21 = 76.05 x 0.78 = 59.32`, `T31 = 72.57 x 0.78 = 56.6`

After 1b the column totals match (499.21 against 499, 762.06 against 766, 1,023.63 against 1,023) but the rows have moved away again. That alternation is the point: each half iteration fixes one margin and breaks the other.

Pattern to remember: in part a the factor is constant along a row, in part b constant down a column.

**How many iterations.** About 20 to 30 for a 25 zone matrix; three or four complete iterations for a three zone exercise, roughly half an hour by hand. Always finish the full iteration, part a and part b, even if tolerance is met after part a, or the answer is not consistent.

## Typical exam question shapes

1. Uniform: given base matrix and forecast total, compute `tau` and fill a few cells.
2. Singly constrained: given target productions and base row sums, compute the factors and the first row of the new matrix.
3. Doubly constrained: two complete iterations on a three zone matrix, with comment on the residuals.
4. Discuss: why growth factor models fail for a ten year forecast or a new metro line.

## Where students lose marks

- Using the attraction total in an origin specific model. The unused margin is correct.
- Confusing `tij` (base) with `Tij` (forecast), and silently scaling an already scaled matrix.
- Applying the factor to the wrong margin: part a varies by row, part b by column.
- Stopping after part a because the rows look right, when the columns are wide of target.
- Dividing base by target. `Ai = target / current`, always.
- Claiming these models are behavioural. They are not, which is exactly why they cannot handle a policy change.
