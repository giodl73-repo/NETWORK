# Trace Matrix

## Scope and Decision

Repo: SWITCHYARD

Decision: `pass_with_risk` for trace planning only. This artifact provides
bidirectional coverage from accepted intent through planned implementation,
Verification, Validation, evidence, and review. It does not claim that planned
code, tests, adopters, user evidence, performance, operational authority, or
release evidence exists.

WP-001 exact admission is implemented and passed L1. Requirement status remains
`accepted target`; WP-002 and later implementation, product validation, and
adopter evidence remain blocked. This outcome-alignment artifact may record
only its planning hygiene and `.roles` review as passed. It does not authorize
WP-002 Rust, a solver, adapters, source acquisition, RLINE extraction, or a
TRACKER pointer update.

## Trace Semantics

Trace records relationships, not inheritance of status or claim strength:

- an accepted parent does not make its child implemented;
- implemented code does not make a requirement verified;
- passing Verification does not make a workflow validated;
- synthetic canary evidence does not make a consumer adopted;
- adopter L2 does not confer allocation, dispatch, safety, compliance, or
  operational authority; and
- a later capability or claim cannot borrow evidence from an earlier package.

Every future evidence-bearing row binds the exact parent-artifact revisions,
work package, implementation/adopter commits, fixture/source/custody revisions,
Verification and Validation receipts, roles decision, limitations, and rollback
unit. A rerun or amended parent creates successor trace/evidence; history is not
rewritten.

Trace status vocabulary is `accepted_target`, `planned`, `blocked`, `passed`,
`failed`, `deferred`, `not_applicable`, `superseded`, or `retired`. The combined
status `accepted_target / evidence_blocked` below means the semantic contract is
settled but no implementation claim may be made.

## Technical Allocation Bundles

These bundles make the requirement matrix readable while retaining exact
architecture, interface, design, and Code Rigor identities. They allocate
existing decisions only; they do not create product vocabulary or packages.

| Bundle | Specification family | Architecture | Interfaces | Design | Code Rigor |
|---|---|---|---|---|---|
| TA-01 Exact basis/admission | SPEC-001..005 | ARCH-001, ARCH-003, ARCH-006, ARCH-009, ARCH-011, ARCH-014 | IF-001, IF-002, IF-008, IF-010, IF-011 | DES-001..005, DES-014, DES-015 | CR-003..010, CR-012, CR-014 |
| TA-02 Outcome/checker/evidence | SPEC-006..009 | ARCH-001, ARCH-004, ARCH-005, ARCH-008, ARCH-013, ARCH-014 | IF-003..006 | DES-006, DES-007, DES-012, DES-014, DES-015 | CR-002..006, CR-009, CR-010, CR-013, CR-014 |
| TA-03 Comparison/repair | SPEC-010..012 | ARCH-005..008, ARCH-014 | IF-001, IF-004, IF-005, IF-007, IF-009 | DES-007..012, DES-014, DES-015 | CR-002..006, CR-008..010, CR-013, CR-014 |
| TA-04 Replay/reproducibility | SPEC-013, SPEC-014 | ARCH-001, ARCH-006, ARCH-011 | IF-005, IF-008, IF-012 | DES-012, DES-014, DES-015 | CR-005, CR-006, CR-010, CR-012 |
| TA-05 Domain/authority boundary | SPEC-015..018 | ARCH-002, ARCH-003, ARCH-007..009, ARCH-011 | IF-001, IF-005, IF-009..011 | DES-003, DES-005, DES-010..012, DES-014, DES-015 | CR-005, CR-010, CR-011, CR-014 |
| TA-06 General custody | SPEC-019, SPEC-020 | ARCH-001, ARCH-006, ARCH-009, ARCH-011 | IF-001, IF-005, IF-006, IF-010..012 | DES-014, DES-015 | CR-007..010, CR-014 |
| TA-07 Profiles/access/network | SPEC-021..025 | ARCH-005, ARCH-007, ARCH-008 | IF-001, IF-005, IF-007, IF-009, IF-011 | DES-008, DES-010..012, DES-014, DES-015 | CR-002, CR-005, CR-010, CR-011, CR-014 |
| TA-08 Service value/resilience/policy | SPEC-026..030 | ARCH-005, ARCH-007, ARCH-008, ARCH-014 | IF-001, IF-005, IF-007, IF-009, IF-011 | DES-008..012, DES-014, DES-015 | CR-002..006, CR-010, CR-011, CR-013, CR-014 |
| TA-09 Sensitive service custody | SPEC-031 | ARCH-001, ARCH-006, ARCH-009, ARCH-011, ARCH-014 | IF-001, IF-005, IF-009..012 | DES-014, DES-015 | CR-006..010, CR-014 |
| TA-10 Capability/package governance | cross-cutting and SPEC-NF-006 | ARCH-004, ARCH-010..014 | IF-003, IF-004, IF-006, IF-012 | DES-006, DES-007, DES-013..015 | CR-001..014 |

TA-10 explicitly closes the downstream trace omission for `ARCH-011` through
`ARCH-014`: local/analytical deployment is enforced by WP-001..008 and CR-007/
CR-011/CR-014; workload-specific claims by WP-009 and VER-014/VAL-SCN-012;
backend qualification by WP-002/WP-011 and VER-003/VER-015; resource and
cancellation posture by WP-002/WP-009/WP-010 and VER-002/VER-014. This is no
new scope. A future package that contradicts these bonds must reopen its parent
plans rather than treating prior omission as permission.

