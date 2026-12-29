# Traffic zone guidance: designing a traffic analysis zone system

Source: knowledge/courses/transport-modelling-dl/text/Traffic-Zone-Guidance_March-2021_Final.pdf.txt

> The choice of a TAZ system is thus a first, very critical step in travel demand modelling, since it represents the fundamental level of spatial representation, precision and accuracy in the model.

## Summary
Miller (2021) on defining traffic analysis zones, treating zone design as a trade-off between modelling and geographic considerations. It quantifies two aggregation biases, argues that smaller zones reduce them, catalogues the pathologies of intrazonal and adjacent-zone trips and centroid connectors, and closes with twelve recommendations.

## Key ideas
- TAZs partition the study area into mutually exclusive, collectively exhaustive zones; trips are represented zone-to-zone and assignment collapses each zone to a centroid joined to the network by an artificial connector.
- Socio-economic aggregation bias: with a non-linear (logit) demand curve the zone average (Ȳ, P̄) does not lie on the true curve, so aggregate data biases both *estimation* (B₁) and *forecast* (B₂). The cause is within-zone heterogeneity, discarded by aggregation.
- The remedy of homogeneous zones fails: no zone is homogeneous on all attributes, and homogeneity is not preserved as households move through the life cycle and housing changes. Agent-based microsimulation removes the bias in principle, shifting the problem to population synthesis.
- Spatial aggregation bias assumes population and employment are uniformly distributed within the zone, that the centroid represents travel anywhere in it, and that concentrating trips at centroids is unbiased. None generally holds — employment clusters along major streets (often the zone edges) while housing sits inside.
- The transit walk-access case is sharpest: all zone-based models assume everyone walks 10 minutes to the stop, while actual walk times vary, and non-linear mode choice turns that into bias.
- Smaller zones mitigate it, constrained by the number of zones, nodes, links and connectors the licence allows and by computational burden growing as O(n²).
- Intrazonal trips have both ends at the same centroid, so assignment cannot handle them: they are stripped from the matrix, no level-of-service measures are produced, distribution and mode choice lose attributes, and network trips are underestimated.
- Adjacent-zone trips use only connectors, never real links; tolerable for car, but for transit it gives zero in-vehicle and wait time and overstates transit's appeal. Fixes: forbid connector-to-connector links, force every transit path to board a vehicle, add an adjacent-zone dummy, or make an all-walk path infeasible.
- Connectors cause "point loading" — all zone flow entering at a few nodes — and must let transit users walk past the connector stop to a better station.
- Zone population: very large zones create point loads, dominate estimation and are heterogeneous; very small ones raise synthesis variability. GTHA mean is 3581 persons (median 2858); zones above 5000 should be considered for splitting.
- Geographic consistency: TAZs should nest with Census dissemination areas and tracts so privacy-aggregated data can be mapped in, though perfect nesting is often impossible where Census boundaries ignore barriers and wards.
- TAZs must respect area and regional municipalities and should respect wards; the 46-zone Planning District system is the standard reporting aggregation but needs redesign — 50–60 PDs suggested.
- Zones must not straddle physical barriers (rivers, rail lines, motorways): meaningful centroids and connectors cannot cross them. Zones homogeneous in *land use* (parks, heavy industry, airports, pure residential) are worth defining, since they cut intrazonal work travel and improve generation prediction.
- A link running through a TAZ effectively splits it, so if the link is essential, define two TAZs either side. Avoid irregular shapes; roughly square zones give the least awkward connector geometry.
- Future years: subdivide rather than redraw, so the new system aggregates back to the base.

## Definitions
- **TAZ:** the spatial unit representing trip ends and the attributes generating demand.
- **Centroid / connector:** point representing a zone's trip ends, and the artificial link joining it to the network.
- **Intrazonal trip:** both ends in the same zone; **adjacent-zone trip:** destination zone shares a boundary with the origin zone.
- **External (halo) zone:** coarse zone outside the study area generating E-I and I-E trips.
- **Planning District:** standard aggregation of TAZs for reporting and control totals.

## Formulas and rules
- Exhaustive, mutually exclusive partition: every point belongs to exactly one TAZ; T = ΣᵢΣⱼTij.
- Computational burden grows as O(n²) in the number of zones n.
- Aggregation bias: with a non-linear P(Y) curve, (Ȳ, P̄) ≠ P(Ȳ), giving estimation bias B₁ and forecast bias B₂.
- Suggested thresholds: split zones above 5000 population; 50–60 Planning Districts for the GTHA; the 9344 DAs are a hard lower bound on spatial precision.
- Gaps: Figures 2.1–2.4 and 3.1 are graphical; bias magnitudes are not quantified in the text.

## Connects to
- [[lecture-1-introduction-four-step-model]] — where zoning and centroids are introduced.
- [[chapter-10-traffic-assignment]] — connectors, point loading and intrazonal trips as errors.
- [[chapter-4-trip-generation-modelling]] — why zonal regression explains only between-zone variation.

## Review
- Distinguish socio-economic from spatial aggregation bias and say where each bites hardest.
- Why does homogeneity not solve the socio-economic bias problem?
- Explain the adjacent-zone problem in transit assignment and give two fixes.
- What constraints stop zones from being made as small as possible?
- Why should a TAZ nest within Census geography, and what prevents perfect nesting?
- State the recommendations on zone shape and on future-year zone systems.
