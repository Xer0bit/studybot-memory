# Transport Modelling — Cheat Sheet Book

## T01 · Transport planning and the role of models
CORE: Models simplify the system from one viewpoint; demand is derived and peaking, supply lumpy, and unpriced congestion misallocates road space.
- Demand is derived, differentiated by purpose and time of day, spatial and dynamic; coarse units hide this.
- Supply is a service that cannot be stocked; infrastructure is lumpy and takes 5-15 years to implement.
- Congestion is the classic unpriced externality: the marginal vehicle delays all others, more so at high flow.
- Vicious circle: income -> car ownership -> fewer passengers -> higher fares -> more car use.
- Substantive rationality (known objectives, CBA) contrasts with muddling through; real organisations mix both.
DEF: Model — simplified representation of the system of interest, specific to a problem and a viewpoint | Network equilibrium — no traveller can reduce path cost by switching routes | System equilibrium — consistency between the trip matrix and the costs its flows imply
FORMULA: C_m,a = C_a(V_a) + V_a * dC_a/dV_a, i.e. average cost plus the delay imposed on others
FORMULA: S = f(Q, V, M); Q = f(I, M); D = f(S, A)
Q: Why is congestion an unpriced externality, and what does the marginal cost formula add to average cost?
TRAP: Quoting passenger-km as if demand were homogeneous.

## T02 · Model specification, calibration and validation
CORE: Specification, calibration and validation are three separate jobs, and a good base-year fit is necessary but never sufficient.
- Accuracy is agreement with true values; precision is the units of measurement.
- Specification has three layers: structure, functional form, and variable specification.
- Calibration optimises goodness of fit; estimation finds the parameters making the observed data most likely.
- Validation needs data not used in estimation; cross-sectional data embed one history and cannot discriminate formulations.
- Revealed preference cannot handle unobservable attributes or options that do not yet exist; stated preference fills that gap.
DEF: Calibration — choosing parameters to optimise goodness of fit | Validation — testing the model against data not used in its estimation | Level of service — speeds, times, waiting and walking times and price effects describing supply quality
FORMULA: Y = f(X, theta), with X the explanatory variables and theta the parameters
Q: Why is a good base-year fit not sufficient validation, and which data does validation need instead?
Q: When must stated preference replace revealed preference, and what is its main weakness?
TRAP: Reporting precision, the number of decimals, as if it were accuracy.

## T03 · Mathematical prerequisites
CORE: The toolkit is school algebra plus calculus: matrix notation for OD tables, the Lagrangian for constrained maxima, elasticities and the EV1 distribution.
- Two subscripts make a matrix; matrix multiplication is non-commutative and division needs an inverse.
- Stationary points solve f'(x)=0; f''(x)<0 maximum, f''(x)>0 minimum, f''(x)=0 inflexion.
- Elasticity is the percentage response of y to a percentage change in x; PT fare elasticity is -0.33.
- Normal: 68.20% within mu+/-sigma, 95.44% within 2 sigma, 99.73% within 3 sigma, 95% within 1.96 sigma.
- EV1 (Gumbel) is closed under maximisation and the difference of two i.i.d. EV1 is logistic, which gives logit.
DEF: Lagrangian multiplier — extra variable allowing a constrained extremum to be found by unconstrained differentiation | Hessian matrix — matrix of second-order partial derivatives | Log-likelihood — logarithm of the likelihood, maximised because the maximum is the same
FORMULA: E(y, x_i) = (dy/dx_i) * (x_i/y)
FORMULA: L = f(x) + sum_k lambda_k [r_k(x) - b_k]; solve dL/dx_i = 0 and dL/dlambda_k = 0
Q: Why does the EV1 distribution matter for the logit family?
Q: Give the elasticity formula and interpret a fare elasticity of -0.33.
TRAP: Calling a stationary point a maximum without checking that f''(x) < 0.