## Candidate Outcome Stage Trace

The global taxonomy is exhaustive, but no package inherits authority to emit
every class. This crosswalk controls the staged evidence boundary:

| Outcome scope | Parent contract | Owning implementation stage | Verification | Validation | Evidence / prohibited shortcut |
|---|---|---|---|---|---|
| Complete candidate satisfies the exact accepted hard basis | REQ-006..008; SPEC-006..008; IF-004/005; DES-006/007 | WP-002 | VER-002/003 core L2 | VAL-SCN-005 core subset | EVID-VER-002 and EVID-VAL-001; checker/oracle agreement is not approval, safety, or optimality. |
| Complete candidate violates one or more checked constraints | REQ-006/007/009/010; SPEC-006..009; IF-004..006; DES-006/007 | WP-002 | VER-002/003 core L2 | VAL-SCN-005 core subset | EVID-VER-002 and EVID-VAL-001; candidate-local evidence cannot become model infeasibility or no repair. |
| Invalid input/model, incomplete evaluation, internal failure, or stale result | REQ-006/007/010; SPEC-006..008; IF-004/005; DES-006/007/012 | WP-002 as applicable | VER-002/004 core L2 | VAL-SCN-005/008 core subset | EVID-VER-002 and EVID-VAL-001; partial facts cannot overwrite deterministic precedence. |
| Model `infeasible` | REQ-006/007/009; SPEC-006/007/009; IF-003..006; DES-007 and deferred DDES-004 | WP-011 after applicable WP-009/010 evidence | VER-015 per-claim L2 | VAL-SCN-005 stronger-class extension and VAL-SCN-012 | EVID-VER-010 and EVID-VAL-001/009; candidate violation, search exhaustion, or backend status is not a proof. |
| `no admissible repair` | REQ-006/010 plus repair contract; SPEC-006/008 and IF-004/005/007; DES-007/009 | WP-007 supplied-repair truth plus WP-011 completion qualifier | VER-012 and VER-015 per-claim L2 | VAL-SCN-003/005 stronger-class extension/012 | EVID-VER-007/010 and EVID-VAL-001/004/009; an empty or rejected supplied set is not completion. |

WP-002 closes only the first three rows. Its six available primary classes are
`feasible candidate`, `candidate violates constraints`, `invalid input/model`,
`incomplete evaluation`, `internal failure`, and `stale result`.

## Requirement Forward Trace

The Specification column follows the accepted one-to-one/many coverage in
`SPECIFICATION_BASELINE.md`. Verification and Validation entries are primary
destinations; their own matrices retain additional overlapping methods.

