# Trace Matrix

## Scope

Repo: PYLON

VTRACE adoption scope: connect PYLON's accepted requirements to mission needs,
CONOPS scenarios, controlled specification items, future design surfaces, work
packages, verification, validation, and evidence. PYLON is greenfield: design
elements, work packages, and evidence are **planned/deferred**, and this matrix
exposes those gaps honestly rather than implying built surfaces exist.

## Requirement Trace

| Req ID | Parent Need / Constraint / Scenario | Specification Item | Design Element (planned) | Work Package | Verification (planned) | Validation | Evidence | Status |
|---|---|---|---|---|---|---|---|---|
| REQ-001 | NEED-001 / CON-003 / OPS-001 | SPEC-002 / SPEC-NF-001 | corpus + CLI data layer | WP-002 corpus + WP-006 CLI implemented | VER-001 / command review | OPS-001 | EVID-001 | implemented |
| REQ-002 | NEED-002 / NEED-003 / CON-001 / CON-004 / OPS-001 / OPS-004 | SPEC-003 | corpus + data layer | WP-002 implemented | VER-002 / artifact inspection | OPS-001 / OPS-004 | EVID-002 | implemented |
| REQ-003 | NEED-001 / CON-003 / CON-004 / OPS-001 | SPEC-009 | `data/sources.md` registry | WP-002 implemented | VER-003 / citation audit | OPS-001 | EVID-003 | implemented |
| REQ-004 | NEED-004 / CON-002 / OPS-001 | SPEC-001 | grid kernel (`pylon-network`) | WP-001 implemented | VER-004 / schema check | OPS-001 | EVID-004 | implemented |
| REQ-005 | NEED-004 / CON-002 / CON-004 / OPS-001 | SPEC-001 / SPEC-NF-003 | grid kernel + corpus data layer | WP-001 graph identity + WP-002 corpus hold/reject implemented | VER-005 / gate / data inspection | OPS-001 | EVID-005 | implemented |
| REQ-006 | NEED-002 / NEED-005 / OPS-002 | SPEC-004 / IF-003 | scoring layer | WP-003 implemented | VER-006 / calibration record | OPS-002 | EVID-006 | implemented |
| REQ-007 | NEED-002 / CON-001 / OPS-003 | SPEC-005 / SPEC-CB-01 | grid kernel (N-1) | WP-001 implemented | VER-007 / analysis / inspection | OPS-003 | EVID-007 | implemented |
| REQ-008 | NEED-006 / CON-001 / OPS-003 | SPEC-006 | gap layer | WP-005 implemented | VER-008 / gap inspection / review | OPS-003 | EVID-008 | implemented |
| REQ-009 | NEED-005 / CON-001 / OPS-004 | SPEC-007 | review layer (`.roles`) | deferred → IMPL_PLAN | VER-009 / review inspection | OPS-004 | future EVID-009 | accepted |
| REQ-010 | NEED-003 / NEED-005 / OPS-004 | SPEC-007 | review layer (`.roles`) | deferred → IMPL_PLAN | VER-010 / role review | OPS-004 | future EVID-010 | accepted |
| REQ-011 | NEED-003 / CON-006 / OPS-004 | SPEC-008 | public docs + editorial | deferred → IMPL_PLAN | VER-011 / editorial review | OPS-004 | future EVID-011 | accepted |
| REQ-012 | CON-005 / OPS-005 | SPEC-010 | child repo / git workflow | deferred → IMPL_PLAN | VER-012 / git status | OPS-005 | future EVID-012 | accepted |
| REQ-013 | NEED-005 / OPS-005 | SPEC-010 | wave ledger / `.roles` | deferred → IMPL_PLAN | VER-013 / wave ledger / review | OPS-005 | this matrix + pulses | accepted |
| REQ-014 | NEED-007 / CON-002 / OPS-006 | SPEC-011 / IF-004 | tier/SLA layer | WP-004 implemented | VER-014 / schema check | OPS-006 | EVID-014 | implemented |
| REQ-015 | NEED-007 / NEED-002 / NEED-006 / OPS-003 / OPS-006 | SPEC-012 / DIM-13 | tier/SLA + gap layer | WP-004 tier-SLA gap implemented | VER-015 / gate / gap inspection | OPS-003 / OPS-006 | EVID-015 | implemented |

