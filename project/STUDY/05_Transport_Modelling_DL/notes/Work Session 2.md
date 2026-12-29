# Work Session 2: Doubly Constrained Growth Factor Recipe

**Course:** Transport Modelling_DL (4327), 2026-2027
**Source:** work session, `05 - Work Session 2` (2,158 words)
**Use:** the standard exam drill for trip distribution with a base matrix. One worked 2x2 example, the iteration logic, the stopping rule, and the Excel automation the lecturer demonstrates.

## Given

An **old, already balanced** OD matrix for two zones:

| | A | B | Row sum (P old) |
|---|---|---|---|
| A | 10 | 80 | 90 |
| B | 50 | 10 | 60 |
| Column sum (A old) | 60 | 90 | 150 |

Trip generation applied to a future year (close, one or two years ahead, so the base matrix is still meaningful) gives new targets: productions A 100, B 80, total 180; attractions A 75, B 105, total 180. Both totals match, and the lecture states that both the production model and the attraction model are believed accurate, which is exactly the condition for a **doubly constrained** model. Threshold: stop when the largest percentage difference is within **1 per cent**.

## Asked

The future OD matrix consistent with both sets of targets.

## The method

A doubly constrained growth factor model applies row and column factors alternately, one half step at a time. Set `O_i` for the origin factors and `D_j` for the destination factors.

**Step 1, origin factors, with all `D_j = 1`.**

```
O_i = P_i(new) / sum_j ( T_ij(old) * D_j )
```

A: `100 / 90 = 1.1111`; B: `80 / 60 = 1.3333`. Multiply across each row:

| | A | B | Row sum | Target |
|---|---|---|---|---|
| A | 11.11 | 88.89 | 100.00 | 100 |
| B | 66.67 | 13.33 | 80.00 | 80 |
| Column sum | 77.78 | 102.22 | | 75 / 105 |

Rows are now exact. Columns are not.

**Step 2, destination factors, with the origin factors now back to 1.**

```
D_j = A_j(new) / sum_i ( T_ij * O_i )
```

A: `75 / 77.78 = 0.964`; B: `105 / 102.22 = 1.027`. Multiply down each column:

| | A | B | Row sum | Target |
|---|---|---|---|---|
| A | 10.71 | 91.30 | 102.0 | 100 |
| B | 64.29 | 13.69 | 78.0 | 80 |
| Column sum | 75.00 | 105.00 | | |

Columns are now exact, rows have drifted by roughly 2 per cent in each direction. That completes **iteration 1**, and it fails the 1 per cent rule, so you continue.

**Iterations 2 and 3.** Repeat step 1 then step 2, always recomputing each factor from the matrix produced by the previous half step. In iteration 2 the differences fall to about 1.0 and 1.4 per cent; in iteration 3 they are about 0.5 per cent, inside plus or minus 1 per cent, and you stop. The matrix at that point is the answer.

The convergence is a **flip-flop**: one half step fixes rows and disturbs columns, the next fixes columns and disturbs rows, and the size of the disturbance shrinks each time. That shrinkage is what licenses stopping. The lecture notes that the examiner will not set a problem needing more than **three** iterations.

## Excel version, as demonstrated

Layer the matrix, the row sums, the column sums and the targets in one block. Write the factor formula once, for example `=H5/G5`, then build the step 1 cell formula with **absolute anchors** on the factor cells, `=$H5/$G5`, so that dragging right changes the matrix cell but not the factor cell; dragging down moves the row and not the column. Repeat for step 2 with the column factor anchored on the row, for example `E12*E$15/E$14`. Then copy the block and recalculate for as many iterations as you like. The same file also holds the four by four example done in class, which is why the lecturer stresses automation: manual arithmetic does not scale.

## Trap list

- Applying row and column factors **in the same pass** and calling it one iteration. Two half steps per iteration.
- Forgetting to reset the other factor to 1 before each half step; in step 2 the origin factors are 1 because the rows were already satisfied, and the lecture says so explicitly.
- Dividing target by current the wrong way up, which pushes the matrix away from the target.
- Reporting the step 1 matrix as the answer because the rows matched. Rows matching is half the job.
- Measuring the stopping criterion on one margin only. Check both margins and take the larger absolute percentage.
- Starting from an unbalanced base matrix. The technique assumes a consistent base; imbalance has to be dealt with before.
- Rounding to one decimal at every step, so the iterates drift. Keep at least three decimals in the workings.