| Requirement | Parent intent / scenario | Specification / allocation | Work package / owner | Verification | Validation | Planned evidence | Status |
|---|---|---|---|---|---|---|---|
| REQ-001 | NEED-001, NEED-005; CON-010, CON-011; Common Workflow | SPEC-001 / TA-01 | WP-001, WP-003, WP-008 | VER-001, VER-005, VER-013 | VAL-SCN-004, VAL-SCN-011 | EVID-VER-001/003/008; EVID-VAL-001/008 | accepted_target / evidence_blocked |
| REQ-002 | NEED-002; CO-SCN-005 | SPEC-002 / TA-01 | WP-001, WP-003, WP-008 | VER-001, VER-003, VER-005 | VAL-SCN-005, VAL-SCN-011 | EVID-VER-001/002/003; EVID-VAL-001/008 | accepted_target / evidence_blocked |
| REQ-003 | NEED-004; CON-003; CO-SCN-003, CO-SCN-007 | SPEC-003 / TA-01 | WP-001, WP-003 | VER-001, VER-005 | VAL-SCN-003, VAL-SCN-006 | EVID-VER-001/003; EVID-VAL-004/005 | accepted_target / evidence_blocked |
| REQ-004 | NEED-001, NEED-007; CO-SCN-001, CO-SCN-002, CO-SCN-004 | SPEC-004 / TA-01 | WP-001, WP-003, WP-004, WP-005 | VER-001, VER-004, VER-006, VER-008 | VAL-SCN-001, VAL-SCN-002, VAL-SCN-004 | EVID-VER-001/003/004/005; EVID-VAL-001/002/003 | accepted_target / evidence_blocked |
| REQ-005 | NEED-003; CON-010; CO-SCN-003, CO-SCN-006 | SPEC-005 / TA-01 | WP-001, WP-007 | VER-001, VER-004, VER-012 | VAL-SCN-003, VAL-SCN-008 | EVID-VER-001/007; EVID-VAL-004/001 | accepted_target / evidence_blocked |
| REQ-006 | NEED-002, NEED-006; CON-004; CO-SCN-005 | SPEC-006 / TA-02 | WP-002; WP-009..011 later | VER-002, VER-003, VER-014, VER-015 | VAL-SCN-005, VAL-SCN-012 | EVID-VER-002/009/010; EVID-VAL-001/009 | accepted_target / evidence_blocked |
| REQ-007 | NEED-002; CON-004; CO-SCN-005 | SPEC-007 / TA-02 | WP-002; WP-009..011 later | VER-002, VER-003, VER-014, VER-015 | VAL-SCN-005, VAL-SCN-012 | EVID-VER-002/009/010; EVID-VAL-001/009 | accepted_target / evidence_blocked |
| REQ-008 | NEED-002, NEED-004; Authority Handoffs | SPEC-008 / TA-02 | WP-002; WP-009..011 later | VER-002, VER-003, VER-014, VER-015 | VAL-SCN-005, VAL-SCN-012 | EVID-VER-002/009/010; EVID-VAL-001/009 | accepted_target / evidence_blocked |
| REQ-009 | NEED-002; CO-SCN-001, CO-SCN-002, CO-SCN-005 | SPEC-009 / TA-02 | WP-002; WP-009..011 later | VER-002, VER-003, VER-014, VER-015 | VAL-SCN-001, VAL-SCN-002, VAL-SCN-005 | EVID-VER-002/004/005/009/010; EVID-VAL-001/002/003 | accepted_target / evidence_blocked |
| REQ-010 | NEED-002, NEED-006; CO-SCN-005 | SPEC-008 / TA-02 | WP-002; WP-009..011 later | VER-002, VER-003, VER-014, VER-015 | VAL-SCN-005, VAL-SCN-012 | EVID-VER-002/009/010; EVID-VAL-001/009 | accepted_target / evidence_blocked |
| REQ-011 | NEED-003; CON-010; CO-SCN-003 | SPEC-010 / TA-03 | WP-006, WP-007 | VER-011, VER-012 | VAL-SCN-003 | EVID-VER-006/007; EVID-VAL-004 | accepted_target / evidence_blocked |
| REQ-012 | NEED-003, NEED-004; CO-SCN-003 | SPEC-010 / TA-03 | WP-006, WP-007 | VER-011, VER-012 | VAL-SCN-003 | EVID-VER-006/007; EVID-VAL-004 | accepted_target / evidence_blocked |
| REQ-013 | NEED-003, NEED-005; CO-SCN-003, CO-SCN-006 | SPEC-011 / TA-03 | WP-006, WP-007 | VER-011, VER-012 | VAL-SCN-003, VAL-SCN-008 | EVID-VER-006/007; EVID-VAL-004/001 | accepted_target / evidence_blocked |
| REQ-014 | NEED-006; CO-SCN-003 | SPEC-012 / TA-03 | WP-006, WP-007; WP-011 qualifier | VER-011, VER-012, VER-014, VER-015 | VAL-SCN-003, VAL-SCN-012 | EVID-VER-006/007/009/010; EVID-VAL-004/009 | accepted_target / evidence_blocked |
| REQ-015 | NEED-004, NEED-006; CO-SCN-003 | SPEC-012 / TA-03 | WP-006, WP-007; WP-011 qualifier | VER-011, VER-012, VER-014, VER-015 | VAL-SCN-003, VAL-SCN-012 | EVID-VER-006/007/009/010; EVID-VAL-004/009 | accepted_target / evidence_blocked |
| REQ-016 | NEED-003, NEED-005; CON-010; CO-SCN-003, CO-SCN-006 | SPEC-001 / TA-01 | WP-001, WP-002, WP-007 | VER-001, VER-002, VER-004, VER-012 | VAL-SCN-003, VAL-SCN-008 | EVID-VER-001/002/007; EVID-VAL-004/001 | accepted_target / evidence_blocked |
| REQ-017 | NEED-003; CON-010; CO-SCN-003, CO-SCN-006 | SPEC-005 / TA-01 | WP-001, WP-002, WP-007 | VER-001, VER-002, VER-004, VER-012 | VAL-SCN-003, VAL-SCN-008 | EVID-VER-001/002/007; EVID-VAL-004/001 | accepted_target / evidence_blocked |
| REQ-018 | NEED-005; CO-SCN-006 | SPEC-013 / TA-04 | WP-002, WP-008 | VER-002, VER-004, VER-013 | VAL-SCN-008, VAL-SCN-011 | EVID-VER-002/008; EVID-VAL-001/008 | accepted_target / evidence_blocked |
| REQ-019 | NEED-005; CON-005; CO-SCN-006 | SPEC-014 / TA-04 | WP-002, WP-008; WP-009..011 later | VER-002..004, VER-013..015 | VAL-SCN-008, VAL-SCN-011, VAL-SCN-012 | EVID-VER-002/008/009/010; EVID-VAL-001/008/009 | accepted_target / evidence_blocked |
| REQ-020 | NEED-004, NEED-007; CON-002; CO-SCN-001, CO-SCN-002, CO-SCN-004 | SPEC-015 / TA-05 | WP-001, WP-003, WP-004, WP-005 | VER-001, VER-005, VER-006, VER-008 | VAL-SCN-001, VAL-SCN-002, VAL-SCN-004, VAL-SCN-010 | EVID-VER-001/003/004/005; EVID-VAL-001/002/003/007 | accepted_target / evidence_blocked |
| REQ-021 | NEED-001, NEED-007; CO-SCN-001 | SPEC-016 / TA-05 | WP-004 plus GAUGE adopter | VER-006, VER-007 | VAL-SCN-001, VAL-SCN-010 | EVID-VER-004; EVID-VAL-002/007 | accepted_target / evidence_blocked |
| REQ-022 | NEED-001, NEED-007; CO-SCN-002 | SPEC-017 / TA-05 | WP-005 plus TARMAC adopter | VER-008, VER-009 | VAL-SCN-002, VAL-SCN-010 | EVID-VER-005; EVID-VAL-003/007 | accepted_target / evidence_blocked |
| REQ-023 | NEED-001, NEED-007; CO-SCN-004 | SPEC-015 / TA-05 | WP-001, WP-003, WP-008 | VER-001, VER-003, VER-005, VER-013 | VAL-SCN-004 | EVID-VER-001/002/003/008; EVID-VAL-001 | accepted_target / evidence_blocked |
| REQ-024 | NEED-004, NEED-009..013; Authority Handoffs | SPEC-018 / TA-05 | WP-002, WP-004, WP-005, WP-007, WP-008; later capabilities | VER-002, VER-006..009, VER-012..015 | VAL-SCN-001..003, VAL-SCN-007, VAL-SCN-011/012 | EVID-VER-002/004/005/007..010; EVID-VAL-002..004/008/009 | accepted_target / evidence_blocked |
| REQ-025 | CON-001; Operating Boundary | SPEC-018 / TA-05 | every package and adopter gate | VER-002, VER-006..009, VER-012..015 | every applicable scenario | package/adopter receipts plus EVID-VAL-* | accepted_target / evidence_blocked |
| REQ-026 | NEED-008; CON-009; all scenarios | SPEC-019 / TA-06 | WP-001, WP-003..005, WP-008 | VER-001, VER-005, VER-006, VER-008, VER-013 | VAL-SCN-001, VAL-SCN-002, VAL-SCN-009 | EVID-VER-001/003/004/005/008; EVID-VAL-002/003/006 | accepted_target / evidence_blocked |
| REQ-027 | NEED-008; CON-009, CON-016 | SPEC-020 / TA-06 | WP-002, WP-004, WP-005, WP-008..010 | VER-002, VER-006, VER-008, VER-013, VER-014 | VAL-SCN-001, VAL-SCN-002, VAL-SCN-009, VAL-SCN-012 | EVID-VER-002/004/005/008/009; EVID-VAL-002/003/006/009 | accepted_target / evidence_blocked |
| REQ-028 | NEED-008; all scenarios | SPEC-019 / TA-06 | WP-001, WP-003..005 | VER-001, VER-005, VER-006, VER-008 | VAL-SCN-001, VAL-SCN-002, VAL-SCN-009 | EVID-VER-001/003/004/005; EVID-VAL-002/003/006 | accepted_target / evidence_blocked |
| REQ-029 | NEED-009, NEED-013; CON-011, CON-012; CO-SCN-007 | SPEC-021 / TA-07 | WP-001, WP-003, WP-006, WP-007 | VER-001, VER-005, VER-010..012 | VAL-SCN-006, VAL-SCN-007 | EVID-VER-001/003/006/007; EVID-VAL-004/005 | accepted_target / evidence_blocked |
| REQ-030 | NEED-009; CON-011; CO-SCN-007 | SPEC-022 / TA-07 | WP-001, WP-003..007 | VER-001, VER-004..012 as applicable | VAL-SCN-001, VAL-SCN-002, VAL-SCN-006, VAL-SCN-007 | EVID-VER-001/003..007; EVID-VAL-002..005 | accepted_target / evidence_blocked |
| REQ-031 | NEED-009, NEED-006; CO-SCN-005, CO-SCN-007 | SPEC-022 / TA-07 | WP-002..007 | VER-002, VER-004..012 as applicable | VAL-SCN-005, VAL-SCN-006, VAL-SCN-007 | EVID-VER-002..007; EVID-VAL-001/004/005 | accepted_target / evidence_blocked |
| REQ-032 | NEED-010; CON-012, CON-013; CO-SCN-007 | SPEC-023 / TA-07 | WP-004..007 | VER-006, VER-008, VER-010..012 | VAL-SCN-001, VAL-SCN-002, VAL-SCN-006, VAL-SCN-007 | EVID-VER-004..007; EVID-VAL-002..005 | accepted_target / evidence_blocked |
| REQ-033 | NEED-010, NEED-005; CON-016; CO-SCN-007 | SPEC-023 / TA-07 | WP-004..007 | VER-006, VER-008, VER-010..012 | VAL-SCN-001, VAL-SCN-002, VAL-SCN-006, VAL-SCN-009 | EVID-VER-004..007; EVID-VAL-002/003/005/006 | accepted_target / evidence_blocked |
| REQ-034 | NEED-011; CON-013, CON-014; CO-SCN-007 | SPEC-024 / TA-07 | WP-004..007 | VER-006, VER-008, VER-010..012 | VAL-SCN-001, VAL-SCN-002, VAL-SCN-006 | EVID-VER-004..007; EVID-VAL-002/003/005 | accepted_target / evidence_blocked |
| REQ-035 | NEED-010, NEED-011; CON-012; CO-SCN-001, CO-SCN-007 | SPEC-025 / TA-07 | WP-004..007 | VER-006, VER-008, VER-010..012 | VAL-SCN-001, VAL-SCN-002, VAL-SCN-006 | EVID-VER-004..007; EVID-VAL-002/003/005 | accepted_target / evidence_blocked |
| REQ-036 | NEED-013, NEED-004; CON-012; CO-SCN-007 | SPEC-026 / TA-08 | WP-004..007 | VER-006, VER-008, VER-010..012 | VAL-SCN-001, VAL-SCN-002, VAL-SCN-006, VAL-SCN-007 | EVID-VER-004..007; EVID-VAL-002..005 | accepted_target / evidence_blocked |
| REQ-037 | NEED-013; CON-012, CON-013; CO-SCN-007 | SPEC-027 / TA-08 | WP-004..007 | VER-006, VER-008, VER-010..012 | VAL-SCN-001, VAL-SCN-002, VAL-SCN-006, VAL-SCN-007 | EVID-VER-004..007; EVID-VAL-002..005 | accepted_target / evidence_blocked |
| REQ-038 | NEED-002, NEED-010..013; CON-001, CON-012; CO-SCN-007, CO-SCN-008 | SPEC-027 / TA-08 | WP-002..009, WP-011 as applicable | VER-002, VER-003, VER-005, VER-006, VER-008, VER-010..015 | VAL-SCN-001..007, VAL-SCN-012 | EVID-VER-002..010; EVID-VAL-001..005/009 | accepted_target / evidence_blocked |
| REQ-039 | NEED-012; CON-010, CON-015; CO-SCN-008 | SPEC-028 / TA-08 | WP-004..007 | VER-006, VER-008, VER-011, VER-012 | VAL-SCN-003, VAL-SCN-007 | EVID-VER-004..007; EVID-VAL-004 | accepted_target / evidence_blocked |
| REQ-040 | NEED-012, NEED-013; CON-015; CO-SCN-008 | SPEC-029 / TA-08 | WP-004..007 | VER-006, VER-008, VER-011, VER-012 | VAL-SCN-003, VAL-SCN-007 | EVID-VER-004..007; EVID-VAL-004 | accepted_target / evidence_blocked |
| REQ-041 | NEED-012; CON-015; CO-SCN-008 | SPEC-029 / TA-08 | WP-004..007 | VER-006, VER-008, VER-011, VER-012 | VAL-SCN-003, VAL-SCN-007 | EVID-VER-004..007; EVID-VAL-004 | accepted_target / evidence_blocked |
| REQ-042 | NEED-011, NEED-013; CON-013, CON-014; CO-SCN-007 | SPEC-030 / TA-08 | WP-001, WP-003..008 | VER-001, VER-005, VER-006, VER-008, VER-010..013 | VAL-SCN-001, VAL-SCN-002, VAL-SCN-006, VAL-SCN-010 | EVID-VER-001/003..008; EVID-VAL-002/003/005/007 | accepted_target / evidence_blocked |
| REQ-043 | NEED-008, NEED-010; CON-016; CO-SCN-007 | SPEC-031 / TA-09 | WP-002..010 as applicable | VER-002, VER-005, VER-006, VER-008, VER-010..014 | VAL-SCN-001, VAL-SCN-002, VAL-SCN-006, VAL-SCN-009, VAL-SCN-012 | EVID-VER-002..009; EVID-VAL-002/003/005/006/009 | accepted_target / evidence_blocked |

