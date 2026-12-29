# Lecture 5: transport mode choice

Source: knowledge/courses/transport-modelling-dl/text/Transport_Modelling__5_Transport_Mode_Choice (1).pptx.txt

> An individual will choose the alternative that he/she will derive the highest utility from

## Summary
Mode choice (Step 3 of the 4-step transport model) is presented in two families: simultaneous distribution-modal split, which extends the doubly constrained distribution model to run one distribution per mode using mode-specific travel times, and sequential distribution-modal split, built on random utility theory and leading to the Multinomial Logit (MNL) model.

## Key ideas
- The 4-step model is restated: Step 1 Generation (production & attraction), Step 2 Trip distribution, Step 3 Transport mode choice (modal split), Step 4 Traffic assignment.
- Two types of modal split model are introduced: simultaneous distribution-modal split and sequential distribution-modal split.
- Up to this point the course used a single trip distribution model for all modes together; the simultaneous approach instead runs a separate distribution model per mode, because each mode has its own travel time between the same zone pair.
- Worked numeric example (zones A and B, modes car and bike): car travel time 10 min gives a cost function value of 0.62304 (85.7% share), bike travel time 30 min gives 0.10387 (14.3% share) for the A–B trip; intrazonal travel times are given as 5 minutes for car and 10 minutes for bike, with the resulting cost function values 0.70599 (car) and 0.61598 (bike). Travel times from A to B and B to A are stated to be equal for both modes.
- A second worked exercise is run with given productions/attractions (P_A = 100, P_B = 80, A_A = 75, A_B = 105) and max. difference tolerance 1%. The solution procedure has five steps: (1) determine the cost function values for each zone pair and mode, (2) sum the cost function values, (3) apply a uniform growth factor (the slides show factor 180/4.09) to build a base OD matrix, (4) apply a doubly constrained growth factor model (Furness-style iteration) until convergence, (5) split each cell's resulting total trips between car and bike in proportion to each mode's cost function value in that cell — worked example given for cell AA: 53.88 × 0.70599/(0.70599+0.61598) = 28.77.
- This shows that once mode-specific cost function values are known, the classic doubly constrained updating technique (from distribution) is applied directly to get the OD matrix, and the mode split per cell falls out as the ratio of that mode's cost function value to the sum over modes.
- Sequential distribution-modal split rests on random utility theory: discrete choice models are derived assuming a utility-maximising consumer; an individual derives utility from each alternative and chooses the alternative with the highest utility.
- Utility depends on three categories of characteristics: person-related (driver's licence, age, gender, income), alternative-specific (e.g. transfer point for public transport — extra time or cost), and trip-related (distance).
- Because two people with identical observed characteristics can choose differently, a random component is added to each utility function; this random component follows a Gumbel distribution (described as very similar to a Gauss/normal distribution).
- With the random component, choice is expressed as a probability rather than a deterministic rule. The generic form of this probability model is the discrete choice model, and when there is a finite number of alternatives J it is called a Multinomial Logit Model (MNL).
- Worked numeric example: variables income (0 = low, 1 = high), transfer (0 = no transfer, 1 = transfer), tt = travel time in minutes. For "Person A" (high income, bus transfer present, car tt = 15 min, bus tt = 30 min) and "Person B" (low income, no bus transfer, same travel times) the slides compute utility values and resulting MNL probabilities, but the actual utility-function coefficients and numeric results are only shown in slide graphics not captured in the extracted text.
- Property of the MNL model: adding the same fixed value (positive or negative) to all utility functions in a choice set does not change the resulting choice probabilities. This is why one alternative's utility can be fixed at 0 and used as the reference alternative.

## Definitions
- **Simultaneous distribution-modal split:** a distribution model run per mode, using each mode's own cost function value, with trips split across modes and zones in one doubly constrained procedure.
- **Sequential distribution-modal split:** mode choice modelled after distribution via a discrete choice model derived from random utility theory.
- **Random utility theory:** framework in which each individual derives a utility (observed term + random term) from every alternative and chooses the alternative with the highest total utility.
- **Gumbel distribution:** the distribution assumed for the random utility component; described in the slides as very similar to a Gauss distribution.
- **Discrete choice model / Multinomial Logit Model (MNL):** a probabilistic choice model over a finite number J of alternatives, derived from random utility maximisation with Gumbel-distributed error terms.
- **Reference alternative:** the alternative whose utility function is fixed to 0, exploiting the MNL's invariance to adding a constant to all utilities.

## Formulas and rules
- Simultaneous model workflow: cost-function values per mode and zone pair → sum of cost function values → uniform growth factor to base OD matrix → doubly constrained growth factor iteration → per-cell mode split = (mode's cost function value) / (sum of cost function values of all modes for that cell), applied to the cell's converged total.
- Example mode split: Cell AA total 53.88, car share = 0.70599/(0.70599+0.61598) → car trips = 28.77.
- Example mode-specific cost function values: car 10 min → 0.62304; bike 30 min → 0.10387; car intrazonal 5 min → 0.70599; bike intrazonal 10 min → 0.61598.
- MNL choice rule (stated generically): choose the alternative with maximum (observed utility + random Gumbel error); resulting choice probabilities are a function of J alternatives' utilities (exact closed-form MNL probability expression appears only as a slide graphic, not as extracted text).
- MNL invariance: adding a constant k to every alternative's utility leaves all choice probabilities unchanged.

## Gaps
- The exact MNL probability formula (the softmax-style expression over utilities) and the explicit utility functions for the car/bus/taxi example are shown only as slide images/equations; the extracted text does not include their symbolic or numeric content, so they are not reproduced here.
- The full numeric results of the Person A / Person B utility and probability example (slides 28–32) are not recoverable from the extracted text — only the input variables (income, transfer, tt) are stated.
- The doubly constrained growth-factor iteration table and base-matrix numbers for the P_A/P_B/A_A/A_B example (slides 13–17) are shown as slide tables/graphics not captured in the text extraction, apart from the single worked cell-AA example.
- Slide 44 contains the handwritten annotation "FOUTEN VERBETEREN!" (Dutch: "correct the errors!"), suggesting the lecturer flagged an error in that slide's numbers; no correction is given in the extracted text.

## Connects to
- [[lecture-4-distribution-gravity-models]] — the doubly constrained updating technique reused here per mode.
- [[chapter-6-modal-split-and-direct-demand]] — fuller treatment of mode choice determinants, logit structures, and calibration behind this lecture's MNL introduction.
- [[work-session-4-mode-split-exercises]] — worked exercises applying both the simultaneous and sequential approaches from this lecture.

## Review
- Why does simultaneous distribution-modal split require one distribution model per mode rather than one overall model?
- Walk through the five steps used to turn mode-specific cost function values into a car and bike OD matrix.
- What problem does adding a random (Gumbel) component to the utility function solve?
- State the MNL property regarding adding a constant to all utilities, and explain why it justifies fixing one alternative's utility to 0.
