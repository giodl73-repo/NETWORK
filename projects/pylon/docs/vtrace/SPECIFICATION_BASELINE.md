# Specification Baseline

## Scope

Repo: PYLON

Baseline type: target (provisional)

Baseline date: 2026-06-25

VTRACE adoption scope: define the controlled behavior PYLON intends to build —
the dimension pool, scoring scale, contingency basis, corpus schema, evidence
labels, and review gate — before architecture, interfaces, or implementation
planning. Because PYLON is greenfield, every item is `target`, not observed
`current`. The dimension pool is **provisional**: dimensions and their basis are
controlled here, but per-dimension anchors and rubric weights calibrate from the
scored corpus (REQ-006) and are not asserted in this file. Future work packages
must cite `SPEC-*` / `DIM-*` IDs instead of making unanchored changes.

## Specification Sources

| Source | Evidence | Status | Notes |
|---|---|---|---|
| `README.md` | PYLON thesis, hypothesis, pipeline. | target | Public-facing repo intent. |
| `PRODUCT_PLAN.md` | Scope, non-goals, method, waves. | target | Product framing. |
| `CLAUDE.md` | House rules, pipeline, quality bar, forbidden vocabulary. | target | Operating constraints. |
| `docs/vtrace/MISSION.md` | `NEED-*`, `CON-*`. | current | VTRACE mission source. |
| `docs/vtrace/CONOPS.md` | `OPS-*` scenarios. | current | VTRACE scenario source. |
| `docs/vtrace/REQUIREMENTS.md` | `REQ-001..013`, `DEF-001..004`. | current | VTRACE requirement source. |
| `.roles/ROLE.md` | Parliament + editorial review lenses. | current | Review-lane source. |

## Dimension Pool (`DIM-*`)

The candidate pool PYLON scores existing transmission corridors/interfaces
against. Each dimension is scored 0–10. Anchors and weights are **calibrated from
the corpus** (REQ-006), not fixed here. "Primary basis" names where the input
comes from; "Default label" is the evidence posture a fresh value carries until
upgraded with a cited source (REQ-002, REQ-003).

| DIM ID | Dimension | What it measures | Primary basis | Default label |
|---|---|---|---|---|
| DIM-01 | Congestion Intensity | How often/severely the interface is a binding constraint (price separation, curtailment). | ISO/RTO congestion & LMP reports, EIA-930 | source-needed |
| DIM-02 | N-1 Redundancy | Incident transfer capacity remaining after the single largest element outage. | HIFLD topology + line ratings | heuristic |
| DIM-03 | Interregional Transfer Capability | Ability to move power across a seam/region relative to demand. | EIA-930 interchange, interregional studies | source-needed |
| DIM-04 | Renewable Interconnection Headroom | Capacity available to deliver queued renewable generation. | ISO/RTO interconnection queues | source-needed |
| DIM-05 | Load-Pocket Import Dependency | Degree a load center depends on few import paths. | Planning-area load + topology | heuristic |
| DIM-06 | Extreme-Weather Resilience | Exposure/derating under wildfire, flood, heat, ice. | FEMA/USGS hazard layers, derating studies | heuristic |
| DIM-07 | Voltage / Stability Support | Reactive support and stability-margin posture. | Planning studies (proxy where unavailable) | proxy |
| DIM-08 | Topological Path Diversity | Graph redundancy: alternative paths, edge connectivity, betweenness. | HIFLD topology (computable) | implemented |
| DIM-09 | Asset Age / Condition | Line/equipment vintage as upgrade-need proxy. | EIA-860, utility filings | proxy |
| DIM-10 | Capital-Efficiency / Benefit-Cost | Congestion-relief or deliverability benefit per unit capital. | Planning B/C studies | heuristic |
| DIM-11 | Decarbonization Leverage | How much the interface unlocks low-carbon delivery to load. | Generation mix + queue composition | heuristic |
| DIM-12 | Equity / Access Exposure | Population served and EJ-screen exposure near corridor and at served load. | EPA EJScreen, Census (computable) | implemented |
| DIM-13 | Tier-SLA Conformance | Degree the element meets its assigned tier's capacity/reliability/restoration SLA (derived; shortfall = tier-SLA gap). | Tier model + DIM-01/02/03/04/06 | heuristic |

Calibration note (per REQ-006, OPS-002): after the first corpus pass, low-variance
or redundant dimensions are retired and informative ones promoted; the rubric
version records each change. The pool above is the v0 candidate set, not a final
rubric.

## Contingency Basis (resolves DEF-002 minimum)

| ID | Rule |
|---|---|
| SPEC-CB-01 | Redundancy and resilience dimensions (DIM-02, DIM-05, DIM-06) use **N-1** (single-element outage) as the minimum contingency basis, named on every derived claim (REQ-007). |
| SPEC-CB-02 | N-2 / multi-element contingencies are optional and, when used, must be labelled as such. Default scope is N-1 (DEF-002 remains open for N-2 adoption). |