Ranges in this matrix are inclusive shorthand over already defined stable IDs;
they do not create a new identity. The mechanical closure check expands them
before evaluating coverage.

## Nonfunctional Trace

| Constraint | Technical allocation | Work package / gate | Verification | Validation | Status |
|---|---|---|---|---|---|
| SPEC-NF-001 Revision integrity | TA-01, TA-03, TA-04 | WP-001, WP-002, WP-007 | VER-001, VER-002, VER-004, VER-012 | VAL-SCN-003, VAL-SCN-008 | accepted_target / evidence_blocked |
| SPEC-NF-002 Claim integrity | TA-02 | WP-002, WP-011 | VER-002, VER-003, VER-015 | VAL-SCN-005, VAL-SCN-012 | accepted_target / evidence_blocked |
| SPEC-NF-003 Reproducibility visibility | TA-04 | WP-002, WP-008 | VER-004, VER-013 | VAL-SCN-008, VAL-SCN-011 | accepted_target / evidence_blocked |
| SPEC-NF-004 Authority isolation | TA-05 | every package/adopter gate | VER-006..009, VER-012..015 | every applicable scenario | accepted_target / evidence_blocked |
| SPEC-NF-005 Custody preservation | TA-06 | WP-001..005, WP-008 | VER-001, VER-002, VER-006, VER-008, VER-013 | VAL-SCN-009 | accepted_target / evidence_blocked |
| SPEC-NF-006 Performance evidence | TA-10 | WP-009 only after gates | VER-014 | VAL-SCN-012 | explicit_unknown / blocked |
| SPEC-NF-007 Applicability/comparison integrity | TA-07 | WP-004..007 | VER-010, VER-011 | VAL-SCN-006 | accepted_target / evidence_blocked |
| SPEC-NF-008 Service-claim integrity | TA-08 | WP-006, WP-011 | VER-010, VER-011, VER-015 | VAL-SCN-006, VAL-SCN-012 | accepted_target / evidence_blocked |
| SPEC-NF-009 Resilience integrity | TA-08 | WP-006, WP-007 | VER-011, VER-012 | VAL-SCN-007 | accepted_target / evidence_blocked |
| SPEC-NF-010 Policy isolation | TA-07, TA-08 | WP-004..007 and adopters | VER-006, VER-008, VER-010, VER-011 | VAL-SCN-001, VAL-SCN-002, VAL-SCN-006 | accepted_target / evidence_blocked |
| SPEC-NF-011 Sensitive-service custody | TA-09 | every applicable package | VER-010, VER-013, VER-014 | VAL-SCN-009 | accepted_target / evidence_blocked |