## T04 · The four-step model and its inputs
CORE: Generation, distribution, modal split and assignment run in sequence, and assignment's implied times must be fed back until consistent.
- Inputs: zoning system, land use, coded networks with attributes, and level-of-service matrices, for base and future years.
- Every zone has a centroid, joined to the network by an artificial connector link.
- Productions and attractions are trip-ends, not flows; rows are origins, columns destinations.
- Assignment yields link flows, hence travel times, which are compared with those assumed in distribution and modal split.
- Assignment is normally done separately per mode; several routes usually exist even within one mode.
DEF: Trip-end — a production or attraction total, the output of generation before any OD pairing | OD matrix — two-dimensional table of trips, rows origins, columns destinations | Modal split — distribution of trips over the available modes of transport
FORMULA: generation (O_i, D_j) -> distribution (T_ij) -> modal split (T_ij^k) -> assignment (V_a)
FORMULA: sum_i O_i = sum_j D_j = T over a sufficiently long period; if not, balance before distribution
Q: Why does the assignment stage force iteration of the earlier stages?
Q: Why must zones and network be explicitly connected, and which two elements do it?
TRAP: Treating the sequence as one-way and skipping the feedback loop.

## T05 · Traffic analysis zones and aggregation bias
CORE: Zones fix the spatial precision of the whole model, and coarse zones bias both estimation and forecast through non-linearity.
- TAZs partition the area exhaustively and exclusively; computational burden grows as O(n^2) in the number of zones.
- Socio-economic bias: with a non-linear demand curve the zone mean (Y-bar, P-bar) is off the true curve.
- Homogeneity fails: no zone is homogeneous on all attributes, and households move through the life cycle.
- Intrazonal trips cannot be assigned, produce no level-of-service and underestimate network trips.
- Adjacent-zone trips use only connectors, giving zero in-vehicle and wait time and overstating transit's appeal.
DEF: TAZ — spatial unit representing trip ends and the attributes generating demand | Centroid — point representing a zone's trip ends, joined to the network by an artificial connector | External (halo) zone — coarse zone outside the study area generating E-I and I-E trips
FORMULA: bias B1 (estimation) and B2 (forecast) arise when (Y-bar, P-bar) != P(Y-bar); cure is smaller zones
FORMULA: split zones above 5000 population; 50-60 Planning Districts for the GTHA; 9344 DAs are the lower bound
Q: Distinguish socio-economic from spatial aggregation bias and say where each bites hardest.
Q: Explain the adjacent-zone problem in transit assignment and give two fixes.
TRAP: Assuming homogeneous zones remove the aggregation bias.

## T06 · Trip generation: productions and attractions
CORE: Generation predicts each zone's trip-ends independently of the other end, which is what lets the two be modelled separately.
- Production is the home end of an HB trip; attraction is its non-home end.
- Production drivers: income, car ownership, family size, household structure, land value, density, accessibility.
- Accessibility is the only route to elastic generation, is rarely used, and its omission is a major shortcoming.
- Attraction drivers: roofed commercial, industrial and service space, zonal employment, sometimes accessibility.
- NHB trips are only 15-20% of travel; freight is about 15% of traffic on the main road network.
DEF: Trip production — home end of an HB trip, or origin of an NHB trip | Tour — trips of which the first starts at home and the last ends there | Sojourn — a short stay at a location with an associated purpose
FORMULA: growth factor T_i = F_i * t_i, with F_i = f(P_i^d, I_i^d, C_i^d) / f(P_i^c, I_i^c, C_i^c)
FORMULA: P_i = rate * inhabitants; A_j = rate * jobs
Q: Why is omitting accessibility from generation treated as a major shortcoming?
Q: Distinguish a tour from a trip, and a home-based from a non-home-based trip.
TRAP: Calling a production a flow: it is a trip-end and must be balanced first.

