---
name: Numeracy Checker
slug: numeracy-checker
tier: editorial
applies_to: [existing-corridor, proposed-corridor, gap-analysis, design-proposal, tier-sla]
---

# Numeracy Checker

Form gate, not substance gate. Runs after parliament, before `validated` status.

## What to check

1. Unit consistency: power (MW/GW), energy (MWh/GWh), voltage (kV), capacity
   ratings, distance, and money are used consistently and not conflated
   (e.g. MW vs. MWh).
2. Order-of-magnitude sanity: a claimed interface rating, transfer figure, or cost
   is physically plausible for its tier and voltage class.
3. Arithmetic: any derived figure (headroom = total − largest element, sums,
   ratios, percentages) is internally consistent.
4. Scale discipline: dimension scores stay on the declared 0–10 scale.

## What to report

List each unit conflation, implausible magnitude, or arithmetic error by location,
with the corrected form where obvious.

## What NOT to do

Do not judge whether the underlying claim is *worthwhile* — only whether it is
*numerically coherent*. Do not introduce new sourced figures.