## System Tier Model (`T1–T4`) (resolves NEED-007 / REQ-014 / REQ-015)

PYLON classifies the whole interconnected system into a four-tier service
hierarchy — spanning all three interconnections, not treating them as monoliths —
with a capacity/reliability SLA per tier. This is the Grid 2.0 analog of ROUTE's
stop-first SLA network. Voltage bands are typical, not strict; role in the system
governs tier when voltage is ambiguous.

| Tier | Name | Typical role / voltage | SLA promise (target) |
|---|---|---|---|
| T1 | National Backbone | Interregional / cross-seam EHV AC (≥500 kV) and major HVDC interties, including ties between interconnections. | Firm interregional transfer; N-1 and selected N-2; black-start/restoration anchor; highest resilience hardening. |
| T2 | Regional Trunk | Bulk transmission within a region/area (≈230–500 kV). | Firm regional transfer; N-1; defined restoration target. |
| T3 | Subregional Connector | Sub-transmission serving load pockets and distribution-supply substations (≈115–230 kV). | Area reliability; N-1 where critical load; bounded restoration. |
| T4 | Local Delivery Interface | Bulk-to-distribution interface and step-down (≈69–138 kV). | Deliverability + restoration-time target; redundancy where critical. |

Each tier's SLA is expressed over four contract terms, assessed by DIM-13:

| SLA term | Meaning | Backing dimensions |
|---|---|---|
| Capacity firmness | Firm MW transfer the tier promises. | DIM-01, DIM-03, DIM-04 |
| Reliability | Contingency basis the tier must withstand (N-1 minimum; N-2 for T1). | DIM-02, DIM-05 |
| Deliverability | Generation/load deliverability at the tier. | DIM-04, DIM-11 |
| Restoration / resilience | Restoration time and hazard hardening. | DIM-06, DIM-09 |

SLA values per tier are **target and provisional** — exact thresholds calibrate
with the rubric (REQ-006) and are not asserted here. A tier-SLA shortfall is a
first-class gap (REQ-015, OPS-006).

## Controlled Specification Items

| Spec ID | Parent REQ IDs | Type | C/T/D/U | Specification Statement | Verification Method | Validation Method | Owner | Risk | Status |
|---|---|---|---|---|---|---|---|---|---|
| SPEC-001 | REQ-004 / REQ-005 | architecture | target | Every grid element is keyed by a stable bus/line/interface identifier; ISO zone, voltage class, and map id are mutable presentation fields, not keys. | schema check / inspection | OPS-001 | PYLON maintainer | high | accepted |
| SPEC-002 | REQ-001 / REQ-003 / REQ-014 | product | target | A corpus entry is one markdown file with frontmatter (id, type, termini, states, tier, sla, source rows) and a scored dimension block, regenerable from documented commands. | inspection / command review | OPS-001 | PYLON maintainer | medium | accepted |
| SPEC-003 | REQ-002 | product | target | Every quantity carries an evidence label from {implemented, heuristic, simulated, proxy, planned, held, source-needed, confidence-limited}. | artifact inspection | OPS-001 / OPS-004 | PYLON maintainer | medium | accepted |
| SPEC-004 | REQ-006 | product | target | The dimension pool is `DIM-01..DIM-13` scored 0–10; anchors and weights are calibrated from corpus variance and versioned, not fixed in this baseline. | calibration record / version diff | OPS-002 | PYLON maintainer | high | accepted |
| SPEC-005 | REQ-007 | software | target | Redundancy/resilience dimensions use N-1 minimum (SPEC-CB-01) and name the contingency basis on each claim. | analysis / inspection | OPS-003 | reliability reviewer | high | accepted |
| SPEC-006 | REQ-008 | product | target | A near-optimal region is recorded as a labelled null result; scope is not expanded to manufacture a gap. | gap-artifact inspection / review | OPS-003 | PYLON maintainer | medium | accepted |
| SPEC-007 | REQ-009 / REQ-010 | ops | target | Promotable claims pass the 7-voice parliament and 3-role editorial gate, with reliability, deliverability, benefit-cost, resilience, and EJ lenses represented. | review inspection | OPS-004 | review steward | medium | accepted |
| SPEC-008 | REQ-011 | product | target | Outputs carry a scope boundary: research/tooling/conceptual-design only; no construction readiness, power-flow validity of record, compliance, or endorsement. | editorial review | OPS-004 | PYLON maintainer | medium | accepted |
| SPEC-009 | REQ-003 | data | target | `data/sources.md` is the citation registry; every cited quantity names a registry entry, and proxies/heuristics are labelled rather than cited. | citation audit | OPS-001 | data steward | high | accepted |
| SPEC-010 | REQ-012 / REQ-013 | ops | target | VTRACE deliverables advance one at a time to a `.roles` fixed point; PYLON changes stay in the child repo until an intentional TRACKER pointer update after intake. | wave ledger / git status | OPS-005 | PYLON maintainer | low | accepted |
| SPEC-011 | REQ-014 | product | target | Every analyzed element is classified into exactly one tier (T1–T4) per the System Tier Model and carries that tier's declared SLA terms. | schema check / inspection | OPS-006 | PYLON maintainer | high | accepted |
| SPEC-012 | REQ-015 | software | target | Tier-SLA conformance (DIM-13) is assessed per element against its tier SLA; any shortfall is recorded as a tier-SLA gap and a region is not called adequate while an unaddressed shortfall stands. | analysis / gate / inspection | OPS-003 / OPS-006 | PYLON maintainer | high | accepted |

