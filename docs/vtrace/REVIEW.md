# Final Pre-code Review

## Scope and Decision

Repo: SWITCHYARD

Gate type: greenfield implementation-entry review

Date: 2026-08-21

Decision: `pass_with_risk` for **WP-001 Exact Foundation only**.

The principles-first VTRACE baseline is complete enough to begin one bounded
Rust package. This decision authorizes the WP-001 entry checks and, only after
they pass, its exact model/admission implementation. It does not claim WP-001
is started, implemented, verified, validated, adopted, safe for operations, or
approved by any allocation or transport authority.

WP-002 through WP-011, GAUGE and TARMAC adoption, a Consumer Gate decision,
solver/backend selection, a runtime queue or dispatcher, RLINE extraction,
publication, and any TRACKER pointer update remain blocked.

## Review Basis

The gate reviewed child-repository `main` at
`f427a034d285e2a16b7ea9172f9fdffa3c05db3f` and the complete settled chain:

| Basis | Gate result used here |
|---|---|
| Mission through Specification Baseline | Accepted intent, constraints, user scenarios, requirements, and target contracts. |
| Systems and scheduling-method research | Representative system lessons and algorithm-neutral evidence support checker-first sequencing; no product or method is treated as universal. |
| Architecture, Interfaces, Design | Neutral core, consumer-owned domain adapters, exact admission, independent checking, comparison/repair separation, custody, and authority handoffs are allocated. |
| Code Rigor | Rust 2024, MSRV 1.85.0, exact checked arithmetic, deterministic ordering, committed lockfile, `#![forbid(unsafe_code)]`, and L0/L1/L2 policy are fixed. |
| Implementation Plan and Source Plan | One package first; no generator/solver through WP-008; in-memory, synthetic-first, deny-by-default custody; later physical and source capabilities remain gated. |
| Work Packages | WP-001..011 have explicit entries, exits, owners, prohibitions, rollback units, and stop boundaries. |
| Verification and Validation | VER-001..017 and VAL-SCN-001..012 have planned owners and evidence destinations; no greenfield execution result is preclaimed. |
| Trace | Every controlled ID family has forward/reverse coverage, explicit status inheritance, deferral destinations, and orphan/drift controls. |
| Eight-role final review | 0 P1, 8 P2 fixed in this gate, and 16 P3 fixed or assigned to named later gates. |

The repository still contains no `Cargo.toml`, `Cargo.lock`, `src/`, Rust source,
solver, executable corpus, product CI receipt, adopter evidence, or operational
integration. That is the correct input state for this gate.

## Gate Checklist

- [x] Mission, CONOPS, Requirements, and Specification Baseline are settled.
- [x] Architecture, Interfaces, Design, and Code Rigor are settled.
- [x] Implementation Plan, Source Plan, and scheduling doctrine are settled.
- [x] Work Packages, Verification, Validation, and Trace are settled.
- [x] Bidirectional controlled-ID and evidence-destination coverage is complete.
- [x] All P1/P2 findings from prior stages are closed.
- [x] Domain policy and authority remain with GAUGE, TARMAC, and authorized processes.
- [x] The first implementation slice requires no solver, generator, adapter, external payload, persistence, network, or public compatibility contract.
- [x] Missing implementation, validation, adoption, and authority evidence remains visibly blocked.
- [x] WP-001 has a bounded product contract, entry checkpoint, L1 exit, rollback unit, and stop rule.

## WP-001 Authorization Contract

### Entry checkpoint before manifest creation

WP-001 may begin on one dedicated child-repository branch and PR. Before it
creates `Cargo.toml`, it must add a reviewed pulse entry recording:

1. the current parent-artifact revisions and unchanged WP-001 scope;
2. the exact package name after a fresh registry/repository collision search;
3. MIT license and repository metadata, private-development release posture,
   Rust 2024 edition, MSRV 1.85.0, and committed `Cargo.lock` policy;
4. the complete runtime/build/development dependency and feature inventory;
5. exact versions and configuration for required advisory, license,
   dependency-policy, property/fuzz, and mutation controls, with the WP-001
   checks and later L2 checks allocated without waiver;
6. toolchain availability for MSRV 1.85.0 and the pinned current stable; and
7. confirmation that no source acquisition, credential, filesystem, network,
   persistence, GAUGE/TARMAC, RLINE, or TRACKER change is included.

The read-only review check on 2026-08-21 found the provisional
`switchyard-core` crates.io API path unregistered (`HTTP 404`) and found local
Rust 1.85.0 plus stable 1.95.0 installed. These observations are not a name
reservation or permanent tool receipt; WP-001 must refresh and retain them.
Failure of any entry item stops before manifest creation and returns to Review.

### Authorized implementation surface

After the entry checkpoint passes, WP-001 may create exactly:

