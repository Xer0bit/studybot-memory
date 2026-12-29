# Trip Generation: Production, Attraction and Balancing

**Course:** Transport Modelling_DL, 2026-2027
**Source:** recorded lecture, `05 - Lecture 2` (5,432 words)
**Use:** exam only, 100 per cent of the mark, closed book, online, pass at 10/20, non-programmable calculator allowed. Number heavy, so a calculation is likely to come from here.

## The goal of stage 1

Predict the total number of trips **produced** by, and **attracted** to, each zone. Two models are built, one for production and one for attraction, and the two sets of totals are then balanced. The output is only the row and column totals of the OD matrix, never the cells.

- **Production**: trips generated in a zone as a function of personal and environmental characteristics. Independent of destination, you do not yet know where the trips go.
- **Attraction**: trips attracted by a zone as a function of employment, land use and accessibility. Independent of origin, you do not know where they come from.

## Trip classification

| Term | Meaning |
|---|---|
| Intra-zonal | origin and destination in the same zone, a to a, `t11`; a shop a few steps from home |
| Inter-zonal | origin and destination in different zones; what models normally deal with |
| Home-based | one end of the trip is home |
| Non-home-based | neither end is home |
| Tour | a chain starting at home and ending at home, with any number of trips between |
| Work-based tour | a chain starting and ending at the workplace, office to lunch and back |
| HBW, NHB, HBO | home-based work (the commute, which creates the morning peak), non-home-based, home-based other |

The lecture's activity pattern: home to work (HBW), work to shopping mall (NHB), mall to home (HBO), then home to sports hall and back (HBO). Trips 1 to 3 form one home-based tour and trips 4 and 5 a second, so a daily pattern contains several tours.

## What drives production

1. **Household characteristics**: income, composition (two adults only, or with a child, which adds school trips), household size.
2. **Personal characteristics**: age, gender, work status (a worker's pattern differs from a student's), car ownership (with a car you travel more, because it is easy).
3. **Zonal characteristics**: land use (a residential zone produces many morning trips), land price, urban density, total population, population density, and **accessibility**, meaning the scope and quality of modes available from the zone.

**The accessibility argument is an exam favourite.** Accessibility is rarely used in production models, which is a shortcoming: introduce a new public transport route next year and, without accessibility in the model, the production model cannot register the effect at all. It is insensitive to transport system change. Accessibility is used properly in distribution and modal split, and on the attraction side.

## What drives attraction

Number of jobs; land use in detail (floor space of industry, number of education units and universities, shops, other services); presence, extent and type of recreational area; urban density and population density; and **accessibility**, which is genuinely used here because practitioners accept its importance for attraction.

## Freight

Freight generation uses number of employees, company revenue, type of company, built surface area and company accessibility; some factors serve both production and attraction. A crude model ignores freight until the last stage and inserts it as a percentage, which is bad practice. A detailed framework runs generation and distribution for freight, but there is **no modal split**, because the mode is already fixed as the truck. Freight is a substantial share of traffic on the main road network, so it should not be ignored.

## Model 1: linear regression

`y = beta0 + beta1*x1 + beta2*x2 + beta3*x3 + ...`

- `y` is trip production, the dependent variable.
- `x1, x2, x3` are the independent variables listed above.
- `beta0` is the constant, the intercept.
- `beta1, beta2, beta3` are the **marginal effects**: with all other variables constant, a one unit rise in `x1` changes `y` by `beta1`.

Estimation is the whole task. Data on `y` and the `x` variables are known and the betas are estimated, completing the relationship. The fitted model is applied by inserting future `x` values to get future `y`. A model built at household level is **disaggregated**, at zonal level **aggregated**; disaggregated models need household data on income, size and composition, so with no such data you fall back on aggregate models.

## Model 2: category (cross-classification) model

The idea is simple despite the notation. Stratify households into categories, take the **average trip rate** in each category from a survey, multiply by the number of households of that type, and sum:

`P_i = sum over h of ( a_i^h * t_h^p )`

- `t_h^p` is the average number of trips for motive `p` from a household of type `h`. The superscript is the motive (work, shopping, other), the subscript the stratum.
- `a_i^h` is the number of households of type `h` in zone `i`.
- The sum runs over all strata.

Stratification: car ownership in three columns (0 cars, 1 car, 2 or more cars) against persons in three rows (1, 2, 3 or more). A one person, zero car household produces 0.0 trips; the numbers read off the one person row across the three car columns are 0.0, 0.4 and 1.1, which already shows the relationship is not linear.

Worked total: 40 households of the first stratum times 0.0, plus 15 times 0.5, plus 11 times 0.9, and so on across all strata, gives **212 trips** for the zone. Method statement: multiply each rate by its count, then sum across strata.

**Advantages**

- The household grouping is independent of the zoning system, so one model serves every zone.
- No assumption about the functional form between response and explanatory variable; only the stratum average matters, so the rate may rise, fall or jump.

**Disadvantages and fixes**

- No extrapolation outside the stratification: with 0, 1 and 2 or more cars, a three car household has no cell. Fix: make the last category open ended, hence "2 or more cars" and "3 or more persons".
- Large samples: at least **50 observations per stratum**. With 108 strata the minimum is **5,400**, probably more because trip rates are skewed. Add one variable with three levels and you have 324 strata, so **16,200** observations.
- No effective way to choose the stratification variables. It is intuition, and every added variable multiplies the sample requirement.

## Balancing production and attraction

`sum over i of Oi = sum over j of Dj`

If the totals differ, the inconsistency is created in stage 1 and destroys stage 2, so it must be removed first. Single factor method:

`alpha = T / sum(Dj)`, where `T = sum(Oi)`

then `Dj(new) = alpha * Dj(old)` for every zone. Production goes on top because production models are believed more reliable, their variables being easier and more reliably obtained. If production exceeds attraction, `alpha > 1` and every attraction is scaled up until the column total equals `T`; if `alpha < 1`, every attraction is scaled down. The same factor applies to all zones, so the relative pattern of attractions is preserved.

## Typical exam question shapes

1. Compute total production for a zone from a table of category rates and household counts, showing products and sum.
2. Interpret a regression coefficient, for example "the coefficient on household income is 0.004".
3. State three production and three attraction factors, and justify why accessibility belongs on the attraction side.
4. Balance an unbalanced table and state the direction of the correction.

## Where students lose marks

- Inverting alpha. Productions on top, always.
- Multiplying productions by alpha. It is the attractions that are corrected, because they are the weaker estimate.
- Forgetting the open-ended final category, then failing the extrapolation question.
- Quoting 5,400 without knowing its origin: 50 observations times 108 strata.
- Treating the category model as disaggregate. It uses household data but is applied at zone level, rate times count.
- Claiming freight has a modal split. It does not, the mode is already the truck.