## Cross-Stage Coverage

| Source Stage | IDs Covered | Downstream Stage | Coverage Status | Notes |
|---|---|---|---|---|
| Mission needs | NEED-001..007 | REQ-001..015 | covered | Every need drives one or more requirements; NEED-007 → REQ-014/015. |
| Mission constraints | CON-001..006 | REQ-001..015 | covered | Constraints attached where they affect evidence, identity, scope, or repo ops. |
| CONOPS scenarios | OPS-001..006 | REQ-001..015 | covered | Every scenario drives at least one accepted requirement. |
| Requirements | REQ-001..015 | SPEC-001..012 / SPEC-NF-001 / SPEC-NF-002 / SPEC-NF-003 / IF-001..004 | covered | Specification coverage accepted in `SPECIFICATION_BASELINE.md`. |
| Specifications | SPEC-001..012 | `VER-*` / `EVID-*` | partial | Product implementation evidence exists for WP-001..WP-006; promoted-claim review evidence remains future. |
| Requirements / specs | REQ-* / SPEC-* | `WP-*` | implemented | WP-001..WP-006 completed in the implementation wave. |

## Unknowns And Deferrals Trace

| ID | Item | Downstream Owner | Status |
|---|---|---|---|
| DEF-001 | Dimension pool definitions + weights. | `SPECIFICATION_BASELINE` (pool defined, weights calibrate) / corpus wave | partially closed (pool DIM-01..13 defined; weights deferred) |
| DEF-002 | N-2 contingency adoption. | `SPECIFICATION_BASELINE` (SPEC-CB-02) | deferred |
| DEF-003 | Data-source acquisition + cadence. | `data/sources.md` / `VERIFICATION` | deferred |
| DEF-004 | Implementation interfaces (CLI, schema, crates). | `ARCHITECTURE` / `INTERFACES` | deferred |
| SPEC-UNK-001 | ISO/RTO data openness for DIM-01/03/04. | data steward | discovery |
| SPEC-UNK-002 | Stability data for DIM-07. | reliability reviewer | accept risk (proxy) |
| SPEC-UNK-003 | Benefit-cost basis for DIM-10. | energy economist | defer to calibration |
| SPEC-UNK-004 | Per-tier SLA thresholds (DIM-13). | PYLON maintainer | defer to calibration |

## Honest Gaps (no faked evidence)

- WP-001..WP-006 product implementation evidence exists; `proof check .` remains
  blocked locally until `proof` is available.
- Promoted-claim review evidence for REQ-009/010/011 remains future because no
  real corpus claim has been promoted yet.
- SLA thresholds and dimension weights are provisional; the trace does not claim
  calibrated values.

## Role Review Notes

| Role Lens | Trace Impact | Disposition |
|---|---|---|
| Scope Keeper | Trace links IDs only; asserts no score or design. | pass |
| Citation Auditor | No quantities; evidence pointers are future or repo-local. | pass |
| Numeracy Checker | No arithmetic. | pass |
| Requirements-traceability lens | Every accepted REQ maps to a need/scenario and a spec; coverage gaps are labelled, not hidden. | pass |
| Reliability Engineer | REQ-007/REQ-015 trace the N-1 basis and tier-SLA gating through SPEC-005/SPEC-012. | pass |
| Grid Planner | NEED-007 traces cleanly to REQ-014/015 and SPEC-011/012. | pass |

Fixed-point note: no actionable finding required a change; the matrix's value is
exposing the greenfield gaps (no `WP-*`/`EVID-*` yet), which are recorded as
`deferred`/`planned` rather than fabricated. No unresolved critical/major finding.

## Browser adapter extension

REQ-001/003/007/010 → SPEC-016 → PKG-007/IF-007 → WP-007 → VER-016. Product adapter implementation does not satisfy first-public-run engineering/research promotion. WP-007 role acceptance and source labels apply throughout.

## Historical source inspection

SPEC-017 is allocated to [WP-008](WP-008.md), which defines the source capture,
typed historical comparison, query boundaries, and verification. Its scope is
source inspection and does not promote a corpus claim or first public run.
