# Lecture 3: trip distribution with growth-factor models

Source: knowledge/courses/transport-modelling-dl/text/Transport_Modelling__3_Distribution_part_1.pptx.txt

> Growth-factor models: When (historic) information on distribution of trips is known

## Summary
Second step of the four-step model: given balanced productions and attractions, distribute trips over destinations to obtain an OD matrix. This lecture covers the family of growth-factor models — uniform, singly constrained and doubly constrained — together with the hand-iteration procedure (Furness) required when both trip ends are known.

## Key ideas
- Position in the sequence: step 1 is production, attraction and balancing; step 2 is distribution. Distribution presupposes that Σᵢ Oᵢ = Σⱼ Dⱼ; if not, balance first, and in most cases the production model is the more accurate, so scale the attractions.
- In an OD matrix the sum of a row is the total production of a zone and the sum of a column its total attraction. Distribution is the estimation of the cells.
- Two model families: growth-factor models when historic information on the trip distribution is available; gravity models when no previous distribution exists.
- Growth-factor advantages: simple to understand, preserve the observed trip pattern, useful in short-term planning.
- Growth-factor limitations: depend heavily on the observed pattern, cannot explain unobserved trips, do not consider changes in travel cost, and are not suitable for policy studies such as the introduction of a new mode.
- Uniform growth applies one factor τ to every cell; τ is the ratio of new to old total trips. Only defensible for very short horizons where differential growth is implausible.
- Singly constrained growth applies a zone-specific factor to whole rows (origin constraint) or whole columns (destination constraint). It is exact for the constrained dimension but leaves the other total free.
- Doubly constrained growth is needed when both future productions and future attractions are known; it requires two factors per zone (aᵢ and bⱼ) and cannot be solved in closed form.
- The doubly constrained worked example in the slides: base matrix 546/354/98, 65/215/435, 123/453/354 (row totals 998, 715, 930; column totals 734, 1022, 887; grand total 2643); goals 900, 838, 550 productions and 499, 766, 1023 attractions, both summing to 2288 — so no balancing is needed in this example.
- Iteration 1(a) applies origin factors a₁ = 0.90, a₂ = 1.17, a₃ = 0.59 to the rows; iteration 1(b) applies attraction factors b₁ = 0.78, b₂ = 0.91, b₃ = 1.27 to the resulting columns, so that column totals land on 499, 762, 1024 against goals of 499, 766, 1023.
- Convergence rule: stop when the error between row (column) totals and the goals falls below a threshold, e.g. 5%. Always complete a full iteration (a and b), even if the error is already small after the "a" half.
- The result is a bi-proportional adjustment: it changes the base matrix as little as possible while meeting both sets of trip ends (formally derived in [[chapter-5-trip-distribution-modelling]]).

## Definitions
- **Trip distribution:** the allocation of produced trips over possible destinations j, and of attracted trips over possible origins i, producing an OD matrix.
- **Growth factor (τ):** ratio of future to base-year trips, applied multiplicatively to matrix cells or to whole rows/columns.
- **Singly constrained model:** model in which only one set of trip ends (origins or destinations) is fixed.
- **Doubly constrained model:** model in which both productions and attractions are fixed; requires two balancing factors per zone.
- **Balancing factor (aᵢ, bⱼ):** correction applied to row i or column j at each half-iteration so the corresponding target is met.
- **Furness / bi-proportional algorithm:** iterative row-then-column scaling until both margins equal their targets.

## Formulas and rules
- Uniform growth: Tij = τ · tij, with τ = T / t (new over old total trips).
- Origin-constrained growth: Tij = τᵢ · tij. Destination-constrained growth: Tij = τⱼ · tij.
- Doubly constrained growth: Tij = tij · τᵢ · τⱼ · Aᵢ · Bⱼ, usually collapsed to Tij = tij · aᵢ · bⱼ with aᵢ = τᵢAᵢ and bⱼ = τⱼBⱼ.
- Furness iteration: set all bⱼ = 1, solve for aᵢ from the row targets; with those aᵢ solve for bⱼ from the column targets; hold bⱼ fixed and resolve aᵢ; repeat until changes are negligible.
- Constraint check before converging: Σⱼ Tij = Oᵢ for every i and Σᵢ Tij = Dⱼ for every j, with Σᵢ Oᵢ = Σⱼ Dⱼ.
- Gaps: the slide equations for the uniform and singly constrained models are images; the forms above are the ones stated verbatim in the text ("with τ the ratio of new to old total number of trips", origin- and destination-specific growth factors).

## Connects to
- [[lecture-4-distribution-gravity-models]] — the synthetic alternative used when the base matrix is unavailable.
- [[chapter-5-trip-distribution-modelling]] — derivation of Furness from entropy maximisation and its convergence conditions.
- [[work-sessions-distribution-exercises]] — two-zone and three-zone Furness drills.

## Review
- When is a growth-factor model the right choice, and when is it disqualified?
- Why can a doubly constrained problem not be solved by averaging the origin and destination growth factors?
- State the Furness iteration in three steps.
- What condition on the two sets of trip ends must hold before the iteration can converge?
- Why must a complete (a and b) iteration be finished even if the row error is already acceptable?
