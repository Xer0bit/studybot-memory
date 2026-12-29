# Work Session 1: Trip Generation Recipes

**Course:** Transport Modelling_DL (4327), 2026-2027
**Source:** work session, `05 - Work Session 1` (5,650 words)
**Use:** three complete recipes from the first exercise session: production and attraction balancing, household trip generation with a scenario, and choosing between a regression and a category analysis model. The examiner marks the **approach**, not the arithmetic, and the session says so twice.

## Recipe 1: production, attraction and balancing

**Given.** Two zones. Inhabitants: A 1,000, B 800. Jobs: A 240, B 160. Work (commuting) trip production rate 0.25 per inhabitant, attraction rate 1 per job, same for both zones.

**Asked.** Production and attraction of commuting trips per zone, and whether balancing is needed.

**Method.**

1. Production per zone, `P_zone = rate * inhabitants`:
   A: `0.25 * 1000 = 250`; B: `0.25 * 800 = 200`; total **450**.
2. Attraction per zone, `A_zone = rate * jobs`:
   A: `1 * 240 = 240`; B: `1 * 160 = 160`; total **400**.
3. Compare totals. 450 against 400, so they are **inconsistent** and balancing is required.
4. Take production as accurate (the standard assumption) and compute the balancing factor:

```
alpha = total production / total attraction = 450 / 400 = 1.125
```

5. Multiply every attraction by `alpha`: A becomes `240 * 1.125 = 270`, B becomes `160 * 1.125 = 180`. New total 450, equal to production.

**Answer.** P = 250 and 200, A = 270 and 180 after balancing, factor 1.125.

**Trap list.** Dividing the wrong way round (400/450 shrinks attractions and makes the totals worse). Forgetting to state which total you trust. Balancing only one zone. Treating "commuting" as a different variable from "work related", they are the same trips.

## Recipe 2: household trip generation, then a five year scenario

**Given.** A zone with households by car ownership: 0 cars, 180 households, average income 4,000, household size 4, trip rate 6 trips per household per day; 1 car, 80 households, income 18,000, size 4, rate 8; 2 or more cars, 40 households, income 50,000, size 6, rate 11.

**Asked.** (a) trips generated in the zone now; (b) trips generated after five years if income rises 30 per cent and 50 per cent of carless households acquire a car; (c) is this the best approach.

**Method.**

1. `Trips = sum over categories of (households * trip rate)`:

```
180*6 + 80*8 + 40*11 = 1080 + 640 + 440 = 2160 trips per day
```

2. Scenario: income up 30 per cent is applied to every category (`4000*1.3`, `18000*1.3`, `50000*1.3`), and 50 per cent of the 180 carless households, that is 90, move into the one car category.
3. New household counts: 0 cars 90, 1 car `80 + 90 = 170`, 2 or more 40.
4. Reapply the rates: `90*6 + 170*8 + 40*11 = 540 + 1360 + 440 = 2340 trips per day`.

**Answer.** 2,160 trips now, 2,340 trips after the scenario.

**Trap list.** Applying the growth to the buses. The 30 per cent income change never enters the calculation, because the rates are per household and income is not an argument of this model. Watch the arithmetic: the one car category becomes 170, not 70. Do not change the trip rates when you change the household counts, only the counts shift.

**Part (c), the critique.** No, it is not the best approach. The model uses only household counts and fixed rates, so it cannot represent a change in income, a change in household size, or a change in the rates themselves over five years. Income and inhabitants were provided as data and are unused by the method, which means the scenario is being answered with a tool that ignores the mechanism the question is about. A model with income and household size as explanatory variables, for example the regression or category models of the next recipe, could respond to the scenario.

## Recipe 3: which production model performs best

**Given.** Three zones.

| Zone | Inhabitants per household | Employed per household | Average income | Population | Observed rush hour trips |
|---|---|---|---|---|---|
| 1 | 2 | 1 | 50,000 | 20,000 | 8,200 |
| 2 | 3 | 2 | 70,000 | 60,000 | 24,300 |
| 3 | 2.5 | 2 | 100,000 | 100,000 | 92,500 |

Model 1, multiple linear regression: `y = 0.2 + 0.5*x1 + 1.1*z1`, where y is trips per household in the rush hour, x1 is employed household members, and z1 is a dummy equal to 1 when income is above 70,000, 0 otherwise.

Model 2, category analysis. Households are cross classified by employed members (1 or less, 2 or more) and income (low if 70,000 or less, high if above 70,000), and each cell carries an average trip rate. The rates used in this exercise are 0.8 for low income with one employed member, 1.2 for low income with two or more, and 2.3 for high income with two or more.

**Asked.** Which model performs best against the observed productions.

**Method.**

1. Convert population to households, this is the step everybody forgets:

```
households = population / inhabitants per household
zone 1: 20000/2 = 10,000   zone 2: 60000/3 = 20,000   zone 3: 100000/2.5 = 40,000
```

2. Regression, zone by zone. Zone 1: `0.2 + 0.5*1 + 1.1*0 = 0.7` trips per household, `* 10000 = 7,000`. Zone 2: `0.2 + 0.5*2 + 0 = 1.2`, `* 20000 = 24,000`. Zone 3: `0.2 + 1.0 + 1.1 = 2.3`, `* 40000 = 92,000`.
3. Category model, after placing each zone in a cell. Zone 1 is low income (50,000) and one employed, rate 0.8, `* 10000 = 8,000`. Zone 2 is low income (70,000 counts as low, "less than or equal to") and two employed, rate 1.2, `* 20000 = 24,000`. Zone 3 is high income and two employed, rate 2.3, `* 40000 = 92,000`.
4. Compare with observed 8,200 / 24,300 / 92,500.

| Zone | Observed | Regression | Category |
|---|---|---|---|
| 1 | 8,200 | 7,000 | 8,000 |
| 2 | 24,300 | 24,000 | 24,000 |
| 3 | 92,500 | 92,000 | 92,000 |

5. The model with the smallest difference wins: **category analysis**, on the strength of zone 1. Zones 2 and 3 do not discriminate between the models.

**Trap list.** Applying y directly to population instead of households, which inflates the answer by the household size. Using z1 = 1 at exactly 70,000, the boundary belongs to the low category. Reading the wrong cell of the category table for zone 3. Concluding that the category model is "better" in general: the lecture notes it has its own limitations, it wins on this data set only. Mixing units, y is per household per rush hour, so the comparison must be in the same unit as the observed table.