## Reverse Trace by Downstream Owner

| Downstream owner | Upstream contract set | Verification / Validation | Closure rule |
|---|---|---|---|
| WP-001 Exact Foundation | REQ-001..005, REQ-016, REQ-017, REQ-020, REQ-023, REQ-026, REQ-028..030, REQ-042; TA-01/05/06/07/10 | VER-001/004/016/017; planning and later VAL-SCN-004/009 | Final Review authorizes exact package; L1 only, no feasibility/adoption claim. |
| WP-002 Candidate Truth | REQ-006..010, REQ-016..019, REQ-024, REQ-025, REQ-027, REQ-031, REQ-038, REQ-043; TA-02/04/06/07/08/09/10 | VER-002..004/016/017; VAL-SCN-005 core subset/008/009 | Exact typed constraint/candidate entry plus core L2 and independent oracle over the six available classes; no model infeasibility, no repair, generator, or search-completeness claim. |
| WP-003 Neutral Control | REQ-001..010, REQ-016..020, REQ-023, REQ-026..031, REQ-038, REQ-042, REQ-043; TA-01/02/05..10 | VER-005/010/016/017; VAL-SCN-004/009 | Job-shop L2; no adopter or runtime queue claim. |
| WP-004 / GAUGE gate | REQ-021, REQ-024..028, REQ-030..043; TA-05..10 | VER-006/007/010/016/017; VAL-SCN-001/006/007/009/010 | Canary L1 then independent GAUGE adopter L2. |
| WP-005 / TARMAC gate | REQ-022, REQ-024..028, REQ-030..043; TA-05..10 | VER-008..010/016/017; VAL-SCN-002/006/007/009/010 | Canary L1 then independent TARMAC adopter L2. |
| Consumer Gate | NEED-007; CON-002/013; REQ-020..025/042; ARCH-002/007/010/011 | both adopter L2; VAL-SCN-010 | Explicit retain/reduce/domain-local/pivot/reject decision; no default retain. |
| WP-006 Candidate Comparison | REQ-011..015, REQ-029..043; TA-03/07..10 | VER-010/011/016/017; VAL-SCN-006/007 | Comparison L2; no universal winner. |
| WP-007 Repair Semantics | REQ-005, REQ-011..017, REQ-024, REQ-025, REQ-029..043; TA-03/04/07..10 | VER-012/016/017; VAL-SCN-003/007 | Supplied-repair L2; empty set is not no-repair proof. |
| WP-008 Experiment Harness | REQ-001..010, REQ-016..020, REQ-023..031, REQ-038, REQ-042, REQ-043; TA-01/02/04..10 | VER-013/016/017; VAL-SCN-008/009/011 | Separate entry; no new analytical truth or public compatibility by default. |
| WP-009 Capability Bakeoff | applicable REQ-006..010/014/015/019/024/025/027/038/043; TA-02/03/04/06/08..10 | VER-014/016/017; VAL-SCN-012 | Correctness/custody gate before measurement; select-none remains valid. |
| WP-010 Conditional Generator | WP-009 selected contract; TA-02/03/06/08..10 | VER-014/016/017; VAL-SCN-012 | New authorization, replaceable adapter, every candidate rechecked. |
| WP-011 Claim Qualifiers | REQ-006..010, REQ-014, REQ-015, REQ-019, REQ-024, REQ-025, REQ-038; TA-02/03/04/05/08/10 | VER-015..017; VAL-SCN-005 stronger-class extension/012 | One independent qualifier per model-level claim; unsupported claims remain unavailable and cannot borrow WP-002 candidate evidence. |
| Future RLINE wave | ARCH-010 and demonstrated generic kernel only | equivalence/deletion/release/adopter evidence defined by TRACKER wave | Two direct consumers; separate upstream release and rollback. |

