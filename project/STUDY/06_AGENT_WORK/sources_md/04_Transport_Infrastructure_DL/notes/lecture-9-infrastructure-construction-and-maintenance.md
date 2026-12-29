# Infrastructure construction and maintenance

Source: knowledge/courses/transport-infrastructure-dl/text/Lecture 9 - Infrastructure Construction & Maintenance.pdf.txt

> The determination of the construction class is based on the traffic load: the load by trucks; vehicles heavier than 3.5 tons.

## Summary

Lecture 9 (Prof. Dr. Ir. Ali Pirdavani) covers road construction and road maintenance. Road construction covers construction class determination, traffic load calculation and correction factors, standard pavement structures (subbase and base types), and the three main pavement material families: asphalt, concrete, and paver (tile/element) roads. Road maintenance covers "natural engineering measures" (nature-inclusive road design and upkeep) across three categories: embankment management, water management, and road furniture (lighting, noise, curbs/drainage, and wildlife warning/deterrence systems).

## Key ideas

### 1. Road construction — construction class
- Construction class is determined by traffic load: the load from trucks (vehicles heavier than 3.5 tons).
- The total number of trucks is converted into an equivalent number of standard 100 kN axles (some standards use 80 kN); this equals the number of axles the road will endure over its lifetime.
- Construction classes range from B1 to B10 plus BF, each defined by a maximum number of 100 kN standard axles: B1 <128 million, B2 <64 million, B3 <32 million, B4 <16 million, B5 <8 million, B6 <4 million, B7 <2 million, B8 <1 million, B9 <500,000, B10 <250,000, BF not applicable. B1–B2 correspond to motorways, B3–B5 to primary roads, B6–B9 to secondary roads, and BF to bike paths.
- Design life-time by pavement type: asphalt pavements 20 years; asphalt pavements with increased-stiffness asphalt underlays 30 years; concrete pavements 30 years; tile pavements 15 years. Design life-time is explicitly stated to not equal the maintenance-free period.

