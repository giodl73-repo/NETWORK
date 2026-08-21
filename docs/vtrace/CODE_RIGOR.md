# Code Rigor

## Scope and Decision

Repo: SWITCHYARD

Risk level: high for feasibility, qualification, repair, comparison, replay,
and evidence behavior; medium for repository-local planning documentation.

Decision: `pass_with_risk` for Code Rigor only. The constraints below authorize
pre-code proof planning, not implementation. No Cargo manifest, Rust source,
solver, schema, CLI, or public API is opened by this artifact.

Language baseline: Rust 2024 with MSRV 1.85.0. The implementation shall use a
committed lockfile and shall validate both the declared MSRV and current stable
Rust. Raising the MSRV requires compatibility evidence and change review.

## Physical Package Boundary

The first authorized implementation slice shall be one repository-owned library
package, provisionally `switchyard-core`. Logical modules may separate admission,
model, checking, qualification, comparison, repair, replay identity, and harness
support, but module boundaries are not independent packages or services.

A workspace, CLI, adapter package, backend package, schema package, RLINE
extraction, RUNE integration, or SCENARIUM integration requires a later work
package that demonstrates an independently testable ownership boundary. Product
correctness and builds shall not depend on TRACKER-relative paths or unpublished
peer checkouts.

## Exact Representation Rules

| Concern | Required posture | Rejected posture |
|---|---|---|
| Time | Scenario-local tick offsets and signed lags use validated `i64`-backed newtypes. Durations use validated `u64`-backed newtypes. Interval ends and differences use checked operations and reject overflow. | Floating-point hard time, implicit units, unchecked casts, or saturation. |
| Capacity | Hard usage, capacity, scale, and thresholds use validated `u64`-backed newtypes; intermediate products and sums use checked `u128` when wider arithmetic is required, then checked conversion. | `f32`/`f64` hard quantities, lossy rounding, wraparound, or silent clamping. |
| Objectives | Exact objective dimensions use signed or unsigned integer newtypes with declared direction and scale. Ratios/normalization retain exact numerator, denominator, reference basis, and comparison rule. Approximate/statistical dimensions are typed and qualified separately and cannot satisfy hard constraints. | An untyped `Vec<f64>`, hidden weighted sum, floating normalization of exact values, NaN ordering, or conversion of approximate evidence into hard truth. |
| Identity | Entity and revision identifiers are opaque validated values, never collection position. Digests carry algorithm and encoding revision; raw hash bytes are not a semantic identifier by themselves. | Ambient row order, platform hashers, or display strings as implicit identity. |
| Collections | Identity-bearing maps/sets and emitted records use deterministic ordering (`BTreeMap`, `BTreeSet`, or explicit stable sort with total tie breakers). | Observable `HashMap`/`HashSet` iteration or unstable sort order. |
| Civil time | Civil/calendar inputs remain adapter-owned and arrive with finite expansion and transformation receipts. The neutral checker consumes only admitted local ticks. | Time-zone database lookup or recurrence expansion inside hard checking. |

All narrowing conversions use `TryFrom`. Arithmetic affecting admission,
feasibility, comparison, qualification, bounds, or identity uses `checked_*` or
an equivalent proven checked abstraction. Overflow is structured invalid input
or internal failure according to its origin; it is never infeasibility.
Constraint evaluation and diagnostic emission use a documented total order over
constraint family, stable identity, relation identity, and deterministic local
tie breaker. Input order cannot silently become priority.

## Coding Constraints