## Controlled Unknown and Deferral Trace

Open later decisions are not trace gaps when they retain an owner, prohibited
assumption, and entry gate. They remain unavailable until their destination
settles.

| IDs | Current disposition | Downstream destination / prohibition |
|---|---|---|
| SPEC-UNK-001 | Semantic envelopes fixed; encoding unopened. | WP-008 entry/compatibility plan; no debug output as format. |
| SPEC-UNK-002 | Exact time/quantity/order posture selected; concrete encoding/digest remains gated. | DES-001..005/012, Code Rigor, WP-001; schema/digest waits for WP-008. |
| SPEC-UNK-003 | Independent checker and claim isolation selected; no solver product. | WP-009..011; no backend status as truth. |
| SPEC-UNK-004 | Limit/result posture selected; thresholds absent. | WP-002 bounds and WP-009/VAL-SCN-012 workload evidence; no performance claim. |
| SPEC-UNK-005, SPEC-UNK-006 | Core mapping contract fixed; exact standards/version/mapping consumer-owned. | GAUGE/TARMAC Source Plan and adopter gates; no copied standards or simulated adoption. |
| SPEC-UNK-007 | Deny/minimize/withhold semantics selected; concrete restricted-data mechanics prohibited first slice. | Source Plan reopening before restricted/persistent use. |
| SPEC-UNK-008 | One SWITCHYARD library selected; RLINE dependency absent. | WP-001 entry; future TRACKER two-consumer extraction wave. |
| SPEC-UNK-009 | No public compatibility contract exists. | WP-008 entry, migration, Verification, Validation, and Review. |
| SPEC-UNK-010 | Rust 2024, MSRV 1.85.0, unsafe/dependency/feature and L0/L1/L2 posture selected. | WP-001 entry fixes manifest/tool configuration; future changes require review. |
| SPEC-UNK-011 | Profile applicability and separate evaluation fixed; civil/calendar transformation consumer-owned. | WP-001/003 plus adopter receipts; no core time-zone/recurrence policy. |
| SPEC-UNK-012..015 | Neutral preservation/comparison boundaries fixed; measures, thresholds, eligibility, values, and acceptance consumer-owned. | WP-004..007 plus VAL-SCN-006/007; no universal service policy. |
| SPEC-UNK-016 | Authorization/derivation/disclosure semantics fixed; concrete persistent/security mechanics unopened. | Source Plan and later gated package; first slice has no restricted payload/storage/network. |
| DARCH-001 | Semantic surfaces resolved by IF-001..012; physical Rust surface not opened. | WP-001 and later package entry decisions. |
| DARCH-002 | Mapping/loss/compatibility responsibilities resolved. | IF-011, WP-004/005 and adopter gates. |
| DARCH-003 | Exact time/numeric/order posture selected. | DES-001..005/012 and Code Rigor; serialization remains WP-008. |
| DARCH-004 | Checker/claim separation selected; solver/algorithm/proof formats gated. | DES-006/007/009/013, WP-009..011. |
| DARCH-005 | Neutral comparison/policy boundary selected; measures consumer-owned. | DES-008/010/011, IF-007/009, adopter Validation. |
| DARCH-006 | Deny/minimize/lineage/projection posture selected. | IF-010, Source Plan; concrete restricted mechanics later. |
| DARCH-007 | Language/package/build rigor selected. | Code Rigor, WP-001 entry, VER-016. |
| DARCH-008 | First-slice no persistence/cache/concurrency/backend/network/service; bounded local calls. | Implementation Plan dispositions; later evidence-gated reopening. |
| DARCH-009 | No scale/latency/completeness/optimality threshold. | WP-009 and VAL-SCN-012. |
| DARCH-010 | No public compatibility surface. | WP-008 only after separate entry. |
| DIF-001 | Physical/package/error constraints selected; concrete API private and unopened. | Code Rigor and WP-001. |
| DIF-002, DIF-003 | Serialization/CLI absent. | WP-008 separate entry and VER-013/VAL-SCN-011. |
| DIF-004 | Exact representation semantics selected; concrete encoding later. | Design/Code Rigor/WP-001; civil transformations adopters. |
| DIF-005 | Capability/qualifier seam selected; backend/proof protocol absent. | WP-009..011. |
| DIF-006 | Typed comparison posture selected; owner measures/weights absent. | WP-006/007 and adopter Validation. |
| DIF-007 | First-slice custody enforcement selected; credentials/encryption/persistence prohibited. | Source Plan reopening for later mechanics. |
| DIF-008 | Exact domain standards/mappings absent and consumer-owned. | GAUGE/TARMAC adopter packages. |
| DIF-009 | Single-threaded local first slice selected; other runtime mechanisms absent. | New workload/architecture/package gate. |
| DIF-010 | No public version/release contract. | WP-008. |
| DIF-011 | Corpus/thresholds absent. | WP-009 and VAL-SCN-012. |
| DDES-001 | Widths, exact arithmetic, deterministic collections, Rust/MSRV selected; concrete type names private. | Code Rigor and WP-001. |
| DDES-002 | One initial library selected; schema/CLI/additional packages gated. | WP-001 and WP-008. |
| DDES-003, DDES-004 | No solver/backend/proof format selected. | WP-009..011. |
| DDES-005 | Neutral unit/time receipt semantics selected; adopter transformations absent. | WP-001/003 and adopter gates. |
| DDES-006 | Consumer measures/thresholds remain external. | WP-004..007 and Validation. |
| DDES-007 | First-slice custody/no-storage posture selected; later security mechanics absent. | Source Plan reopening. |
| DDES-008 | No benchmark thresholds accepted. | WP-009/VAL-SCN-012. |
| DDES-009 | Local single-threaded first slice; persistence/cache/remote/service absent. | New evidence-gated architecture/package decision. |
| DDES-010 | Verification families/oracle/receipts selected; concrete fixture encoding/tool versions await package entry. | WP-001/002, VER-001..017. |

