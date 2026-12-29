# Work Session 4: transport mode split exercises

Source: knowledge/courses/transport-modelling-dl/text/WS 4_ Transport_Modelling DL_Transport_Mode_Split_Exercises.pptx.txt

> Now, determine the origin-destination matrix for car and bike based on a simultaneous distribution-modal split model (max. difference = 1 %)

## Summary
Two worked exercises applying Lecture 5's two mode-split approaches: Exercise 1 is a simultaneous distribution-modal split problem for two zones and two modes (car, bike), solved with the five-step doubly constrained growth-factor procedure; Exercise 2 is a sequential (random utility / MNL) problem choosing between car, taxi and bus under two parking-availability scenarios.

## Key ideas
- Exercise 1 (simultaneous distribution-modal split): 2 zones A and B, 2 modes car and bike, with mode-specific travel times and mode-specific cost functions given in the slides (values rendered as slide graphics/tables, not extracted as text).
- Productions and attractions for Exercise 1: P_A = 120, P_B = 30, A_A = 80, A_B = 70. Task: determine the OD matrix for car and bike via simultaneous distribution-modal split with a convergence tolerance of max. difference = 1%.
- Exercise 1 solution follows the same five-step procedure as the Lecture 5 worked example: (1) determine the cost function values for each zone pair and mode, (2) sum the cost function values, (3) apply a uniform growth factor (stated factor 150/3.904) to build a base OD matrix, (4) apply a doubly constrained growth factor model (iterate to the 1% tolerance), (5) split each cell's converged total between car and bike in proportion to each mode's cost function value for that cell.
- Worked example for step 5, cell AA: 71.05 × 0.81873/(0.81873 + 0.44933) = 45.87 (car trips in cell AA), implying the complementary bike cost function value for cell AA is 0.44933 against a car value of 0.81873.
- Exercise 2 (sequential distribution-modal split): considers utility functions for three modes — car, taxi, and bus — with given alpha and beta coefficient values (shown as slide graphics, not extracted as text).
- Exercise 2 variables: parking (0 = not available, 1 = available), tt = travel time in minutes.
- Exercise 2 scenario: a person travelling to a city centre has three options (car, taxi, bus). Car and taxi travel times are both 15 minutes. Two sub-scenarios are compared: (a) parking is available near the city centre, and (b) no parking lot is available in the city centre. The task is to compute the choice probabilities for car, taxi and bus under each sub-scenario (i.e., how parking availability shifts the MNL probabilities).
- The slides present numeric solutions for both the "parking available" and "parking not available" sub-scenarios, but the specific utility coefficients and resulting probability values are rendered as slide graphics/equations, not captured in the extracted text.

## Definitions
- **Simultaneous distribution-modal split (exercise form):** apply one doubly constrained distribution model whose per-mode cost function values are combined via a uniform growth factor and Furness-style iteration, then split each cell's converged trips across modes in proportion to each mode's cost function value.
- **Sequential distribution-modal split (exercise form):** apply the MNL choice probability model to a given set of mode utility functions (here for car, taxi, bus) to compute each mode's choice probability under different scenario conditions (e.g., parking availability).

## Formulas and rules
- Exercise 1 workflow (identical structure to the Lecture 5 example): cost-function values per mode/zone pair → summed cost function values → uniform growth factor 150/3.904 → base OD matrix → doubly constrained iteration to ≤1% deviation → per-cell mode split = mode's cost function value / Σ(cost function values of all modes for that cell).
- Exercise 1 worked split, cell AA: car trips = 71.05 × 0.81873/(0.81873+0.44933) = 45.87.
- Exercise 2: MNL choice probability framework applied with inputs parking (0/1) and tt (minutes) feeding utility functions for car, taxi and bus (exact utility equations and alpha/beta values not present as text).

## Gaps
- The mode-specific travel times, cost functions, and cost-function-value table for Exercise 1 (slides 2–8) are presented as slide graphics/tables; only the final growth factor (150/3.904) and the single worked cell-AA split are recoverable as text.
- The doubly constrained growth-factor iteration tables for Exercise 1 (slides 7–8) are not captured in the extracted text beyond the step labels.
- The utility functions and the specific alpha/beta coefficient values for car, taxi and bus in Exercise 2 (slide 10) are shown only as slide graphics/equations, not as extracted text.
- The numeric probability results for both the "parking available" and "parking not available" sub-scenarios in Exercise 2 (slides 12–13) are presented as slide graphics/equations; the extracted text preserves only the scenario setup, not the solved probabilities.

## Connects to
- [[lecture-5-transport-mode-choice]] — the simultaneous and sequential mode-split methods applied here.
- [[lecture-4-distribution-gravity-models]] — the doubly constrained growth-factor iteration reused in Exercise 1.
- [[work-sessions-distribution-exercises]] — companion work session using the same doubly constrained growth-factor technique for pure distribution problems.

## Review
- Reproduce the five-step simultaneous distribution-modal split procedure for Exercise 1's P_A/P_B/A_A/A_B inputs.
- Verify the cell-AA mode split calculation and explain what the two cost-function values represent.
- In Exercise 2, explain qualitatively why removing parking availability should change the car vs. taxi vs. bus choice probabilities.
- What inputs does the MNL model need to compute a choice probability for each of car, taxi and bus in Exercise 2?
