# Chapter 2: mathematical prerequisites for transport modelling

Source: knowledge/courses/transport-modelling-dl/text/Chapter 2_Mathematical Prerequisites_Modelling Transport, 4th Edition  -Wiley (2011).pdf.txt

> Most of the mathematical prerequisites, however, are not that demanding; the reader can get by with little more than school algebra and some calculus.

## Summary
A refresher of the mathematics used throughout the book: algebra and functions, matrix algebra (trip matrices are matrices), calculus including constrained optimisation, elasticities, and elementary statistics up to maximum likelihood. Only results are given, not proofs; the aim is to make entropy derivations, logit and calibration procedures readable.

## Key ideas
- Notation: variables x, y, z; parameters a, b, c, …, k, m, n or Greek letters. Indices allow summation and product notation and, with two subscripts, double summations — the natural language of OD matrices.
- Any variable with two subscripts is a matrix; a vector is an N × 1 matrix; a scalar is 1 × 1. Transpose interchanges rows and columns; a symmetric matrix satisfies S = Sᵀ.
- Matrix multiplication is defined only when columns of A equal rows of B and is non-commutative; the unit matrix satisfies IA = AI = A. Division is multiplication by the inverse, which exists only for square, non-singular matrices.
- Differentiation gives the gradient at a point, integration the area under a curve; definite integrals give areas, and the inverse function 1/x has the natural logarithm as its integral, with e ≈ 2.7183.
- Stationary points: solve f′(x) = 0, then classify by f″(x) < 0 (maximum), f″(x) > 0 (minimum), f″(x) = 0 (point of inflexion). The "cup of water" mnemonic: facing down, the water drops (minus).
- Convexity/concavity extend local conditions to global ones; the sum of convex functions is convex. The Hessian (matrix of second partials) is the multivariate analogue and is used in optimisation in Chapters 7 and 8.
- Constrained optimisation uses Lagrangian multipliers: add λk[rk(x) − bk] to the objective and differentiate with respect to both x and λ. This is the engine behind the entropy derivation of the gravity model.
- Elasticity is the percentage change in a dependent variable per percentage change in an explanatory variable; direct elasticities refer to the option's own attributes, cross-elasticities to competing options. Public transport demand w.r.t. fares is quoted at about −0.33.
- Taylor series expands a function around a point; Maclaurin is the special case at zero. Useful because higher-order terms fall away quickly for small h, and it explains why d(eˣ)/dx = eˣ.
- Probability is the limit of relative frequency; 0 ≤ pᵢ ≤ 1 and Σpᵢ = 1. Union, intersection and conditional probability follow the standard rules; independent events satisfy P(E∩F) = P(E)P(F).
- The Normal distribution is central: standardisation Z = (X − μ)/σ, 68.20% within μ ± σ, 95.44% within μ ± 2σ, 99.73% within μ ± 3σ, exactly 95% within μ ± 1.96σ. The Central Limit Theorem gives (x̄ − μ)/(σ/√n) ~ N(0,1) for n ≥ 30, which is why cell trip rates can be treated as Normal.
- The quadratic form (x−μ)²/σ² is χ² with one degree of freedom; in the multivariate case QF = (x−x̄)ᵀΣ⁻¹(x−x̄) is χ² with n degrees of freedom. Choleski factorisation L·Lᵀ = Σ generates multivariate Normal draws.
- The Extreme Value Type I (Gumbel) distribution is the basis of the logit family, as the Normal is the basis of probit: it is closed under maximisation, and the difference of two i.i.d. EV1 variables is logistic — the key fact behind Chapter 7.
- Statistical inference: estimators should be unbiased, efficient (minimum variance) and consistent; maximum likelihood picks the θ that makes the observed sample most likely, and is computed through the log-likelihood. Least squares coefficients in linear regression are maximum likelihood estimates.
- Hypothesis testing trades Type I error (rejecting a true H₀, probability α) against Type II error (accepting a false H₀, probability β); both can only be reduced together by increasing the sample size.

## Definitions
- **Partial derivative:** derivative with respect to one variable holding the others constant.
- **Lagrangian multiplier:** additional variable λk introduced so that a constrained extremum can be found by unconstrained differentiation.
- **Hessian matrix:** matrix of second-order partial derivatives, hᵢⱼ = ∂²y/∂xᵢ∂xⱼ.
- **Elasticity:** E(y, xᵢ) = (∂y/∂xᵢ)(xᵢ/y), the percentage response of y to a percentage change in xᵢ.
- **Log-likelihood:** logarithm of the likelihood function, maximised instead of the likelihood itself because the maximum is the same.
- **EV1 (Gumbel) distribution:** distribution with cdf F(ε) = exp{−exp[−λ(ε − η)]}, used for the error terms of logit models.

## Formulas and rules
- Elasticity: E(y, xᵢ) = (∂y/∂xᵢ)·(xᵢ/y).
- Lagrangian: L = f(x₁,…,xₙ) + Σₖ λₖ[rₖ(x₁,…,xₙ) − bₖ]; solve ∂L/∂xᵢ = 0 and ∂L/∂λₖ = 0.
- Second-order conditions: f″(x) < 0 maximum; f″(x) > 0 minimum; f″(x) = 0 inflexion.
- Taylor: f(x₀ + h) = f(x₀) + hf′(x₀) + (h²/2!)f″(x₀) + (h³/3!)f‴(x₀) + …
- Variance: Var(X) = E{[X − μ]²} = E(x²) − E²(x); Cov(X,Y) = E(XY) − E(X)E(Y).
- Standardised Normal: Z = (X − μ)/σ; 95% interval μ ± 1.96σ.
- Quadratic form: QFₙ = (x − x̄)ᵀΣ⁻¹(x − x̄) ~ χ²ₙ.
- EV1: F(ε) = exp{−exp[−λ(ε − η)]}, mean η + γ/λ with γ ≈ 0.577, variance π²/(6λ²).
- Log-likelihood: l(θ) = Σₙ ln f(xₙ, θ); maximum likelihood estimate θ̂ maximises l.

## Connects to
- [[chapter-5-trip-distribution-modelling]] — the Lagrangian and entropy derivation of the gravity model.
- [[chapter-6-modal-split-and-direct-demand]] — logit from EV1, calibration by regression and maximum likelihood.
- [[chapter-4-trip-generation-modelling]] — least squares, t- and F-tests, Bayesian updating with Normal priors.

## Review
- Why is matrix multiplication non-commutative, and what does the unit matrix preserve?
- State the second-order conditions for a maximum, a minimum and an inflexion point.
- How is a constrained maximum converted into an unconstrained one?
- Give the elasticity formula and interpret an elasticity of −0.33.
- Why does the EV1 distribution matter for logit models?
- What distinguishes an unbiased from a consistent estimator?