## Scheduling Doctrine Trace

| Doctrine | Structural destinations | Proof/acceptance destinations | Status |
|---|---|---|---|
| SP-01..05 | TA-01..03; WP-001..003/WP-006 | VER-001..005/011; VAL-SCN-004..006 | planned / evidence_blocked |
| SP-06..10 | TA-03/05/07/08; WP-003..007 | VER-005..012; VAL-SCN-001..007 | planned / evidence_blocked |
| SP-11..15 | TA-01..04/06/09/10; all applicable packages | VER-001..017; all applicable Validation | planned / evidence_blocked |
| SP-16..18 | TA-02/04/10; WP-002..011 | VER-002..017; VAL-SCN-005/008/010..012 | planned / evidence_blocked |
| PIT-01..14 | TA-01..09; WP-001..008 | VER-001..013/016/017; VAL-SCN-001..011 | planned / evidence_blocked |
| PIT-15..20 | TA-02/03/10; WP-003/WP-007/WP-009/010 | VER-005/012/014/017; VAL-SCN-003/004/012 | explicit semantics or deferred; no runtime queue claim |
| PIT-21..24 | package execution contract and TA-10 | VER-016/017; package closeout Review | planned / evidence_blocked |
| PIT-25..28 | TA-02/03/05/08/10; WP-002/003/006..011 | VER-002/003/005/011..017; applicable Validation | planned / evidence_blocked |