## T07 · Regression and category models
CORE: Regression is the standard tool and category analysis the robust alternative, but both respond only through their explanatory variables.
- Least squares needs equal variance, means on a straight line, independent Y, and E(e|X) = 0 for BLUE.
- Omitting a correlated variable biases the rest: dropping car ownership inflates the income coefficient.
- Rates beat totals in zonal regression: totals bring heteroskedasticity and inflated R2 from zone size.
- Category analysis needs at least 50 observations per stratum: 108 strata means 5400 households, 324 means 16200.
- Category analysis equals regression on category dummies (Goodman), which restores R2, t- and F-tests.
DEF: BLUE — best linear unbiased estimator, the Gauss-Markov result | Heteroskedasticity — error variance varying across observations | Person-category model — generation model built on trip-maker classes instead of households
FORMULA: t_p(h) = T_p(h)/H(h); O_i^p = sum_h a_i(h) * t_p(h); a_i(h) = H_i * phi(h)
FORMULA: t = (b_hat - b)/s_b, reducing to b_hat/s_b under H0: b = 0
Q: Why do rates rather than totals enter a zonal regression, and what does each bring?
Q: Give three advantages and three disadvantages of category analysis.
TRAP: Comparing R2 across models with different dependent variables.

## T08 · Balancing trip ends
CORE: Balancing scales one set of trip ends so the totals match before distribution, and attractions are the set that gets scaled.
- Balancing is a precondition for distribution, is often violated in practice, and is fixed by one factor.
- The production model is usually the more accurate, resting on household characteristics, so attractions absorb the adjustment.
- Exercise form: production at 0.25 work trips per inhabitant, attraction at 1 per job, then test and balance.
- After balancing, sum_j D_j = T = sum_i O_i exactly, which is what lets Furness converge.
DEF: Balancing — scaling productions or attractions so their totals are equal across all zones | Trip-end — a production or attraction total before OD pairing | Balancing factor — the multiplier f applied to every attraction so the totals match
FORMULA: T = sum_i O_i; f = T / sum_j D_j; D_j <- f * D_j
Q: Why are attractions rather than productions scaled during balancing?
TRAP: Adjusting the trusted production totals, or leaving the totals unequal before Furness.

## T09 · Distribution: growth factors and Furness
CORE: Growth factors update an observed matrix, and the doubly constrained case needs two interdependent factors per zone, found by iteration.
- Uniform growth applies one factor to every cell and is defensible only for very short horizons.
- Singly constrained factors apply to whole rows (tau_i) or columns (tau_j) and leave the other margin free.
- Furness (Fratar) alternates row and column scaling and typically reaches 3-5% of target in a few iterations.
- It converges only if the two sets of trip ends sum to the same total T.
- Growth factors preserve the base pattern, cannot fill unobserved cells, and are blind to cost.
DEF: Growth factor — ratio of future to base-year trips, applied to cells or to margins | Doubly constrained model — both productions and attractions fixed, needing two factors per zone | Furness — iterative row-then-column scaling until both margins equal their targets
FORMULA: T_ij = tau * t_ij; T_ij = tau_i * t_ij or tau_j * t_ij; T_ij = t_ij * a_i * b_j
FORMULA: set every b_j = 1 -> solve a_i from row targets -> solve b_j from column targets -> repeat
Q: Why can the doubly constrained problem not be solved by averaging the two growth factors?
Q: What condition on the trip ends must hold before the iteration can converge?
TRAP: Stopping after the row half-iteration when the row error already looks small.

## T10 · Distribution: gravity models
CORE: Flows are proportional to both trip ends and to a deterrence function of separation cost, with balancing factors imposing the constraints.
- Casey's form used population and d^-2; later forms use the trip ends and a generalised cost deterrence.
- Three deterrence functions: exponential, power and combined; they differ at the short and long ends of the TLD.
- Balancing factors A_i and B_j are interdependent, so they need the same iteration as Furness.
- Worked example: exponential deterrence with beta = 0.10, cost in minutes, 1% tolerance, met after four iterations.
- Policy content sits entirely in the cost function and no base matrix is needed; the cost is arithmetic.
DEF: Deterrence function — decreasing function of travel cost giving the relative willingness to travel | Skim matrix — matrix of travel costs between all zone pairs, extracted from the network model | Base matrix — first unconstrained matrix scaled by a global factor, the start of the iterations
FORMULA: T_ij = A_i O_i B_j D_j f(c_ij); A_i = 1/sum_j B_j D_j f(c_ij); B_j = 1/sum_i A_i O_i f(c_ij)
FORMULA: f(c_ij) = exp(-beta c_ij); c_ij^(-n); c_ij^n * exp(-beta c_ij)
Q: Write the three deterrence functions and say which part of the trip length distribution each fits badly.
Q: Why must the balancing factors be computed iteratively rather than in one pass?
TRAP: Fitting beta by curve-fitting while A_i and B_j also depend on beta.