| ID | Constraint | Applies to | Verification | Exception rule |
|---|---|---|---|---|
| CR-001 | Public behavior is implemented in focused modules; hand-authored functions have a 60 logical-line soft cap and bounded cyclomatic structure. | Library and later adapters | review, size inspection, focused tests | Larger functions require a work-package rationale showing why splitting would weaken clarity or invariants. |
| CR-002 | Feasibility, search/generation, explanation, comparison, repair, and outcome mapping remain distinct code paths and types. | All decision logic | module/API inspection and negative tests | No waiver for the independent candidate checker. |
| CR-003 | Invalid, unsupported, stale, incomplete, infeasible, no-repair, and internal-failure states are typed; no string matching, empty list, Boolean, panic, or backend status substitutes for the primary outcome contract. | Public and internal boundaries | exhaustive-match tests and retained fixtures | Impossible states require a cited invariant and debug assertion; input-driven paths still return an error. |
| CR-004 | Hard-feasibility arithmetic obeys the exact representation rules and reports overflow, range, unit, and scale failures structurally. | Admission, checker, repair bounds | boundary/property tests and arithmetic inspection | None. |
| CR-005 | Repeated inputs produce the same admitted basis, checker result, conflict ordering, comparison ordering, and replay identity under one implementation revision. Permitted backend nondeterminism remains recorded and cannot affect checker truth. | Core and capability boundaries | replay, permutation, golden, and differential tests | A nondeterministic generator requires an explicit seed/divergence posture and every candidate remains independently checked. |
| CR-006 | Every loop, recurrence expansion, traversal, repair neighborhood, capability call, and emitted collection has declared count/work/time/memory/output or cancellation bounds. | Whole implementation | limit tests, review, cancellation fixtures | Library calls require named input bounds and failure mapping. |
| CR-007 | `unsafe` Rust, FFI, dynamic loading, shell execution, and in-process native solver bindings are forbidden in the first slice. Network access and filesystem writes are absent from the core library. | First implementation slice | `#![forbid(unsafe_code)]`, source/dependency inspection | Requires a separate design and security/source-custody gate; `unsafe` cannot be hidden in repository code. |
| CR-008 | Public constructors, deserialization, mutation/builders, and pre-evaluation admission enforce the same invariants. No alternate path creates unchecked evidence-bearing values. | Model and boundary types | table-driven negative, mutation, and round-trip tests | Internal unchecked constructors, if later proven necessary, remain private and cite the enforcing invariant. |
| CR-009 | Panics, `unwrap`, `expect`, indexing, and assertions are prohibited on input-, backend-, or resource-dependent library paths. | Production library code | Clippy plus review and adversarial fixtures | `expect` is limited to tests or a locally proven compile-time invariant with an explanatory comment. |
| CR-010 | Evidence is append-only and basis-bonded; a result cannot be relabeled, strengthened, or detached from its admitted basis, checker revision, assumptions, limits, and qualification. | Qualification, replay, evidence | mutation, substitution, and claim-removal tests | None for evidence used outside a process-local diagnostic. |
| CR-011 | Domain policy and authority remain outside the neutral package. GAUGE/TARMAC mappings preserve losses and authority labels; analytical feasibility never becomes operational safety, approval, allocation, dispatch, or compliance. | Core, adapters, docs, emitted labels | adapter contract tests and role review | None. |
| CR-012 | Formatting, compilation, warnings, tests, docs, MSRV, package contents, dependency policy, and repository hygiene gates pass before a work package closes. | Whole repository | validation ladder below | A temporary toolchain waiver names owner, affected command, risk, expiry/revisit trigger, and evidence record. |
| CR-013 | Cancellation, exhaustion, timeout, and capability loss preserve any completely checked candidate only under the exact recorded incomplete-search posture; they never establish infeasibility, no repair, completeness, or optimality. | Capability orchestration and outcome mapping | cancellation-at-boundary and limit fixtures | None. |
| CR-014 | Every user-facing result and export carries the analytical-model scope, source/policy completeness posture, and explicit non-authority label through adapters and rendering. | Result, evidence, adapter, and future CLI surfaces | claim-removal and round-trip tests plus role review | None. |

## Dependency and Feature Policy

Production dependencies default to the standard library. Each proposed crate
must name the capability it supplies, why local code is less safe or maintainable,
license and source, MSRV impact, default-feature posture, transitive risk,
determinism/numeric effects, and removal plan. Dependencies are registry/release
pinned through `Cargo.lock`; Git dependencies and required local patches are not
accepted for a reproducible baseline.

The first slice has no RLINE runtime dependency. In particular,
`rgraph-core`/`ropt-core` floating-point interfaces cannot implement exact hard
feasibility. RLINE remains the eventual generic-kernel destination only after
repeated stable use. RPLAN/RCOUNT patterns inform packaging and audit tests but
their domain crates are not dependencies. RUNE and SCENARIUM integrations are
separate, optional later adapters after stable SWITCHYARD contracts exist.

Default features remain minimal. Features are additive capabilities, not ways
to change invariant, result, numeric, or authority semantics. Every supported
feature combination used for release is tested; mutually incompatible features
fail at compile time. Solver/backend SDKs do not enter the neutral core and no
solver product is selected here.

## Error, Logging, and Data Policy

- Library errors are typed, non-exhaustive where public evolution requires it,
  and retain machine-readable category plus relevant identity/path context.
- Human messages are not compatibility contracts. Sensitive or unrestricted
  source values do not enter errors, logs, snapshots, or golden fixtures.
- The core emits structured diagnostics through return values; it does not
  initialize logging, read environment policy, terminate the process, or write
  files.
- A future serialized artifact declares schema revision, canonicalization
  rules, compatibility posture, and retained fixtures before becoming public.
  Serialization format and hash algorithm remain unopened until that work
  package; tests must not accidentally canonize debug output.
- Fixture sources, licenses/rights, transformations, synthetic status, and
  expected claims are recorded. No copyrighted operational dataset is copied
  merely to make a test realistic.
- Raw source payloads, credentials, personal data, operationally restricted
  details, and backend-native diagnostics are rejected or quarantined at the
  boundary; minimized handoff diagnostics use allowlisted fields.

## Verification Ladder

