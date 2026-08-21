# Wave: WP-002 Candidate Truth Entry

## Goal

Settle the candidate-checker truth contract, independent-oracle entry basis,
and explicit WP-002 authorization before changing Rust.

## Trigger

WP-001 closed at L1. During WP-002 entry inspection, the accepted Design
distinguished a concrete candidate that violates constraints from model-level
infeasibility, but the exhaustive Requirements and Interfaces outcome taxonomy
had no candidate-violation class. That omission blocks implementation.

## Pulse table

| Pulse | Deliverable | Status | Outcome |
|---:|---|---|---|
| 01 | Requirements outcome amendment | settled | Candidate-local violation is distinct from model infeasibility and every degraded/failure class. |
| 02 | Specification outcome amendment | settled | Candidate/model claim scope, result bonds, handoffs, compatibility, and evidence expectations are controlled in SPEC-006..009. |
| 03 | Interfaces outcome amendment | settled | IF-004..006 now preserve candidate-local violation, stronger model claims, conditional content, handoffs, error mapping, and compatibility. |
| 04a | Design outcome alignment | settled | Deterministic checker mapping separates candidate satisfaction/violation from invalid, stale, incomplete, internal failure, model infeasibility, and no repair. |
| 04b | Work Packages alignment | settled | WP-002 entry now requires complete typed constraint/candidate semantics; exit covers only its six available classes and prohibits model infeasibility/no repair. |
| 04c | Verification alignment | settled | Oracle agreement now covers invalid/complete and satisfies/violates candidate facts; WP-002 outcome fixtures exclude model infeasibility/no repair. |
| 04d | Validation alignment | settled | Core actor acceptance distinguishes candidate violation from model infeasibility/no repair; stronger-class exercises wait for VER-015. |
| 04e | Trace alignment | settled | Stage crosswalk separates six WP-002 candidate-truth classes from later model-infeasibility/no-repair qualifiers and their evidence. |
| 05 | WP-002 entry review | settled | Six exact hard families, complete candidate fields, capacity profiles, outcome/limit/replay semantics, one-package surface, independent oracle, and core-L2 controls are authorized. |
| 06 | Candidate truth implementation | settled | Implemented the authorized exact checker/result/replay contract with fourteen retained synthetic tests and eight-role fixed point. |
| 07 | Core L2 and closeout | settled | Exhaustive oracle, adversarial/property/fuzz, mutation, platform, contract, custody, and eight-role evidence pass with no open P1/P2. |

## Boundary

No candidate generation, search, solver/backend, model-infeasibility qualifier,
comparison, repair, adapter, domain policy, CLI/schema, ambient I/O, RLINE, or
TRACKER pointer update belongs in this wave.

## Stop rule

Advance exactly one VTRACE deliverable at a time. Any ambiguous primary outcome,
uncheckable constraint payload, shared production/oracle evaluator, false
infeasibility implication, nondeterminism, custody leak, authority claim, or open
P1/P2 blocks the next pulse.