## T11 · Entropy, generalised cost and calibrating beta
CORE: Maximising entropy subject to trip-end and cost constraints generates the gravity model, and beta is identified by the trip length distribution.
- Constraints sum_j T_ij = O_i and sum_i T_ij = D_j together define the doubly constrained form.
- Origin and destination constraints give A_i O_i B_j D_j; adding sum T_ij c_ij = C gives exp(-beta c_ij).
- Using sum T_ij log c_ij = C gives the power form; both constraints give the combined form.
- Beta is in inverse cost units, is first set as 1/average travel cost, and cannot be borrowed elsewhere.
- Calibration separates A_i, B_j (Furness) from beta, fitted to match MTLD to OTLD; Hyman's secant method is robust.
DEF: Generalised cost — weighted combination of time, cost and penalty attributes expressing perceived disutility | Entropy — log of the number of micro states consistent with a meso state | TLD — trip length or cost distribution, observed (OTLD) or modelled (MTLD)
FORMULA: C_ij = a1 t_v + a2 t_w + a3 t_t + a4 t_n + a5 F_ij + a6 phi_j + delta
FORMULA: log W = log T! - sum(T_ij log T_ij - T_ij); T_ij = A_i B_j O_i D_j exp(-beta c_ij)
Q: Derive the gravity model from entropy maximisation under three constraints.
Q: What identifies beta, and why can it not be calibrated by ordinary curve fitting?
TRAP: Borrowing a beta estimated on another area or another cost unit.

## T12 · Modal split and binary logit
CORE: Mode choice compares perceived costs through a logit, and it is really decided at tour level, not trip by trip.
- Determinants group into the trip maker, the journey, and the facility's quantitative and qualitative attributes.
- Trip-end models use only person characteristics and are defeatist: no policy lever can change the outcome.
- Post-distribution models include journey and modal attributes but lose person characteristics into the matrix.
- One beta cannot control both dispersions, so beta goes to destination choice, lambda to mode.
- Calibration is Berkson-Theil: regressing log[P1/(1-P1)] on the cost difference gives lambda, about 0.72 in the example.
DEF: Diversion curve — empirical S-curve relating modal share to cost difference | Structural parameter — lambda or phi governing dispersion, subject to beta <= lambda | Modal split — proportion of trips between i and j allocated to each mode
FORMULA: P_ij1 = 1/[1 + exp(-lambda(C_ij2 - C_ij1))]; P_ij1 = exp(-beta C_ij1)/sum_k exp(-beta C_ijk)
FORMULA: log[P1/(1 - P1)] = lambda(C2 - C1) + lambda delta
Q: How is a binary logit calibrated from aggregate modal shares?
Q: Why are trip-end modal split models described as defeatist?
TRAP: Reading a cost difference as a share without passing it through the S-curve.

