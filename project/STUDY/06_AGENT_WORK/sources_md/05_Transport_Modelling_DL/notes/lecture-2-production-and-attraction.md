# Lecture 2: production and attraction, regression and category models

Source: knowledge/courses/transport-modelling-dl/text/Transport_Modelling__2_Production_and_Attraction.pptx.txt

> Production model: describes the number of trips that are generated in a zone as a function of personal and environmental characteristics

## Summary
Covers the first step of the four-step model: predicting the total trips produced and attracted per zone, the factors that drive them, and the two estimation families used in practice — linear regression and category (cross-classification) analysis. It closes with balancing, the adjustment that makes productions and attractions consistent before distribution.

## Key ideas
- Two models, one goal: production and attraction per zone. Both are defined independently of the other trip end, which is what allows them to be modelled separately.
- Basic vocabulary distinguishes intrazonal (origin = destination) from interzonal trips, home-based from non-home-based trips, and defines the tour as the sequence of trips starting and ending at home (sometimes work-based).
- Productions depend on household characteristics (income, composition), person characteristics (age, gender, work status, car ownership) and zone characteristics (land use, land price, urban density), plus accessibility.
- Accessibility is rarely used in practice. The consequence is that production and attraction are insensitive to changes in the transport system — the lecture calls this a major shortcoming, and it is the same inelasticity criticised in [[chapter-4-trip-generation-modelling]].
- Attractions depend on number of jobs, land use (industry, education, shops, services, recreation, urban density) and accessibility to the zone.
- Freight: employers, revenue, type of company, built surface and accessibility apply to both production and attraction. Freight is roughly 15% of traffic on the main road network and 2–20% on the urban network.
- Linear regression: Y = β₀ + β₁X₁ + β₂X₂ + … with X the influencing factors, β the parameters, Y the number of trips produced or attracted, usually subdivided by motive and for peak periods. Production can be estimated aggregated (zone) or disaggregated (household); attraction only aggregated.
- Category model: introduced in the late 1960s as an alternative, mainly for production, not attraction. Assumption — average trip rates are relatively stable over time for given household stratifications.
- Advantages of the category model: household grouping is independent of the zoning system; no assumption about the form of the relationship (it need not be linear, nor even monotonic).
- Disadvantages: no extrapolation outside the chosen stratification; very large samples (at least 50 observations per stratum — 108 strata means ≥ 5400 households, probably more given skew); no effective way to choose the stratification variables. Adding one variable with three levels takes 108 strata to 324 and the minimum sample from 5400 to 16 200.
- Worked example in the slides: a 3 × 3 table of household size against car ownership (9 groups) reproducing 212 trips — i.e. cell rates multiplied by counts and summed.
- Balancing: over time, all generated and all attracted trips must be equal over all zones; this is a requirement for distribution, is often violated, and is fixed by scaling. The production model is usually the more accurate of the two (it rests on household characteristics), so attractions are the ones adjusted.

## Definitions
- **Trip:** arises when a person moves from the place where he performs a certain activity to another place where he performs a new activity.
- **Origin / destination:** starting point / end point of the trip.
- **Intrazonal trip:** trip whose origin equals its destination. **Interzonal trip:** origin ≠ destination.
- **Home-based trip:** trip to or from the home location. **Non-home-based trip:** all other trips.
- **Trip motive:** the goal of the trip.
- **Tour:** number of trips of which the first starts at home and the last also ends there (sometimes defined on a work base instead).
- **Balancing:** scaling of productions or attractions so that their totals are equal across all zones.

## Formulas and rules
- Regression: Y = β₀ + β₁X₁ + β₂X₂ + β₃X₃ + …
- Category model: Oᵢᵖ = Σ_{h ∈ H} aᵢ(h) · tᵖ(h), where aᵢ(h) = number of households of type h in zone i, tᵖ(h) = average number of trips with motive p performed by a member of a household of type h, and the sum runs over the set of households of type h containing persons of type n. (The slide prints this as an image; symbols as labelled on the slide.)
- Balancing: T = Σᵢ Oᵢ, and each attraction is multiplied by f = T / Σⱼ Aⱼ, after which Σⱼ Aⱼ = T as well.
- Rule of thumb for category models: ≥ 50 observations per stratum; sample size grows multiplicatively with the number of stratifying variables.

## Connects to
- [[chapter-4-trip-generation-modelling]] — the full treatment: regression diagnostics, dummy variables, person-category models, Bayesian updating.
- [[lecture-1-introduction-four-step-model]] — where generation sits in the sequence.
- [[work-sessions-distribution-exercises]] — the balancing drills worked by hand.

## Review
- Why is the omission of accessibility described as a major shortcoming?
- Give the two structural advantages of category analysis over regression, and the three practical disadvantages.
- With 108 strata and a minimum of 50 observations per stratum, what sample size is needed, and what happens if a fourth three-level variable is added?
- Why are attractions rather than productions scaled during balancing?
- Distinguish a tour from a trip, and a home-based from a non-home-based trip.
