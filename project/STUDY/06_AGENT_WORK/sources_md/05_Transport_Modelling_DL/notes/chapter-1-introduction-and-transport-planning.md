# Chapter 1: transport planning, modelling and decision making

Source: knowledge/courses/transport-modelling-dl/text/Chapter 1_Introduction_Modelling Transport, 4th Edition  -Wiley (2011).pdf.txt

> A model is a simplified representation of a part of the real world–the system of interest–which focuses on certain elements considered important from a particular point of view.

## Summary
Frames transport modelling as an aid to planning, characterises the demand and supply sides of transport systems and the equilibria between them, and sets out the criteria for choosing a modelling approach. It ends with the classic four-stage model, its logical weaknesses, and the case for continuous planning supported by monitoring.

## Key ideas
- Models are problem- and viewpoint-specific simplifications. Mathematical models replicate behaviour through equations and give common ground for policy debate, but their validity is limited to a range of problems under specific conditions.
- Demand is derived, highly differentiated (by time of day, purpose, cargo, speed, frequency), spatial and dynamic (peaks). Tonne- and passenger-kilometres are coarse units that hide the differentiation.
- Supply is a service, not a good: it cannot be stocked and must be consumed where and when produced. Infrastructure is "lumpy", takes 5–15 years from planning to implementation, and is often provided separately from the service, complicating pricing.
- Pricing matters because resources are misallocated when users do not perceive marginal cost; road space is seldom charged directly, and congestion is the classic unpriced externality — the marginal vehicle delays all others, more so at high flow.
- The car/public-transport vicious circle: income → car ownership → fewer bus passengers → higher fares or lower frequency → car more attractive → congestion and lower bus mileage → higher operating costs → further fare rises. Bus priority, subsidies and car restraint break it. The diagram is a "structural model" and must be revised for other contexts (e.g. 400–600 buses per hour one-way in emerging cities).
- Two paradigms: substantive rationality (objectives known, alternatives enumerable, costs and benefits quantified — the systems approach, with CBA and multi-criteria evaluation) and "muddling through"/the indirect approach (loose objectives, no separation of objective, goal and action, uncertain environment, limited option search). Real organisations mix both.
- Normative decision theory has four weaknesses: objectives are hard to specify, it is insensitive to public aspiration, it is expensive, and it alienates decision makers.
- Nine criteria for choosing a modelling approach: precision vs accuracy; decision context; level of detail (geography, unit of analysis, behavioural responses, time); data availability and stability; state of the art; resources; data-processing requirements (now human-bound); analyst skills; and the Florian et al. framework of procedures L, D, P, S, CM, PR against strategic, tactical and operational perspectives.
- Accuracy is agreement with true values; precision is the units of measurement.
- Specification has three layers: structure (independent vs conditional choices), functional form (linear vs non-linear), variable specification (which variables and in what form).
- Calibration chooses parameters to optimise goodness of fit; estimation finds the parameters making the data most likely and allows insignificant ones to be dropped. Validation needs data *not* used in estimation — a good base-year fit is necessary but not sufficient.
- Cross-sectional data embed one particular history of change and cannot discriminate between formulations; time-series and panel data carry response information but bring their own technical problems. Revealed preference cannot handle unobservable attributes or options that do not yet exist; stated preference fills that gap but suffers from over-enthusiastic respondents — the two are complements.
- The four-stage model (generation → distribution → modal split → assignment) is a 1960s product, largely unchanged. Travel decisions are not made in that order, and the four stages cover only route, mode, departure time, destination, frequency and, in the longer run, location.
- The classic model makes generation inelastic, and feedback from assignment does not in general converge to a consistent set of distribution, modal split and assignment results — a risk when choosing between plans.
- Theory vs expedience: five reasons to prefer grounded models (stable results independent of iteration count, internal consistency, confidence beyond correlated variables, tractable algorithms, clearer exogenous/endogenous split) against five objections (too complex, data-hungry, "real" matrices preferred, insufficient detail, one model for all problems).
- Continuous planning with monitoring replaces one-off mega-studies: monitoring detects departures from expected behaviour, feeds validation, and favours simpler updatable models.

## Definitions
- **Model:** simplified representation of the system of interest, specific to a problem and a viewpoint.
- **Level of service:** combination of speeds/travel times, waiting and walking times and price effects describing supply quality.
- **Network equilibrium:** no traveller can reduce path cost by switching routes.
- **System equilibrium:** consistency between the trip matrix and the costs implied by the flows it generates.
- **Structural model:** parsimonious cause-effect representation, e.g. the vicious-circle diagram.

## Formulas and rules
- Speed-flow: S = f{Q, V, M} — speed from capacity, volume and management system.
- Capacity: Q = f{I, M} — capacity from investment and management.
- Demand: D = f{S, A} — demand from level of service and the spatial allocation of activities.
- Model: Y = f(X, θ), X the variables, θ the parameters.
- Marginal link cost: Cmₐ = ∂[VₐCₐ(Vₐ)]/∂Vₐ = Cₐ(Vₐ) + Vₐ·∂Cₐ(Vₐ)/∂Vₐ — average cost plus delay imposed on others.
- Equilibrium: intersection of S(V) and D(S) for a fixed activity system; short- and long-term equilibria differ because A itself responds.
- Gaps: Figures 1.1–1.8 (congestion externalities, vicious circle, decision framework, monitoring loop) are graphical.

## Connects to
- [[lecture-1-introduction-four-step-model]] — the course's compressed version.
- [[chapter-2-mathematical-prerequisites]] — the mathematics behind calibration and elasticities.
- [[chapter-10-traffic-assignment]] — where network equilibrium is worked out.

## Review
- Give three characteristics of transport demand and three of supply that make modelling difficult.
- Contrast substantive rationality with muddling through on information, adaptation and expertise.
- Distinguish accuracy from precision with the traffic-count example.
- Why is a good base-year fit not sufficient validation?
- Which traveller responses does the four-stage model omit?
- State five reasons for preferring theoretically grounded models.