## T13 · Composite cost, nesting and direct demand
CORE: Lower-level choices enter the upper level only through a logsum, and the red bus/blue bus test shows why nesting is needed.
- The logsum satisfies K <= min(C_k), approaches it as lambda -> infinity, and dK/dC_k = P_k.
- Weighted average K = sum P_k C_k is wrong: an expensive new mode would raise composite cost.
- Flat N-way logit ignores correlation: splitting the bus fleet cuts car share from 0.5 to 0.33.
- With lambda_1 = lambda_2 nesting collapses to the trinomial logit and P = 1/3.
- Direct demand models estimate generation, distribution and mode choice in one multiplicative equation.
DEF: Composite cost — -(1/lambda) log sum_k exp(-lambda C_ijk), the inclusive value of the lower level | Direct demand model — one equation relating demand to activity, socio-economic and level-of-service variables | Nesting — grouping correlated options so the logit respects their similarity
FORMULA: K_ij = -(1/lambda) log sum_k exp(-lambda C_ijk), with beta <= lambda
FORMULA: SARC T_ijk = phi(P_i P_j)^theta_k1 (I_i I_j)^theta_k2 * prod_m [(t_ijm)^alpha_km1 (c_ijm)^alpha_km2]
Q: Show that a weighted-average composite cost is misspecified, and give the logsum instead.
Q: What does the red bus/blue bus example show, and how does nesting fix it?
TRAP: Aggregating modes with a weighted average cost instead of the logsum.

## T14 · Traffic assignment: Wardrop and algorithms
CORE: Assignment loads a fixed matrix so that used routes carry equal minimum cost, and only equilibrium methods satisfy that.
- Network equilibrium holds the matrix fixed; system equilibrium lets demand respond until matrices and costs agree.
- Wardrop 1: used routes equal and minimum cost; Wardrop 2 minimises total or average cost.
- All-or-nothing loads each O-D pair on one route and is the building block for the other methods.
- Cost-flow functions must be monotone non-decreasing, continuous, differentiable, and allow an overload region.
- Speed-change methods oscillate, incremental loading cannot correct an early mistake, MSA converges but slowly.
DEF: All-or-nothing — all trips of an O-D pair loaded onto the single minimum-cost route | User equilibrium — Wardrop's first principle, equal minimum cost on used routes | System optimum — Wardrop's second principle, total or average cost minimised
FORMULA: BPR t = t_0[1 + alpha(V/Q)^beta]; Smock t = t_0 exp(V/Q_s); Overgaard t = t_0 alpha beta^(V/Q)
FORMULA: delta = sum T_ijr (C_ijr - C_ij*) / sum T_ij C_ij*
Q: State Wardrop's two principles and explain why pricing is needed for the second.
Q: Why does incremental assignment fail in the bypass example?
TRAP: Reporting an incremental or speed-change result as an equilibrium solution.

## T15 · Transit assignment and common lines
CORE: Transit assignment adds frequency-based capacity, waiting and transfers, and the common lines problem of boarding the first arrival.
- Five differences: line sections with frequency-based capacity, passengers not vehicles, complex fares, interchange penalty, common lines.
- Frequency-proportional allocation shortens the expected wait: 18 services per hour means 3 minutes 20 seconds.
- Strategy-based assignment (Spiess and Florian) minimises in-vehicle plus waiting time under flow conservation.
- De Cea and Fernandez hyperbolic version: 2.5 times faster than Florian-Spiess, 50 times faster than conventional.
- Walk, transfer and park-and-ride are coded as links; wait is (h^2+sigma^2)/2h, or h/2 for regular service.
DEF: Common lines — parallel transit services among which passengers board the first arrival | Strategy — rules allowing a passenger to reach the destination from any node | Strategy-based assignment — minimising in-vehicle plus waiting time subject to v_s <= f_s w_jk
FORMULA: C_ij = a1 t_v + a2 t_w + a3 t_t + a4 t_n + a1 delta_n + a5 F_ij
FORMULA: t_w = (h^2 + sigma^2)/(2h); regular service gives h/2
Q: Why is the common lines problem central to transit assignment?
TRAP: Loading every passenger on the fastest line and overstating its share.