### 2. Road construction — traffic load
- Traffic load variables: NVV = number of trucks over the full design life; V0-24 (AADT) = average annual daily traffic per direction; VVwd = percentage of working-day truck traffic; WDj = total working days; i = annual traffic growth (%); L = design life-time.
- Formula: NVV = V0-24 × VVwd × WDj × [(1+i)^L − 1] / i.
- Guide values when no data is available, by network level: main road network — speed 90 km/h, VVwd 20%, i 1.5%, wide-based tires 50%; supporting road network — speed 70 km/h, VVwd 15%, i 1.0%, wide-based tires 20%; local road network — speed 50 km/h, VVwd 10%, i 0.5%, wide-based tires 10%.
- Equivalent single axle load of 100 kN: N100kN = SPEC × Nas × NVV × ΠCi, where SPEC = 0.2597, and Nas (equivalent axle factor) = 4.0 for main road network, 3.0 for supporting road network, 2.5 for local road network.
- Correction factors (Ci) adjust the load up or down for several parameters: geometric properties (number of lanes; width of lane, carriageway, or bus stop) and traffic characteristics (speed limit; percentage of trucks with wide-based tires; twisting traffic).
  - Number of lanes (Cr): 1 lane → 1.00 (always if trucks can't overtake); 2 lanes → 0.93; 3 lanes → 0.86; 4+ lanes → 0.80. Rationale: on multi-lane roads, truck traffic mostly uses the rightmost lane, though sometimes others.
  - Lane/road width (Cb): wider lanes reduce rutting risk. Wide roads: 3.75 m → 0.75, 3.50 m → 0.85, 3.25 m → 0.95, ≤3.00 m → 1.00. Narrow (single-lane) roads: 5.00 m → 0.50, 4.50 m → 0.55, 4.00 m → 0.65, 3.50 m → 0.85, 3.00 m → 1.00.
  - Speed (Cs): default road structures are built for 90 km/h; slower speeds cause faster deterioration. At 10/30/50/70 km/h respectively — asphalt: 1.55/1.35/1.17/1.07; concrete: 1.00/1.00/1.00/1.00 (unaffected); tile: 1.20/1.15/1.10/1.05.
  - Wide-based tires (Cbb): trucks with wide-based tires cause more road strain. 0% → 1.00; 10% → 1.09; 20% → 1.18; 30% → 1.27; 40% → 1.36; 50% → 1.45; 60% → 1.54.
  - Twisting traffic (Cwr = 1.5): traffic at locations requiring turning (intersections, roundabouts, bus stops, chicanes); tile pavements and some asphalt types are especially sensitive to this.

### 3. Road construction — standard structures
- A standard structure = pavement + base, sitting on a subbase and the existing soil.
- Subbase requires 35 MPa carrying capacity (depends on water content). Thickness of the frost-free structure (= frost penetration depth) depends on the frost index I of the region: D(frost-free) = 5 × I. Subbase thickness HSB = D(frost-free) − H(pavement+base), and HSB must be at least 20 cm.
- Seven base types: (1) crushed stone base (continuous or non-continuous granulate distribution); (2) treated crushed stone base (treated with additives, continuous granulate distribution, types IB and IIB; or a ternary-mixture base); (3) stabilized crushed stone base (treated with additives, continuous distribution, types IA and IIA; sand concrete base, only for BF; or a base stabilizing the existing pavement with concrete); (4) dry concrete base (dry concrete, or draining dry concrete); (5) roller compacted concrete base; (6) lean asphalt base; (7) water permeable crushed stone base.
- Three main pavement material types shown in the standard-structure layering: asphalt, concrete, tiles (over base, subbase, existing soil).

### 4. Road construction — asphalt roads
- Asphalt = (crushed stone + sand + fine-grained filler) + bitumen; application-dependent variants include liquid-tight, water-permeable, and noise-reducing asphalt. Asphalt is a "Category 1" construction material: no issues for environmental quality of soil, groundwater, and surface water.
- Bitumen: an oil-based viscous fluid, very sticky, non-toxic and insoluble in water, almost water-impermeable.
- Mineral skeleton components: crushed stone (high stone content; used e.g. in water-permeable porous asphalt for heavy-duty roads), sand (classic asphalt types), filler (very dense mixtures, suitable for bridges, parking roofs, water-impermeable floors).
- Additives: mineral (e.g. glass fibers), organic (e.g. cellulose fibers), steel (steel fibers). Functions: prevent dripping of bitumen, improve bonding, change the mechanical properties of the mixture.

### 5. Road construction — concrete roads
- Two general types: concrete slabs (with joints; not reinforced, sometimes with steel mesh or steel fibers) and continuous reinforced concrete (generally no joints, but crack initiations; transversal and longitudinal reinforcement).
- Concrete slab joints control where unavoidable cracks form due to shrinkage (temperature/humidity changes); dowels transfer loads across transversal joints, tie bars are used for longitudinal joints.
- Continuous reinforced concrete: transversal and longitudinal reinforcement leads to controlled cracking; crack initiations are 40 cm long cuts in the pavement edge, preventing grouped cracks or cracks with fraying.

### 6. Road construction — paver roads
- Paver roads = small elements forming a paved surface; subdivided into natural stone pavement, brick pavement, concrete stone pavement, and tile pavement. Not suitable for fast traffic.
- Advantages: easily broken up and repaired; minimal damage makes them the preferred choice above utility lines; easy to work with height differences; elements are reusable with relatively high residual value; various patterns, materials, and colors possible.
- Layered structure (top to bottom / listed components): pavers, street layer, base, subbase, drainage, curb, foundation and support in lean concrete, and geotextile between subbase and roadbed (subgrade).

### 7. Road maintenance — why natural engineering measures
- Negative impacts of roads on nature: roads act as direct barriers to animals, causing fauna victims (roadkill) and shrinking habitat as animals avoid road surroundings; road construction causes loss of habitat; road pavement increases water run-off and decreases water permeability; disturbance from smell, noise, particles, and NOx.
- These impacts are mitigated with buffers, ecological roadsides, and ecological stepping stones.
- General natural engineering measures fall into three categories: (1) embankment management, (2) water management, (3) roadside furniture.

### 8. Road maintenance — embankment management
- Embankments serve multiple purposes: road engineering (supports the road, keeps it dry); traffic engineering (safety strip, location for road furniture); landscaping (flowery embankment aesthetics, vista of surrounding landscape); biological (habitat/corridor for animals and plants); ecological (carbon storage, pollutant capture, refuge for pollinators/pest controllers, water infiltration).
- Design considerations from a natural-engineering perspective: steepness (a slope adds extra surface for habitats — 2D vs 3D — and creates warmer microclimates, e.g. sun on tree bark at sunrise/sunset); direction (southward slopes on the north side of the road are generally warm; northward slopes on the south side are generally cool); soil type (dry soil has temperature fluctuations; wet soil has stable temperature due to evaporation); plant type (grassy embankments are managed for biodiversity benefits for insects; woody embankments provide habitats/corridors and traffic safety benefits via shadow and attention).
- Mowing management is necessary for maximum ecological result: possible from a distance (mower on an arm) or on top of the embankment (damages soil, risk of tipping over); alternative is grazing management with sheep, which requires fencing.
- De-icing salt removes/prevents snow and ice and prevents black ice, but roadside vegetation within 1 m of the road is sensitive to it: deciduous trees are more salt-resistant than coniferous trees; woody vegetation is more salt-resistant than herb-like vegetation; perennial plants are more salt-resistant than annual plants.
- Soil compaction occurs when heavy machinery drives over vulnerable, wet soils, causing harder rain infiltration and worse gas exchange (e.g. oxygen). Max soil compaction is 1.5 MPa; prevent it with road plates.
- Invasive species (species appearing in a habitat where they don't occur naturally due to human intervention) can harm native species and humans, create maintenance burdens (biomass) and traffic-safety concerns (branches). Rules: soil from outside the site must not contain seeds/parts of invasive species; infected soil is separately treated and contained to the same location; if no reuse is possible, dispose as biowaste; earthmovers must be able to recognize invasive species. Examples in Flanders: Japanese knotweed (requires digging as deep as 3–5 m, immediate transport to a certified incinerator) and giant hogweed (plant remains composted; sap contact must be prevented with protective clothing and goggles).

### 9. Road maintenance — water management
- Context: climate change in Flanders brings fewer but more intense rain showers, causing both drought and floods; water also affects traffic safety via splashes, aquaplaning, ice, and infrastructural damage.
- Water treatment priority order at road construction — "ladder of Lansink" (from most to least preferred): prevent run-off → re-use rainwater → infiltration → buffer and slowed run-off → discharge in rainwater drainage → discharge in mixed sewerage.
- "Depaving": Flanders is 16% paved (including buildings and roads), causing heat islands, flood risk, drought, and biodiversity loss. Depaving = removing pavement or making it water-permeable. For new construction: consider what pavement is absolutely necessary, where water-permeable pavement can be used, and where no pavement is needed. For existing roads: narrow lanes, remove unused pavement/parking lanes, create unpaved parking spots. Infiltrating infrastructure (porous concrete, grass tiles, gravel) should be applied only where traffic intensity is low, e.g. parking lanes.
- Ditches catch water from embankments, keeping the road surface dry, allowing infiltration, and routing surplus to a stream/body of water; a ditch should also act as a buffer, catching surplus water to prevent peak flows into streams; ditch shores should be gentle, vegetated slopes, and not too deep.
- Water storage (embankment infiltration, wading basins, buffer basins) prevents floods by storing/buffering water, letting it infiltrate or drain slowly; it can also store other water (e.g. pumped water to keep tunnels dry) and be available to water crops.

### 10. Road maintenance — road furniture
- Road furniture has negative impacts on nature via lighting, noise, and curbs/drainage features; solutions exist to limit this impact, in addition to warning and deterrence measures.
- Lighting improves traffic safety but has ecological impact; hierarchy of preference: (1) avoid lighting (ask if it's absolutely necessary); (2) dynamic lighting that only lights parts of the night (e.g. motion sensors); (3) dynamic lighting that restricts light intensity (dims rather than turns off when unneeded); (4) avoid light scattering (only light the road surface, not surroundings); (5) adjusted color spectrum (e.g. amber, which animals are less sensitive to).
- Noise prevention types: forests (limited, mostly subjective noise cancelling; a 100 m forest with mixed plants gives an extra noise-cancelling effect); noise barriers (very efficient but visually dominant — use plants, though plants may hinder the reduction effect; avoid glass if possible; moves the diffraction point much farther); ground dam (trapezoid hill of sand, soil, and stones; needs more space than a noise barrier).
- Curbs and drainage features, from an ecological standpoint: measures to block animals from falling in (sloped curb; walking space between the edge and the drainage) and measures to allow animals to climb out (amphibian stairs, bird boards, climbing mats).
- Warning systems: warning signs highlight wildlife-crossing areas so road users slow down, reducing animal crashes (e.g. sign A27 "jumping deer," or unofficial signs with other animals) — but these are frequently ignored. Wildlife detection activates the sign only when animals are present, using infrared sensors, and is effective.
- Deterrence systems keep deer and other large mammals away from the road: wildlife mirrors (reflect car light; ineffective due to habituation and poor maintenance); acoustic measures (ineffective due to habituation and traffic noise); olfactory measures (a mixture of human and predator — e.g. wolf — scent; also subject to habituation, so used only at critical periods such as migration).

## Definitions

- **Construction class:** a classification (B1–B10, BF) of road structures based on the number of equivalent 100 kN standard axles the road must endure over its lifetime.
- **Design life-time (L):** the intended service life of a pavement type before major reconstruction is needed (asphalt 20 yrs, asphalt with stiffened underlay 30 yrs, concrete 30 yrs, tile 15 yrs); explicitly not the same as the maintenance-free period.
- **Twisting traffic:** traffic at locations which require turning, such as intersections, roundabouts, bus stops, and chicanes; especially affects tile pavements and some asphalt types.
- **Standard structure:** the combination of pavement + base layers of a road, resting on a subbase and the existing soil.
- **Depaving:** removing pavement or making it water-permeable, to counter heat islands, flood risk, drought, and biodiversity loss caused by paved surfaces.
- **Ladder of Lansink (water management order):** prevent run-off → re-use rainwater → infiltration → buffer/slowed run-off → discharge in rainwater drainage → discharge in mixed sewerage.
- **Invasive species:** a species appearing in a habitat where it does not occur naturally, due to human intervention.

## Formulas and rules

- NVV = V0-24 × VVwd × WDj × [(1+i)^L − 1] / i.
- N100kN = SPEC × Nas × NVV × ΠCi, with SPEC = 0.2597; Nas = 4.0 (main), 3.0 (supporting), 2.5 (local road network).
- D(frost-free) = 5 × I (I = frost index). HSB (subbase thickness) = D(frost-free) − H(pavement+base), minimum 20 cm; subbase carrying capacity ≥35 MPa.
- Construction classes (max 100 kN standard axles): B1 <128M, B2 <64M, B3 <32M, B4 <16M, B5 <8M, B6 <4M, B7 <2M, B8 <1M, B9 <500k, B10 <250k, BF N/A.
- Correction factor for lanes (Cr): 1 lane 1.00; 2 lanes 0.93; 3 lanes 0.86; 4+ lanes 0.80.
- Correction factor for twisting traffic: Cwr = 1.5.
- Max soil compaction: 1.5 MPa.

## Gaps

- Several slides are diagram-only and could not be read as text: the "road structure calculation in practice" diagram (slide 6), the calculation-module screenshot (slide 25), the pavement-materials cross-section diagram (slide 26), the standard-structure cross-section diagrams for asphalt/concrete/tile pavements (slides 21–24), the paver-road layered cross-section labels beyond the 8 listed components (slide 38), and the embankment-impacts diagram (slide 40, labels captured but full figure not readable).
- The construction-class calculation module is referenced as "(Dutch)" with a link to brrc.be, but its actual interface/inputs are not described beyond the screenshot reference.
- Exact figures for "general natural engineering measures" categorization (slide 41) are given as a 3-item list only; any accompanying diagram content was not extractable.

## Connects to

- [[lecture-8-design-for-vrus-and-pt]] - pavement material families (asphalt, concrete, tiles) discussed here for road construction parallel the cycle-path material comparison (flatness, lifespan, maintenance, vibration comfort) given for cyclist infrastructure; twisting traffic and bus stops are also shared concepts.
- [[lecture-3-cross-section-design]] - lane width and number of lanes, used here as correction factors for pavement load, are core cross-section design parameters.
- [[lecture-6-road-safety-analysis]] - road/pavement condition (wet, dry, snow/ice, obstacles) recorded in AVOC maneuver diagrams links to the construction/maintenance factors (grip, smoothness, drainage) covered here.

## Review

- How is the construction class of a road determined, and what range of classes exists from B1 to BF?
- Write out the NVV formula and explain each variable.
- Why does twisting traffic receive a correction factor of 1.5, and which pavement types are most sensitive to it?
- What is the "ladder of Lansink" and in what order should water treatment options be applied at road construction?
- Name the three categories of general natural engineering measures and give one maintenance consideration from each.
- Why is de-icing salt a concern for roadside vegetation, and which plant types are more salt-resistant?
- Compare wildlife warning systems and deterrence systems in terms of effectiveness and why.
