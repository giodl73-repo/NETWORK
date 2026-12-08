# PYLON Principles

These entries summarize durable PYLON decision rules for source-backed
transmission analysis, service promises, null results, public authority
boundaries, and review-gated claims.

## PYL-P-01: Evidence Before Grid Promises

**Status:** ACTIVE

**Statement:** A corridor, interface, tier, score, or gap claim must cite public
source evidence or carry an explicit evidence posture before promotion.

**Rationale:** Transmission claims can look objective when a number is present,
but uncited or proxy quantities are not auditable.

**Decision rule:** If a material quantity lacks a declared source, stable
identity, or accepted proxy/heuristic label, PYLON holds or rejects the row.

**Evidence:** `CLAUDE.md`, `docs/vtrace/REQUIREMENTS.md`,
`docs/vtrace/SPECIFICATION_BASELINE.md`, and `docs/vtrace/VERIFICATION.md`.

## PYL-P-02: Service Promises Define Value

**Status:** ACTIVE

**Statement:** A transmission line is valuable only when it improves a measured
service promise such as transfer, congestion, redundancy, deliverability,
resilience, access, restoration, or cost.

**Rationale:** Queue size, renewable potential, a map line, or project ambition
does not prove deliverability or reliability.

**Decision rule:** Each proposed improvement must name the scored gap,
operating horizon, tier/SLA promise, and evidence basis it improves.

**Evidence:** `README.md`, `PRODUCT_PLAN.md`,
`docs/vtrace/REQUIREMENTS.md`, and `docs/vtrace/TRACE.md`.

## PYL-P-03: Null Results Are Valid Findings

**Status:** ACTIVE

**Statement:** PYLON records near-optimal regions, missing gaps, blocked data,
and source-needed rows honestly instead of expanding scope to rescue a
hypothesis.

**Rationale:** A null result protects the methodology from advocacy pressure
and is often the most useful planning signal.

**Decision rule:** If the corpus does not support a gap or design option, record
the null/held result and stop promotion rather than widening the claim.

**Evidence:** `CLAUDE.md`, `docs/vtrace/REQUIREMENTS.md`,
`docs/vtrace/SPECIFICATION_BASELINE.md`, and `docs/vtrace/VERIFICATION.md`.

## PYL-P-04: Conceptual Analysis Is Not Authority

**Status:** ACTIVE

**Statement:** PYLON outputs remain research, tooling, review, and conceptual
design, never a power-flow model of record, stability study, interconnection
approval, procurement plan, compliance finding, or agency endorsement.

**Rationale:** Public grid analysis can be mistaken for official engineering or
regulatory authority if scope boundaries are not visible.

**Decision rule:** Public outputs and first-run materials must include the
research/tooling boundary and avoid construction-readiness or endorsement
claims.

**Evidence:** `README.md`, `PRODUCT_PLAN.md`,
`docs/adoption/README.md`, and `docs/vtrace/REVIEW.md`.

## PYL-P-05: Parliament Is Part Of The Evidence Model

**Status:** ACTIVE

**Statement:** Promotable claims must pass the seven parliament voices and
three editorial gates before downstream use.

**Rationale:** Grid value depends on incompatible lenses: transfer, buildability,
reliability, benefit-cost, climate resilience, environmental justice, and
deliverability.

**Decision rule:** A corridor or design claim is not validated until role
dispositions are recorded and unresolved critical/major findings are closed or
explicitly deferred.

**Evidence:** `.roles/ROLE.md`, `docs/vtrace/REQUIREMENTS.md`,
`docs/vtrace/VERIFICATION.md`, and `docs/vtrace/TRACE.md`.