## T16 · Goodness of fit, GEH and model limitations
CORE: Model quality is judged against independent counts with GEH, and only after the network itself has been verified.
- GEH below 5 is a good hourly match, 5 to 10 warrants investigation, above 10 signals a problem.
- 60-85% of modelled volumes should lie below GEH 5; screenlines above 4 indicate poor fit.
- Practical order: verify the network first, the largest error source, then fit cost weights, then tune dispersion.
- Limitations: incomplete networks, end effects at centroids, unrepresented turning movements, intrazonal trips, day-to-day variability.
- Steady state underestimates delay because queues spill into the next period.
DEF: GEH — empirical statistic comparing modelled and observed flows | Validation — checking against data not used in estimation, e.g. screenline counts | Cost-flow function — relation giving link cost as a function of the flow on it
FORMULA: GEH = sqrt{2(O_i - E_i)^2/(O_i + E_i)}
Q: Which GEH thresholds indicate a good hourly match, and what share of volumes should meet them?
TRAP: Calibrating before the network has been verified.

## T17 · Mode choice worked: simultaneous split and the MNL property
CORE: Simultaneous distribution-modal split runs the same doubly constrained procedure per mode, then splits each cell by cost-function-value share; sequential split adds a Gumbel error to utility and gives the Multinomial Logit.
- Simultaneous workflow: cost-function value per mode and zone pair, summed, uniform growth factor to a base OD matrix, doubly constrained iteration to tolerance, then per-cell mode split = that mode's cost function value / sum of all modes' values for the cell.
- Worked split for cell AA: 53.88 total x 0.70599/(0.70599+0.61598) = 28.77 car trips.
- Sequential split rests on random utility theory: each person's utility is an observed term plus a Gumbel-distributed random term; choosing the alternative with highest total utility gives the MNL choice probability.
- Utility depends on person-related (licence, age, income), alternative-specific (transfer, cost) and trip-related (distance) characteristics.
- MNL invariance: adding the same constant to every alternative's utility leaves every choice probability unchanged, which is why one alternative's utility can be fixed to 0.
DEF: Simultaneous distribution-modal split — a per-mode distribution model with trips split in proportion to cost-function value | Gumbel distribution — the error distribution assumed for the random utility component, close to Gauss | Reference alternative — the alternative whose utility is fixed at 0 using the MNL's constant-invariance
FORMULA: per-cell mode split = mode's cost function value / sum over modes of their cost function values
Q: Why does simultaneous mode split need one distribution model per mode rather than one overall model, and what MNL property lets you fix one alternative's utility to 0?
TRAP: Running one shared distribution model across all modes when each mode has its own travel time between the same zone pair.

## T18 · Traffic assignment worked: shortest path, Wardrop and incremental loading
CORE: All-or-Nothing loads every OD pair onto its single shortest path; Wardrop's 1st principle defines equilibrium; Incremental Assignment approximates it by loading the matrix in fractions.
- All-or-Nothing: all trips between an OD pair go on the one shortest path, no split across alternative routes.
- Wardrop's 1st principle (1952): with full knowledge and identical perception of resistances, traffic self-distributes so no traveller can cut their own travel time by switching routes; all used routes between an OD pair then share the same minimum resistance, unused routes have higher resistance.
- Incremental Assignment: split the OD matrix into fractions (example [0.4, 0.3, 0.2, 0.1]), run All-or-Nothing per increment, update link costs after each increment before loading the next.
- Worked example: 2000 trips split 0.4/0.3/0.2/0.1 give loads of 800/600/400/200 in sequence; the method does not necessarily converge to Wardrop equilibrium because early increments' volumes are never revisited.
- Method of Successive Averages (MSA) is named as the second equilibrium-seeking algorithm for the course, after Incremental Assignment.
DEF: All-or-Nothing assignment — every OD trip loaded onto its single shortest path | Wardrop's 1st principle — equilibrium where no traveller can reduce resistance by switching routes | Incremental Assignment — loading the OD matrix in successive fractions with cost updates between them
FORMULA: Incremental Assignment increments example: [0.4, 0.3, 0.2, 0.1] of total OD matrix, each followed by All-or-Nothing loading and a link-cost update
Q: Why doesn't Incremental Assignment necessarily converge to Wardrop's equilibrium, and what is its main practical advantage anyway?
TRAP: Assuming All-or-Nothing assignment already represents equilibrium — it ignores congestion feedback entirely.

