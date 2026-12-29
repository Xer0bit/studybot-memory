# Work sessions: generation and distribution exercises

Source: knowledge/courses/transport-modelling-dl/text/Transport_Modelling__2_Production_and_Attraction_Exercises.pptx.txt; WS 2_Transport_Modelling DL__3_Distribution_part_1_Excercises.pptx.txt; WS 3_Transport_Modelling DL__4_Distribution_part_2_Exercises.pptx.txt and _solution.pptx.txt

> It is important to understand how to solve the exercises, not the numerical result. Similar questions on the exam.

## Summary
The exercise sessions run one per theory lecture: generation (balancing, category analysis, model comparison), growth-factor distribution (doubly constrained, 1% tolerance) and gravity distribution (trip length frequency, deterrence on a skim matrix, doubly constrained fitting to 5%). The stated exam expectation is method, not arithmetic.

## Key ideas
- Session format: exercises immediately after the theory, a short explanation, individual work with the lecturer available, then the solution explained to the whole class.
- **Generation 1:** two zones. Productions from 0.25 work trips per inhabitant, attractions from 1 work trip per job. Compute both, test whether they balance, then balance — taking the production model as more accurate and scaling attractions.
- **Generation 2:** one zone with average household characteristics; recompute after income rises 30% and half the carless households acquire a car. The methodological question is answered no: a fixed trip-rate method cannot take an income change into account.
- **Generation 3:** three zones, two competing models — linear regression on the number of employed household members, and a category model on two income levels × two household-size classes with rates 0.8 / 1.0 (one worker or less) and 1.2 / 2.3 (two or more) trips per household.
- Generation 3 result: against observed peak-hour trips of 8200, 24 300 and 92 500, regression gives 7 000, 24 000, 92 000 and the category model 8 000, 24 000, 92 000. Category analysis scores best (smallest deviation) — but the slides insist this is not by definition the best approach, since the comparison depends on the zones and the year.
- **Growth factor 1:** two zones A and B, an old OD matrix, new productions and attractions; doubly constrained model with a 1% tolerance. Worked steps apply a row factor first (10 × 1.111 = 11.11; 80 × 1.111 = 88.89), then a column factor (50 × 1.333 = 66.67; 10 × 1.333 = 13.33), iterating until the margins are met.
- **Growth factor 2:** one origin zone i with 20 base-year trips split 4, 6 and 10 to j, k, l, and growth rates 2, 3, 4 and 5 for i, j, k, l over 25 years. Future trips: 6 to j, 11 to k, 23 to l — a row total of 40 (= 2 × 20), with destination growth reallocating the shares.
- **Growth factor 3:** a 3 × 3 base-year table with origin and destination growth factors for the horizon year; estimate the horizon matrix (solution image-only).
- **Gravity — trip length frequency:** four zones, a skim matrix in km and a measured OD matrix; distribution in 5 km classes: 0–5 km = 22+17+12+32+23+17 = 123 trips; 5–10 km = 14+19+9+14 = 56; 10–15 km = 28+14 = 42; 15–20 km = 8+19+12+3 = 42; then sketch and chart it.
- **Gravity — four-zone distribution:** P₁ = 100, P₄ = 50, A₂ = 20, A₃ = 80; d₁₂ = 4, d₁₃ = 2, d₄₂ = 2, d₄₃ = 4 km; apply the deterrence function to the skim matrix for the starting point, build the base matrix with a uniform growth factor, then run the doubly constrained updating to 5%. Iteration 1 still exceeds 5%; iteration 2 meets it, giving final flows of 12, 88, 31 and 17.

## Definitions
- **Balancing by scaling attractions:** multiply every Aⱼ by T/ΣAⱼ, with T the trusted total production.
- **Half-iteration:** one pass of row (or column) correction in the doubly constrained algorithm.
- **Base matrix (exercise procedure):** deterrence values × a uniform growth factor, before constraints are imposed.
- **Trip length frequency distribution:** trips summed by skim-cost interval, using the original cost matrix to locate each cell's interval.

## Formulas and rules
- Production Pᵢ = rate × inhabitants; attraction Aⱼ = rate × jobs.
- Balancing: f = ΣᵢPᵢ/ΣⱼAⱼ; Aⱼ ← f·Aⱼ.
- Category model: Oᵢ = Σ_h (households in stratum h) × (trip rate of stratum h).
- Doubly constrained growth: Tij = tij·aᵢ·bⱼ, alternating row and column correction to 1% in the two-zone exercise.
- Gravity: Tij = AᵢOᵢBⱼDⱼf(cij), deterrence applied to the skim matrix, base matrix scaled by T/Σf(cij), iterated to 5%.
- Trip length frequency: 0–5 km 123; 5–10 km 56; 10–15 km 42; 15–20 km 42.
- Gaps: exercise matrices are embedded images, so intermediate cell values, the four-zone deterrence parameters and the solved 3 × 3 growth-factor matrix cannot be read from the text.

## Connects to
- [[lecture-2-production-and-attraction]] — theory behind the generation exercises.
- [[lecture-3-distribution-growth-factor-models]] — the Furness mechanics drilled in WS 2.
- [[lecture-4-distribution-gravity-models]] — the base-matrix-then-iterate procedure drilled in WS 3.

## Review
- In the generation exercise, which trip end is scaled and on what argument?
- Why can a fixed trip-rate method not handle a 30% income rise?
- Why does the category model win the three-zone comparison, and why is that not a general verdict?
- Reproduce the 5 km trip length frequency counts from a skim and OD matrix.
- What are the two nested loops in the four-zone gravity exercise, and which tolerance applies to each?