- one Rust library package, its root manifest and committed lockfile;
- private exact model and admission modules;
- opaque identities/revisions, scenario-local ticks, durations, exact
  quantities/scales, half-open intervals, finite occurrences, ordered
  operations, resource requirements, constraint categories, applicability,
  policy ownership, custody declarations, and immutable basis bonds;
- typed admission that returns a complete finite accepted basis or an explicit
  invalid, unsupported, or denied result; and
- focused unit/property fixtures and package documentation using invented
  synthetic values or explicitly reviewed redistributable public material; and
- package-scoped CI/evidence configuration needed to run the required L1 lanes.

The package is standard-library-only unless the entry record presents and the
WP-001 review accepts a dependency dossier. External verification programs are
development/CI controls, not runtime dependencies.

### Prohibited surface and claims

WP-001 shall not add or imply:

- feasibility checking, conflict explanation, candidate checking/generation,
  optimization, comparison, repair, replay, or stronger proof qualification;
- a solver/backend, runtime queue, dispatcher, worker pool, fairness or
  allocation policy, logging initialization, nondeterministic execution, or
  ambient I/O;
- a CLI, schema, serialization, filesystem/network access, persistence,
  credentials, actual restricted/licensed/personal/operational payload, or
  public compatibility promise;
- rail/aviation vocabulary, standards, civil-time/recurrence policy, GAUGE or
  TARMAC adapters, RLINE dependency/extraction, or cross-repository changes; or
- operational fitness, safety, regulatory compliance, allocation approval,
  dispatch authority, signalling, or air-traffic-control authority.

An accepted basis means only that the finite input is structurally admissible
under the implemented neutral contract. It says nothing about feasibility or
the desirability, fairness, safety, or authority of a route or schedule.

## Required WP-001 Evidence and Stop Rule

WP-001 must run L0 during implementation and close only after its complete L1
contract passes, including MSRV/current-stable behavior, exact-boundary and
rejection fixtures, deterministic permutation/diagnostic ordering, docs,
dependency/source/license inspection, and the source/claim inspection named by
VER-001, VER-004, VER-016, and VER-017. Its closeout must retain the command,
environment, result, limitations, fixture custody, role review, and exact
implementation commit.

Any arithmetic ambiguity, acceptance of an incomplete/unsupported basis,
nondeterministic truth, hidden dependency or I/O, domain-policy leakage,
custody failure, stronger claim, unavailable required check, or open P1/P2
finding blocks closure. Roll back the one package branch/PR; do not weaken the
contract or reinterpret a missing tool/evidence item as a pass.

After WP-001 closes, stop. WP-002 remains blocked until a separate package
entry confirms WP-001 L1 and the independent-oracle contract. No later package
may share the WP-001 changeset or inherit this authorization.

## Controlled Risks and Deferrals

| Risk or deferral | Why it does not block WP-001 | Controlling destination |
|---|---|---|
| Provisional package identity and exact verification tools | Authorized only as a pre-manifest entry investigation; failure stops WP-001. | WP-001 entry record and review |
| Concrete Rust type/API names and encodings | May remain private while implementing the already fixed exact semantics. | WP-001; public/versioned schema waits for WP-008 |
| Candidate truth, oracle, explanations, replay, comparison, and repair | Explicitly absent from admission-only WP-001. | WP-002, WP-006, WP-007, WP-011 |
| Domain mappings, civil time, standards, service measures, and policy | No adapter or domain vocabulary is admitted in WP-001. | WP-004/005 and independent GAUGE/TARMAC adopter gates |
| Persistence, credentials, encryption, network, restricted sources, and caches | Absent and prohibited, rather than incompletely implemented. | Source Plan reopening and package-specific security/custody gate |
| Solver/backend/generator selection and proof certificates | No generator or solver is needed to represent/admit a finite basis. | WP-009..011 with a new authorization |
| Generic exact-kernel extraction | First-use code is not evidence of a shared generic seam. | Future TRACKER-owned RLINE wave after two direct consumers |
| Product verification, actor validation, adoption, and operational approval | Still planned/blocked; this review authorizes work, not outcomes. | Package evidence, Validation, adopter, consumer, and authority gates |

## Role Disposition

The standard-depth report is retained at
`signals/roles/check/switchyard-final-review-roles-check-2026-08-21.md`.
All eight P2 findings are fixed by the bounded authorization, pre-manifest
checkpoint, no-domain/no-authority language, and mandatory stop after WP-001.
All P3 findings are fixed or assigned to WP-001 closeout, a named later package,
an adopter/authority gate, Source Plan reopening, or a future TRACKER wave.

## Final Result

`pass_with_risk`: the VTRACE pre-code gate is settled and WP-001 Exact
Foundation is authorized for entry after this Review merges. No other package,
repository, product claim, or operational action is authorized.