## T19 · Dijkstra's algorithm: finding the shortest path
CORE: Every assignment type starts from the shortest path between origin and destination; a naive "always take the cheapest next link" rule gets this wrong, so Dijkstra's algorithm is used instead.
- A greedy step-by-step nearest-link approach is shown explicitly labelled WRONG on one slide, then the correct result on the next — proving the naive rule does not reliably find the true shortest path.
- Dijkstra's algorithm (Edsger W. Dijkstra, 1956) is the named solution for single-source shortest path; Google Maps is cited as an example application.
- Six-step procedure: (1) mark all nodes unvisited, (2) set start node's tentative distance to 0 and all others to infinity, set start as current, (3) for the current node, calculate tentative distances to all unvisited neighbours through it, (4) keep the smaller of the new vs existing tentative distance for each neighbour, (5) mark the current node visited and remove it from the unvisited set, (6) stop if the destination is visited, otherwise set the unvisited node with smallest tentative distance as the new current node and repeat from step 3.
- A tentative distance is the working best-known distance from the start node, updated only downward as shorter paths through visited nodes are found.
DEF: Dijkstra's algorithm — single-source shortest-path algorithm maintaining tentative distances and finalising the closest unvisited node each iteration | Tentative distance — the current best-known distance estimate to a node, start at 0, all others at infinity | Unvisited set — nodes not yet finalised; a node leaves this set once all its neighbours are considered
FORMULA: Update rule — new tentative distance (via current node) replaces the old one only if it is smaller
Q: Walk through why the naive greedy nearest-link rule can give the wrong shortest path, and list Dijkstra's six steps in order.
TRAP: Taking the locally cheapest next link at each step instead of running the full tentative-distance comparison — that is exactly the greedy mistake the lecture labels WRONG.

## NUMBERS TO QUOTE

- Normal mass within mu +/- 1.96 sigma: 95%
- Public transport demand elasticity with respect to fares: about -0.33
- Infrastructure lead time from planning to implementation: 5-15 years
- Bus flows cited for emerging cities: 400-600 buses per hour one-way
- Non-home-based share of all travel: 15-20%
- Freight share of traffic on the main road network: 15%
- Freight share on the urban network: 2-20%
- Santiago AM peak compulsory trips: 87.18%
- Growth-factor overestimate in Example 4.1: 42%
- Monmouthshire category model: 108 categories from 4000 households, 50-observation rule met in 18 cells
- Minimum sample at 50 observations per stratum: 5400 households at 108 strata, 16200 at 324
- Published accessibility coefficients: 0.07-0.33
- Estimated distance exponents: 0.6-3.5
- GTHA mean zone population: 3581 persons, median 2858; split zones above 5000
- Planning Districts suggested for the GTHA: 50-60, against 9344 dissemination areas
- Sparse matrix illustration: 500 zones, 250 000 cells, 2.5 million peak trips, about 10 trips per cell
- Braess's paradox travel time: 38 min before, 46 min after
- Bypass example at V = 2000: equilibrium 1400/600 at 22 min; incremental loading stalls at 800/1200 with delta = 0.095
- Binary logit calibration worked example: lambda about 0.72, delta about 3.15
- Transit common lines wait: 18 services per hour gives 3 minutes 20 seconds
- Mode-split worked example: car 10 min tt gives cost value 0.62304 (85.7% share); bike 30 min gives 0.10387 (14.3%)
- Incremental Assignment worked example: 2000 trips split 0.4/0.3/0.2/0.1 give 800/600/400/200 per increment
- Dijkstra's algorithm developed by Edsger W. Dijkstra in 1956

## TOP TRAPS

- Averaging origin and destination growth factors instead of running Furness.
- Calibrating beta by curve fitting while A_i and B_j also depend on beta.
- Scaling the productions when the production model is the more accurate one.
- Using a weighted average instead of a logsum for composite cost.
- Reporting an incremental or speed-change result as an equilibrium solution.
- Treating trip-ends as flows, so distribution starts from unequal totals.
- Claiming validation on the strength of a good base-year fit.
- Loading all transit passengers on the fastest line, ignoring common lines.
