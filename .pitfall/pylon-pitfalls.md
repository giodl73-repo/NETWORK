# PYLON Pitfalls

These entries capture recurring transmission-analysis failure classes and map
them to PYLON's current controls or open repo-local risks.

## PYL-PF-01: Map Lines Become Reliability Claims

**Status:** MITIGATED

**Pattern:** A proposed line, interface, queue, or renewable resource is
presented as reliability or deliverability improvement before transfer,
redundancy, contingency, cost, and service-tier evidence support it.

**Domain:** Corpus scoring, gap maps, first public run, conceptual design,
adoption guide, public summaries, and sibling infrastructure comparisons.

**Detection difficulty:** Visual network diagrams and queue totals are
intuitive, while contingency and deliverability evidence is slower to assemble.

**Structural solution:** Require stable element identity, DIM-01..13 labels,
T1-T4 tier/SLA classification, named contingency basis, and gap evidence before
promotion.

**Evidence:** `README.md`, `PRODUCT_PLAN.md`,
`docs/vtrace/REQUIREMENTS.md`, and `docs/vtrace/SPECIFICATION_BASELINE.md`.

## PYL-PF-02: Proxy Numbers Become Source Facts

**Status:** MITIGATED

**Pattern:** Heuristic, proxy, planned, simulated, source-needed, or
confidence-limited quantities are displayed as measured public facts.

**Domain:** Source registry, corpus rows, score artifacts, tier/SLA outputs,
gap artifacts, CLI output, and first-public-run worksheets.

**Detection difficulty:** Once a number is formatted into a score or artifact,
its weaker evidence posture can disappear from human attention.

**Structural solution:** Preserve evidence labels through every layer, hold or
reject uncited quantities, and keep default labels visible until upgraded by a
declared source.

**Evidence:** `docs/vtrace/REQUIREMENTS.md`,
`docs/vtrace/SPECIFICATION_BASELINE.md`, `docs/vtrace/CODE_RIGOR.md`, and
`docs/vtrace/VERIFICATION.md`.

## PYL-PF-03: Null Result Is Rescued By Scope Expansion

**Status:** MITIGATED

**Pattern:** A near-optimal region, blocked source surface, missing gap, or weak
hypothesis is hidden by expanding scope, changing dimensions, or selecting a
different corridor after seeing the result.

**Domain:** Corpus calibration, gap analysis, dimension selection, first public
run, and publication narrative.

**Detection difficulty:** Scope expansion can look like reasonable exploration
unless the original hypothesis and null path are explicit.

**Structural solution:** Record null results as valid findings, version rubric
changes, and require review before moving from gap evidence to concept.

**Evidence:** `CLAUDE.md`, `docs/vtrace/REQUIREMENTS.md`,
`docs/vtrace/SPECIFICATION_BASELINE.md`, and `docs/vtrace/TRACE.md`.

## PYL-PF-04: Conceptual Output Becomes Authority

**Status:** MITIGATED

**Pattern:** PYLON output is read as a power-flow model of record, stability
study, interconnection approval, procurement recommendation, build plan,
compliance finding, or utility/ISO/RTO/FERC/NERC/state endorsement.

**Domain:** README claims, adoption guide, first public run, CLI artifacts,
conceptual designs, review handoff, and portfolio reporting.

**Detection difficulty:** Well-structured evidence and professional language
can appear official even when the repo is only a research/tooling product.

**Structural solution:** Keep scope boundaries visible, ban pre-judged advocacy
vocabulary, and require editorial scope review before public promotion.

**Evidence:** `README.md`, `PRODUCT_PLAN.md`, `CLAUDE.md`,
`docs/adoption/README.md`, and `docs/vtrace/REVIEW.md`.

## PYL-PF-05: Review Gate Exists But Is Not Exercised

**Status:** MITIGATED

**Pattern:** The seven-voice parliament and three-role editorial gate are
defined, but a real promoted corpus or corridor claim reaches downstream use
before role dispositions are recorded.

**Domain:** First public run, corpus promotion, gap findings, design proposals,
tier/SLA definitions, and publication claims.

**Detection difficulty:** The panel structure is complete and VTRACE marks the
process risk accepted, so a future artifact can look reviewed even if no claim
specific review occurred.

**Structural solution:** Treat first promoted corpus/gap/design claim review as
a blocking milestone and keep `REQ-009..011` pass-with-risk until exercised.
PYLON now has a first public run review boundary and policy check that block
promotion until artifact path, regeneration command, question, scale, source
owners, evidence labels, held claims, parliament dispositions, editorial
dispositions, and downstream owner acceptance are recorded.

**Evidence:** `.roles/ROLE.md`, `docs/vtrace/VERIFICATION.md`,
`docs/vtrace/TRACE.md`, `docs/adoption/first-public-run-worksheet.md`,
`docs/adoption/first-public-run-review-boundary.md`, and
`tests/check-first-public-run-boundary.ps1`.