## Evidence and Status Transition Rules

| Transition | Required evidence | Prohibited shortcut |
|---|---|---|
| `accepted_target` to `implemented` | Authorized WP commit, exact changed surfaces, clean scope, source/custody decision, rollback, and package closeout. | Code existence or merged PR alone. |
| `implemented` to `verified` | Required L0/L1/L2 receipts from `VERIFICATION.md` on the same immutable basis with no open P1/P2. | Test name, CI badge, aggregate coverage, or backend self-report. |
| `verified` to `validated` | Applicable actor/adopter scenario receipts from `VALIDATION.md`, independent lanes, dissent, and hard-rule decisions on the same basis. | Role simulation, synthetic canary, or maintainer self-approval. |
| canary to adopter | Consumer-owned implementation/fixtures, mapping/loss/custody receipts, domain/authority review, rollback, and adopter L2. | SWITCHYARD imitation or TRACKER-relative checkout. |
| analytical result to external decision | New accept/reject/revise provenance from the authorized process. | Relabeling or mutation of SWITCHYARD evidence. |
| package evidence to release/claim | Final package/release review, exact supported claim, limitations, compatibility/custody, and retained receipts. | Inheriting a broader claim from earlier L2. |

`EVID-VER-001` exists for WP-001 L1. `EVID-VER-002` through `EVID-VER-010` and
`EVID-VAL-001` through `EVID-VAL-009` remain planned destinations, not existing
receipts. Trace planning evidence includes the historical foundation receipts
and this outcome-alignment role review.

| Planning evidence | Pointer | Result |
|---|---|---|
| EVID-TRACE-PLAN-001 | Historical Pulse 09i mechanical coverage, hygiene, scope, and then-current no-code receipt | passed |
| EVID-TRACE-PLAN-002 | `signals/roles/check/switchyard-trace-roles-check-2026-08-21.md` | passed |
| EVID-TRACE-PLAN-003 | `signals/roles/check/switchyard-wp002-candidate-outcome-trace-roles-check-2026-08-21.md` | passed for planning only |

## Change and Drift Control

Any change to NEED, CON, CO-SCN, REQ, SPEC, SPEC-NF, CONTRACT, ARCH, IF, DES,
CR, WP, VER, VAL-SCN, VA, SP, or PIT meaning triggers:

1. a successor revision of the owning artifact and this Trace matrix;
2. forward impact analysis to packages, tests, scenarios, evidence, consumers,
   custody, compatibility, and authority labels;
3. reverse orphan analysis for downstream behavior no longer justified by an
   accepted parent;
4. stale classification for affected implementation/evidence/adopter receipts;
5. applicable `.roles`, consumer, source, and authority re-review; and
6. explicit removal, migration, rollback, or supersession evidence.

Renaming or range compression cannot hide deletion. A new implementation
surface without a REQ/SPEC/CR/WP parent is an orphan and blocks closure. A
parent with no WP/VER/VAL/evidence destination is uncovered and blocks final
Review unless it is explicitly prohibited or deferred with owner and trigger.

## Coverage and Orphan Check

- [x] NEED-001..013, CON-001..016, and CO-SCN-001..008 have requirement and
  Validation destinations.
- [x] REQ-001..043 each have explicit parent intent, SPEC, technical allocation,
  WP/owner, Verification, Validation, evidence, and honest status.
- [x] SPEC-001..031 and SPEC-NF-001..011 have downstream technical, package,
  Verification, and Validation allocations.
- [x] ARCH-001..014, IF-001..012, DES-001..015, and CR-001..014 occur in exact
  technical bundles or governance trace; ARCH-011..014 are no longer orphaned.
- [x] SPEC-UNK-001..016, DARCH-001..010, DIF-001..011, and DDES-001..010 have
  selected, gated-later, or prohibited dispositions with owners/destinations.
- [x] WP-001..011, both adopter gates, Consumer Gate, and future RLINE wave
  reverse-trace to accepted parents and evidence rules.
- [x] VER-001..017, VAL-SCN-001..012, VA-01..12, SP-01..18, and PIT-01..28 have
  forward/reverse destinations without preclaiming execution.
- [x] WP-001 implementation/L1 is acknowledged; no WP-002 implementation,
  source, solver, user/adopter, operational, or TRACKER pointer evidence is
  claimed by this planning matrix.

## Gate

This Trace matrix reaches fixed point when mechanical ID coverage and reverse
orphan review pass, all eight roles report no open P1/P2, every open decision is
selected, prohibited, or owned by a named later gate, and status/evidence fields
remain honest about WP-001 and later blocked work. The WP-002 candidate-outcome
amendment review is recorded in
`signals/roles/check/switchyard-wp002-candidate-outcome-trace-roles-check-2026-08-21.md`.
It settles Trace alignment only; the WP-002 entry review is next and WP-002
implementation remains blocked.
