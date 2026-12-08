# PYLON Invariants

These entries summarize properties that must remain true for PYLON corpus,
score, tier, gap, review, and public adoption surfaces.

## PYL-I-01: Stable Element Identity Precedes Joins

**Status:** VERIFIED

**Claim:** Grid elements are keyed by stable bus, line, or interface identifiers
rather than transient labels, zones, voltage classes, or map ids.

**Why it matters:** Scores, source rows, tiers, and gaps become invalid if
evidence is joined through mutable presentation labels.

**Enforcement:** `REQ-004`, `REQ-005`, `SPEC-001`, `IF-001`, and graph identity
tests reject duplicate or unknown ids.

**Evidence:** `docs/vtrace/REQUIREMENTS.md`,
`docs/vtrace/SPECIFICATION_BASELINE.md`, `docs/vtrace/TRACE.md`, and
`docs/vtrace/VERIFICATION.md`.

## PYL-I-02: Evidence Labels Survive The Pipeline

**Status:** VERIFIED

**Claim:** Implemented, heuristic, simulated, proxy, planned, held,
source-needed, and confidence-limited labels are preserved from corpus through
score, tier, gap, and CLI artifacts.

**Why it matters:** A proxy or source-needed value must not become a measured
fact just because it passed through a later stage.

**Enforcement:** `REQ-001`, `REQ-002`, `REQ-003`, `SPEC-002`, `SPEC-003`,
`SPEC-009`, `CR-007`, and corpus/CLI validation protect label custody.

**Evidence:** `docs/vtrace/REQUIREMENTS.md`, `docs/vtrace/CODE_RIGOR.md`,
`docs/vtrace/VERIFICATION.md`, and `docs/vtrace/TRACE.md`.

## PYL-I-03: Contingency Basis Is Named

**Status:** VERIFIED

**Claim:** Redundancy, resilience, and tier-SLA claims name their contingency
basis, with N-1 as the minimum and N-2/multi-element treatment explicitly
labelled when used.

**Why it matters:** Redundancy without a stated contingency basis can overstate
reliability.

**Enforcement:** `REQ-007`, `SPEC-CB-01`, `SPEC-CB-02`, `SPEC-005`,
`SPEC-012`, and tier/gap tests require the basis on claims.

**Evidence:** `docs/vtrace/REQUIREMENTS.md`,
`docs/vtrace/SPECIFICATION_BASELINE.md`, `docs/vtrace/TRACE.md`, and
`docs/vtrace/VERIFICATION.md`.

## PYL-I-04: Tier-SLA Gaps Block Adequacy Claims

**Status:** VERIFIED

**Claim:** Every analyzed element has exactly one T1-T4 tier and any shortfall
against the tier's SLA is recorded as a gap before a region is called adequate.

**Why it matters:** A system can look adequate on aggregate while failing the
service promise its role requires.

**Enforcement:** `REQ-014`, `REQ-015`, `SPEC-011`, `SPEC-012`, `IF-004`,
`DIM-13`, and tier tests preserve the gate.

**Evidence:** `docs/vtrace/REQUIREMENTS.md`,
`docs/vtrace/SPECIFICATION_BASELINE.md`, `docs/vtrace/TRACE.md`, and
`docs/vtrace/VERIFICATION.md`.

## PYL-I-05: PYLON Is Product-Local Until A Consumer Contract Exists

**Status:** VERIFIED

**Claim:** PYLON's evidence taxonomy, DIM-01..13 scoring, tier model, gap
policy, CLI, and `pylon-network` crate are not portfolio dependency contracts
until a named consumer owns versioned compatibility proof.

**Why it matters:** Copied early scoring code or shared family language can be
mistaken for a stable cross-repo API.

**Enforcement:** README reuse boundary, child-repo ownership, VTRACE interface
rules, and TRACKER submodule discipline keep product-local semantics contained.

**Evidence:** `README.md`, `CLAUDE.md`, `docs/vtrace/INTERFACES.md`, and
`docs/vtrace/TRACE.md`.

## PYL-I-06: First Public Run Claims Require Role Dispositions

**Status:** VERIFIED

**Claim:** A first public PYLON corpus, gap, corridor, design, or tier/SLA claim
cannot be promoted until the release record names artifact path, regeneration
command, question, scale, source owners, evidence labels, confidence limits,
held claims, parliament review dispositions, editorial review dispositions, and
downstream owner acceptance.

**Why it matters:** A complete review panel can still fail as a gate if the
first real claim leaves scoping before role-specific objections are recorded.

**Enforcement:** `PYL-PF-05` is guarded by the first public run review boundary,
worksheet, README/adoption/VTRACE wording, role gate, and policy check.

**Evidence:** `docs/adoption/first-public-run-review-boundary.md`,
`docs/adoption/first-public-run-worksheet.md`, `README.md`,
`docs/adoption/README.md`, `docs/vtrace/VERIFICATION.md`, `.roles/ROLE.md`,
and `tests/check-first-public-run-boundary.ps1`.
