# Chapter 6: modal split and direct demand models

Source: knowledge/courses/transport-modelling-dl/text/Chapter 6_ Modal Split_Modelling Transport, 4th Edition  -Wiley (2011).pdf.txt

> The issue of mode choice, therefore, is probably the single most important element in transport planning and policy making.

## Summary
Treats mode choice as an aggregate problem: its determinants, the route from trip-end models through diversion curves and Kirchhoff's ratio model to synthetic logit models generated jointly with distribution, the consistency condition between them, and the structures needed beyond two modes.

## Key ideas
- Determinants fall in three groups: the trip maker (car availability, licence, household structure, income, prior obligations, density), the journey (purpose, time of day, alone or accompanied), and the facility — quantitative (in-vehicle, waiting and walking time; fares, tolls, fuel, parking; reliability) and qualitative (comfort, safety, driving task, ability to do other things).
- Mode choice is really made at tour level: choosing the car for the first leg tends to fix the rest. A good model is at least tour-based.
- Not a simple cheapest-path problem because car availability limits choice sets, congestion forces several routes, generalised cost cannot capture everything, people perceive costs differently (time vs money minimisers), and zonal costs are only centroid-to-centroid averages. The result is dispersion.
- Trip-end models (applied right after generation) used only person characteristics: accurate when public transport was uniform, but "defeatist" — no policy lever can change the outcome. Post-distribution models (the European tradition) can include journey and modal attributes but lose person characteristics already aggregated into the matrix.
- Diversion curves are empirical S-shaped relations between modal share and cost difference; the London Transportation Study used separate curves by area and purpose.
- Kirchhoff's electrical analogy gives choice as a function of the *ratio* of costs to a power, not their difference, so a 5-minute saving is worth more on a short trip. It can be derived from entropy maximisation with logarithmically perceived costs.
- Entropy over Tijk with origin, destination and total cost constraints gives Tijk = AᵢOᵢBⱼDⱼexp(−βCijk), hence the binary logit with its S-shape, P = 0.5 at equal costs and P → 1 as the competitor worsens. A single β cannot control dispersion in both mode and destination choice, so the practical joint model separates them with β for destination and λ for mode.
- The composite cost must be a logsum, Kijⁿ = −(1/λn)logΣₖexp(−λnCijk), with βn ≤ λn: cost matters more in mode than in destination choice. A weighted average K = ΣPₖCₖ is wrong — adding an expensive new mode would *raise* composite cost. The logsum satisfies K ≤ min{Cₖ}, K → min{Cₖ} as λ → ∞, and dK/dCₖ = Pₖ.
- Structure depends on purpose: G/D/MS/A for the journey to work, G/MS/D/A for other purposes where destination is easier to change than mode. In G/MS/D/A the composite is taken over destinations, Kᵢⁿ = −(1/β)logΣⱼexp(−βCijn), then Pᵢ1 = 1/[1 + exp(−λ(Kᵢ2 − Kᵢ1))].
- Multimodal structures: the flat N-way logit ignores correlation and fails the red bus/blue bus test (car share falls from 0.5 to 0.33 when the bus fleet is split). The added-mode structure depends on which mode is added and is unreliable in forecasting. Nesting groups correlated options; with λ₁ = λ₂ it collapses to the trinomial logit (P = 1/3), while smaller λ₁ recovers shares nearer 0.5.
- Binary logit calibration uses the Berkson–Theil transformation, so λ is the slope and λδ the intercept of a regression of log[P₁/(1 − P₁)] on the cost difference; the worked example gives λ ≈ 0.72, δ ≈ 3.15.
- Hierarchical calibration is recursive: fit the sub-modal split for λ₂, compute the composite transit cost, then fit the primary split. Maximum likelihood beats least squares; cost-difference bins without trips are merged, and the log-likelihood has straightforward derivatives.
- Direct demand models estimate generation, distribution and mode choice in one equation, avoiding trip-end and intrazonal errors. The SARC form is multiplicative with parameters interpretable as elasticities: positive for population and income, negative for own time and cost, positive for cross-effects.
- Worked elasticity example: T₁₂ = 10 000·t^(−2)c^(−1)q^0.8; a 20% fare rise cuts the level-of-service index by 16.67%, so frequency must rise 25%, or trade off along 2Δt/t = 0.8Δq/q − 0.20.
- Modern direct demand models nest frequency choice above trip-length class above destination-mode choice, coupled through a logsum accessibility with a structural parameter between 0 and 1.

## Definitions
- **Modal split:** proportion of trips between i and j allocated to each mode.
- **Diversion curve:** empirical S-curve relating modal share to cost difference.
- **Composite cost (logsum):** −(1/λ)logΣₖexp(−λCijk), the inclusive value of the lower choice level.
- **Structural parameter:** λ or φ, governing dispersion; must satisfy β ≤ λ.
- **Direct demand model:** single equation relating demand to activity, socio-economic and level-of-service variables.

## Formulas and rules
- Kirchhoff: Pijk = (Cijk)^(−n)/Σₖ(Cijk)^(−n), n ≈ 4–9.
- Binary logit: Pij1 = 1/[1 + exp(−λ(Cij2 − Cij1))]; multinomial Pij1 = exp(−βCij1)/Σₖexp(−βCijk).
- Joint model: Tijkn = AᵢⁿOᵢⁿBⱼDⱼexp(−βnKijⁿ)·exp(−λnCijk)/Σₖexp(−λnCijk).
- Composite cost: Kijⁿ = −(1/λn)logΣₖexp(−λnCijk), with βn ≤ λn.
- Calibration: log[P₁/(1 − P₁)] = λ(C₂ − C₁) + λδ.
- Log-likelihood: L = const + Σ[(nₖ − rₖ)log(1 − Pₖ) + rₖlogPₖ], Pₖ = 1/[1 + exp(−Yₖ)], Yₖ = axₖ + b.
- SARC: Tijk = φ(PᵢPⱼ)^θk1(IᵢIⱼ)^θk2·Πₘ[(tijm)^αkm1(cijm)^αkm2].
- Nested buses: C_B = C_BB − (1/λ₂)log2 when the two options are identical.

## Connects to
- [[chapter-5-trip-distribution-modelling]] — the gravity model whose β must be compared with λ.
- [[chapter-2-mathematical-prerequisites]] — EV1, maximum likelihood, elasticities.
- [[chapter-10-traffic-assignment]] — route choice shares the same logit and correlation problems.

## Review
- Why are trip-end modal split models described as defeatist?
- Show that a weighted-average composite cost is misspecified, and give the logsum instead.
- State the condition tying the distribution and modal-split parameters and what fails without it.
- What does the red bus/blue bus example show, and how does nesting fix it?
- How is a binary logit calibrated from aggregate shares?
- Interpret the signs of the four SARC elasticities.