## Public Contracts

| Contract ID | Spec IDs | Surface | Compatibility Rule | Change-Control Trigger | Verification Evidence |
|---|---|---|---|---|---|
| IF-001 | SPEC-001 / SPEC-002 | corpus file (markdown + frontmatter) | Frontmatter keys are additive; `id` is immutable. | Any key rename/removal or id-semantics change. | schema check (target) |
| IF-002 | SPEC-009 | `data/sources.md` (registry) | Source entries are append/annotate; ids stable. | Removing or re-pointing a source id. | citation audit (target) |
| IF-003 | SPEC-004 | rubric version record | Dimension set + weights versioned; changes recorded. | Retiring/adding a `DIM-*` or changing weights. | calibration record (target) |
| IF-004 | SPEC-011 / SPEC-012 | tier/SLA record | Tier set (T1–T4) and per-tier SLA terms are versioned; tier reassignment is recorded. | Changing a tier definition, SLA term, or an element's tier. | tier/SLA record (target) |

## Package / Language Allocation

| Spec IDs | Package / Module | Responsibility | Forbidden Responsibility | Validation Profile |
|---|---|---|---|---|
| SPEC-001 / SPEC-004 / SPEC-005 | grid kernel (future `pylon-network`) | Graph model, topology metrics (DIM-08), N-1 redundancy (DIM-02). | Scoring policy, evidence labels, review logic. | L1 |
| SPEC-002 / SPEC-003 / SPEC-009 | corpus + data layer | File schema, source registry, evidence labels. | Graph math, design proposals. | L0/L1 |
| SPEC-007 / SPEC-008 | review layer (`.roles`) | Parliament/editorial gate, scope boundary. | Computing scores. | L0 |
| SPEC-011 / SPEC-012 | tier/SLA layer | Tier classification, SLA terms, tier-SLA conformance (DIM-13). | Setting calibrated SLA thresholds without rubric. | L1 |

## Nonfunctional Constraints

| Constraint ID | Parent Spec IDs | Constraint | Threshold / Rule | Verification Method | Status |
|---|---|---|---|---|---|
| SPEC-NF-001 | SPEC-002 / SPEC-004 | Reproducibility | Active corpus/score/gap artifacts regenerate from documented commands with labels preserved. | command review | proposed |
| SPEC-NF-002 | SPEC-009 | No raw datasets committed | Raw/cache data is gitignored; only derived, cited artifacts are committed. | inspection | proposed |
| SPEC-NF-003 | SPEC-001 | Deterministic identity | Element ids are deterministic given source inputs. | inspection / test | proposed |

## Assumptions And Unknowns

| ID | Item | Impact | Disposition | Owner |
|---|---|---|---|---|
| SPEC-UNK-001 | Some dimensions (DIM-01, DIM-03, DIM-04) depend on ISO/RTO data of varying openness. | May force proxy/source-needed labels on early corpus rows. | discovery → `data/sources.md` | data steward |
| SPEC-UNK-002 | Voltage/stability (DIM-07) rarely has open per-interface data. | Likely proxy-only at v0. | accept risk (labelled proxy) | reliability reviewer |
| SPEC-UNK-003 | Benefit-cost (DIM-10) requires study assumptions. | Heuristic until grounded. | defer to corpus calibration | energy economist |
| SPEC-UNK-004 | N-2 contingency adoption. | Affects redundancy depth. | defer (DEF-002) | reliability reviewer |

## Requirement-To-Spec Coverage

