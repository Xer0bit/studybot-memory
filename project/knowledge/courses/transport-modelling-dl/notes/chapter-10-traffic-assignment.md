# Chapter 10: traffic assignment

Source: knowledge/courses/transport-modelling-dl/text/Chapter 10_(Traffic)Assignment_Modelling Transport, 4th Edition  -Wiley (2011).pdf.txt

> Under equilibrium conditions traffic arranges itself in congested networks such that all used routes between an O–D pair have equal and minimum costs while all unused routes have greater or equal costs.

## Summary
Step 4: loading a fixed trip matrix onto a network. Covers the cost-flow functions that stand for supply, the classification of methods, tree building, Wardrop's principles and the algorithms approximating them, the peculiarities of transit assignment, and limitations and goodness-of-fit practice.

## Key ideas
- The network model is only a cost model: it says how costs change with demand, not how supply will be changed. *Network* equilibrium holds the matrix fixed and lets routes adjust; *system* equilibrium lets demand respond so matrices and costs become consistent.
- Route choice is approximated by time and money. Time plus distance explains only 60–80% of observed routes; the rest is perception, imperfect information and habit. Divergence arises from differing perceptions of "best" and differing knowledge — handled by user classes and stochastic effects respectively.
- Classification: single vs multiple user classes × capacity restraint × stochastic effects — from all-or-nothing through Wardrop equilibrium and pure stochastic (Dial, Burrell) to stochastic user equilibrium.
- All-or-nothing assumes no congestion and homogeneous perception, so all i→j trips take one route: a "desire line" and a building block for other methods.
- Stochastic methods represent perception variability: simulation-based (Burrell: sample perceived link costs around engineering cost, split demand into N segments, build minimum perceived cost paths) and proportion-based (Dial). Burrell's weaknesses are independence of perceived costs and no congestion; Dial's is treating all routes as equally plausible, biasing flow toward dense short-link networks and ignoring correlation.
- Cost-flow functions should be realistic, monotone non-decreasing, continuous and differentiable, and allow an overload region without infinite travel time.
- Wardrop's first principle (user equilibrium): used routes have equal, minimum cost, unused routes cost at least as much. Second principle (system optimum): total or average cost is minimised. They differ; pricing pushes selfish toward social equilibrium.
- Convergence is measured by δ = ΣTijr(Cijr − Cij*)/ΣTijCij*, the relative excess cost on suboptimal routes.
- Heuristics: hard and soft speed-change methods oscillate and never converge; incremental assignment loads fractions (e.g. 0.4/0.3/0.2/0.1) but cannot correct an early mistake; MSA converges but slowly.
- Worked bypass/town-centre example: tᵦ = 15 + 0.005Vᵦ, tₜ = 10 + 0.02Vₜ, so Vᵦ = 0.8V − 200, meaningful only for V ≥ 250; at V = 2000 the equilibrium is 1400/600 at 22 min. Incremental loading stalls at 800/1200 with δ = 0.095; MSA reaches equilibrium only at iteration 10.
- Braess's paradox: adding capacity can raise every traveller's time (38 min before, 46 min after); Steinberg and Zangwill showed the conditions are not unusual, and tolling or closing the perverse link restores the better outcome.
- Transit assignment differs on five counts: line sections with frequency-based capacity; passengers rather than vehicles (walk/transfer links, park & ride); complex fares; a generalised cost with an interchange penalty; and the common lines problem.
- Common lines: passengers choose a *set* of attractive lines and board the first arrival, so naive all-or-nothing overstates the fastest line; frequency-proportional allocation gives a shorter expected wait (18 services/hour → 3 min 20 s).
- Strategy-based assignment (Spiess and Florian) minimises in-vehicle plus waiting time subject to flow conservation and vₛ ≤ fₛwjk, then splits route-section flows by frequency. De Cea and Fernández solve the hyperbolic version, about 2.5 times faster than Florian–Spiess and nearly 50 times faster than conventional methods.
- Limitations: incomplete networks (rat-runs misread as generated traffic), end effects near centroids, unrepresented turning movements, intrazonal trips, uncertain perceived costs, perfect information, day-to-day variability, cost-flow separability, and dynamics (queues spilling into the next period, so steady state underestimates delay).
- Goodness of fit: plot modelled vs observed flows with slope, intercept and R²; compute RMSE; use GEH. GEH < 5 is a good hourly match, 5–10 warrants investigation, > 10 signals a problem; 60–85% of volumes should be below 5; screenlines above 4 indicate poor fit.
- Practical order: verify the network first (the largest error source), then fit cost weights, then tune dispersion.

## Definitions
- **All-or-nothing:** all trips of each O-D pair loaded onto the single minimum-cost route.
- **Wardrop's first principle:** user equilibrium; **second principle:** system optimum.
- **Common lines:** parallel transit services among which passengers board the first arrival.
- **Strategy:** rules allowing a transit passenger to reach the destination from any node.
- **GEH:** empirical statistic comparing modelled and observed flows.

## Formulas and rules
- Cost-flow: Cₐ = Cₐ({V}); separable case Cₐ = Cₐ(Vₐ).
- Marginal cost: Cmₐ = Cₐ(Vₐ) + Vₐ·∂Cₐ/∂Vₐ.
- BPR: t = t₀[1 + α(V/Q)^β]; Smock: t = t₀exp(V/Qₛ); Overgaard: t = t₀αβ^(V/Q).
- Akçelik: t = t₀ + 0.25T(x − 1) + √{(x − 1)² + 8J_A x/(QⱼT)}; J_A = (2Qⱼ/T)(t_c − t₀)².
- Wardrop indicator: δ = ΣTijr(Cijr − Cij*)/ΣTijCij*.
- Dial: Tijr = Tijexp(−θCijr)/Σᵣexp(−θCijr).
- Transit cost: Cij = a₁t^v + a₂t^w + a₃t^t + a₄t^n + a₁δⁿ + a₅Fij.
- Transit waiting: t_w = (h² + σ²)/2h; regular service gives h/2.
- Strategy LP: minimise Σvₛtₛ + Σwjk s.t. conservation and vₛ ≤ fₛwjk; line split vₛ = fₛvᵣ/fᵣ.
- GEH: √{2(Oᵢ − Eᵢ)²/(Oᵢ + Eᵢ)}.

## Connects to
- [[chapter-1-introduction-and-transport-planning]] — network vs system equilibrium framing.
- [[chapter-5-trip-distribution-modelling]] — where assigned costs feed back.
- [[chapter-6-modal-split-and-direct-demand]] — logit route choice and correlation.
- [[traffic-zone-guidance-taz-design]] — centroids, connectors and intrazonal trips.

## Review
- State Wardrop's two principles and why pricing is needed for the second.
- Why does incremental assignment fail in the bypass example?
- What four properties should a cost-flow function have?
- How does MSA differ from incremental loading, and what is φ?
- Explain Braess's paradox with the 38 and 46 minute figures.
- Why is the common lines problem central to transit assignment?
- Which GEH thresholds indicate a good hourly match?