| Level | Required checks | Closure meaning |
|---|---|---|
| Documentation now | `git diff --check`; repository governance checks; `.roles` fixed point; absence of `Cargo.toml`, `src/`, and `*.rs`. | Code Rigor is internally consistent and opens only proof planning. |
| L0 per implementation change | `cargo fmt --check`; `cargo check --locked --all-targets --all-features`; `cargo clippy --locked --all-targets --all-features -- -D warnings`; focused unit and negative tests; `git diff --check`. | Fast syntax, lint, local invariant, and hygiene feedback. |
| L1 work-package closure | `cargo test --locked --all-targets --all-features`; `cargo test --locked --doc`; retained positive/negative fixture replay; checker permutation/replay tests; MSRV test. | The package behavior and exact checker contract pass across supported targets/features. |
| L2 pre-release or algorithmic-risk change | Property tests for arithmetic/ordering/invariants; fuzz targets for admission and future decoding; differential checker oracle on exhaustively enumerable small instances; mutation/substitution/limit/cancellation tests; `cargo doc --locked --no-deps`; `cargo package --locked`; dependency/license/advisory review. | Boundary, adversarial, packaging, and supply-chain evidence support the claimed release scope. |

CI shall run on Windows and Linux. Platform-specific behavior is rejected from
the neutral semantics; any unavoidable platform surface receives an adapter and
cross-platform fixture. Benchmarks run on named retained workloads, record
hardware/toolchain/configuration, distinguish warmup and measured samples, and
support only the measured performance claim. A regression threshold belongs to
the pre-code proof plan or later evidence—not this artifact.

## Required Test Families

1. Minimal accepted and rejected single-resource schedules, including touching
   half-open intervals and equal-tick ordering.
2. Overflow, underflow, narrowing, scale mismatch, zero/maximum value, and
   signed-lag boundaries.
3. Stable output under entity, constraint, and candidate input permutations.
4. One retained fixture for every primary result class and claim-strength
   downgrade.
5. Candidate substitution, stale revision, incomplete candidate, unsupported
   constraint, missing evidence, and corrupted lineage failures.
6. Exhaustive small-instance comparison against a deliberately simple checker
   oracle independent from future generators.
7. Baseline immutability, repair-bound enforcement, complete changed-commitment
   lineage, and zero-candidate complete/incomplete distinction.
8. Resource/work/output limit and cancellation behavior without fabricated
   infeasibility, no-repair, completeness, optimality, or unqualified partial
   success; cancellation immediately before and after candidate qualification
   is covered.
9. Adapter loss receipts and non-claim tests for rail, aviation, civil time,
   profile, network form, accessibility, resilience, and authority labels.
10. Public-result non-authority labels survive adapters and rendering, and
    removal or strengthening of those labels fails tests.
11. Future serialization canonical round trips, unknown-field/version behavior,
    and retained compatibility fixtures before any format is public.

## Change Control and Waivers

Changes to exact numeric posture, primary outcomes, hard-constraint meaning,
checker independence, deterministic ordering, authority labels, compatibility,
MSRV, unsafe policy, package boundary, or dependency direction require a traced
work package and the relevant `.roles` lanes. Generated evidence is never
manually repaired and then treated as reproduced.

| ID | Constraint | Exception | Owner | Expiry / revisit trigger |
|---|---|---|---|---|
| none | n/a | No active waivers. | n/a | n/a |

## Portfolio Reuse Decision

The companion R-series audit records the evidence behind the dependency
posture. SWITCHYARD adopts these proven portfolio patterns now: deterministic
ordering, typed failures, canonical/retained positive and negative fixtures,
independent audit/replay, optional bridges, package-source independence, and
locked MSRV/release gates. It does not assume that similarly named repositories
share compatible semantics.

## Trace and Controlled Deferrals

| Input | Code Rigor resolution |
|---|---|
| DARCH-003 / DDES-001 | Integer widths, exact arithmetic, deterministic collections, and identity rules selected. Concrete schema/digest encoding remains a controlled serialization decision. |
| DARCH-007 / SPEC-UNK-010 | Rust 2024, MSRV 1.85.0, one-package boundary, unsafe/dependency/feature policies, and L0/L1/L2 checks selected. |
| ARCH-010 / SPEC-UNK-008 | First package remains SWITCHYARD-owned; RLINE dependency/extraction requires demonstrated stable reuse. |
| DDES-002 / DIF-001 | Physical package and error constraints selected. Concrete types, functions, ownership, schema, and CLI remain for implementation planning and reviewed work packages. |
| DDES-003 / DDES-004 | Solver product, backend dependency/protocol, certificates, and winning configuration remain at the pre-code capability bakeoff/proof gate. |

Controlled deferrals to the pre-code proof plan are: exact work packages;
trace/verification/validation artifacts; workload corpus and acceptance
thresholds; independent checker oracle construction; capability bakeoff
procedure; concrete public API and serialization decisions; CI workflow; and
the final implementation authorization decision.

## Gate

Code Rigor settles only when all repository roles reach fixed point, governance
validation passes, and the repository still contains no Rust/Cargo scaffold.
Passing this gate authorizes the next proof-plan artifact only. It does not
authorize implementation or select a solver.