| Requirement ID | Spec IDs | Coverage Status | Notes |
|---|---|---|---|
| REQ-001 | SPEC-002, SPEC-NF-001 | covered | Regeneration path. |
| REQ-002 | SPEC-003 | covered | Evidence labels. |
| REQ-003 | SPEC-009 | covered | Citation registry. |
| REQ-004 | SPEC-001 | covered | Stable identity. |
| REQ-005 | SPEC-001 | covered | Hold/reject unidentified rows. |
| REQ-006 | SPEC-004, IF-003 | covered | Calibrated rubric. |
| REQ-007 | SPEC-005, SPEC-CB-01 | covered | N-1 minimum. |
| REQ-008 | SPEC-006 | covered | Null result. |
| REQ-009 | SPEC-007 | covered | Review gate. |
| REQ-010 | SPEC-007 | covered | Stakeholder lenses. |
| REQ-011 | SPEC-008 | covered | Scope boundary. |
| REQ-012 | SPEC-010 | covered | Child-repo scoping. |
| REQ-013 | SPEC-010 | covered | One-at-a-time VTRACE. |
| REQ-014 | SPEC-011, IF-004 | covered | Tier classification + SLA. |
| REQ-015 | SPEC-012, DIM-13 | covered | Tier-SLA gap gating. |

## Spec-To-Verification Coverage

| Spec ID | Verification IDs / Commands | Expected Result | Evidence Pointer | Status |
|---|---|---|---|---|
| SPEC-001..012 | future `VER-*` in `VERIFICATION.md` | Each spec has a credible check (schema, command, inspection, or review). | future `EVID-*` | planned |

## Role Review Notes

| Role Lens | Spec Impact | Disposition |
|---|---|---|
| Scope Keeper | Baseline defines controlled behavior and a candidate pool; it asserts no scored corridor or design. | pass |
| Citation Auditor | No quantities asserted; "Primary basis" names where inputs come from; DIM default labels enforce citation discipline. | pass |
| Numeracy Checker | Only the 0–10 scale is named; no computed scores, capacities, or costs. | pass |
| Reliability Engineer | N-1 minimum is controlled (SPEC-CB-01 / SPEC-005); N-2 deferred explicitly. | pass |
| Renewable Developer | Interconnection headroom (DIM-04) and decarbonization leverage (DIM-11) are first-class. | pass |
| Energy Economist | Initial draft labelled DIM-10 (benefit-cost) as if directly sourced; resolved by setting its default label to `heuristic` and adding SPEC-UNK-003. | resolved |
| Climate / EJ reviewers | Resilience (DIM-06) and equity exposure (DIM-12) are in the pool. | pass |
| Grid Planner | Tier model (T1–T4) makes interregional transfer and whole-system coverage first-class (SPEC-011); welcomed. | pass |
| Reliability Engineer (tier pass) | Flagged that DIM-13 Tier-SLA Conformance is derived from heuristic inputs and must not read as measured; resolved by setting DIM-13 default label to `heuristic` and stating SLA thresholds are target/provisional. | resolved |
| Transmission Engineer | Tier voltage bands are typical not strict, and role governs tier when voltage is ambiguous — accepted as stated. | pass |

Fixed-point note: two actionable findings were raised and applied — (1) the
benefit-cost dimension overclaimed its basis (DIM-10 → `heuristic`, SPEC-UNK-003);
(2) tier-SLA conformance risked reading as measured (DIM-13 → `heuristic`, SLA
thresholds marked target/provisional). No unresolved critical or major finding
remains. The tier model was reviewed against the real `.roles` panel files. Pool
and SLA values are explicitly provisional; calibration deferred to the corpus
wave.

## Specification Gate

Decision: pass_with_risk

Required before implementation planning:

- [x] Every accepted `REQ-*` maps to one or more `SPEC-*` IDs or a recorded deferral.
- [x] Every implementation work package can name parent `SPEC-*` IDs or discovery status.
- [x] Public contracts have owners and change-control triggers.
- [~] Unknowns are resolved, blocked, deferred, or converted to discovery work (SPEC-UNK-001..004 are discovery/defer/accept-risk).
- [x] Verification and validation methods are credible for the controlled claim.

Rationale: the baseline is coherent enough to drive trace, verification, and the
review gate. Residual risk is concentrated in data openness (SPEC-UNK-001/002)
and provisional dimension weights, all of which are deferred to the corpus
calibration wave rather than blocking the minimum slice.

## SPEC-016: Browser rating sandbox

Accepted WP-007 adapter requirement: native graph rating sums and largest-branch subtraction execute as actual WASM. Preserve input bounds, source versus simulation labels, hypothetical demand, baseline comparison, query/share/export and source/artifact/license downloads. No physical-flow or reliability proof. Role fixed point: all WP-007 lenses applied; Transmission/Reliability limitations resolved and equity/economics deferred to sourced research.

## SPEC-017: Historical source inspection

Accepted source-only [WP-008](WP-008.md): preserved original PDF and typed historical
MW comparison; strict four-view queries, source custody and independent old
simulation. No corpus/DIM/tier/gap or first-public-run promotion.
