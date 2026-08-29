# Verification Plan

## Scope and Decision

Repo: SWITCHYARD

Decision: `pass_with_risk` for verification planning only. This artifact fixes
how future SWITCHYARD implementation claims will be checked. It does not claim
that implementation-dependent checks have run, authorize any work package,
create Cargo/Rust/CI surfaces, select a solver or fuzzing product, acquire
sources, open an adopter package, or update TRACKER.

WP-001 is `passed` at L1. WP-002 is implemented at core L2. WP-003 is
implemented as a test-only neutral job-shop control and its exact local/remote
test, regression, contract, and role evidence passes at job-shop L2. Its
separate Validation component remains open. All later implementation and
adopter rows remain `planned` or `blocked`.

Verification answers whether an artifact conforms to its accepted technical
contract. It does not establish service usefulness, domain acceptance,
operational safety, allocation approval, dispatch authority, regulatory
compliance, or real-world performance; those claims require their named
Validation, adopter, authority, and evidence gates.

## Result and Evidence Rules

Verification uses these result states:

| State | Meaning |
|---|---|
| `planned` | Method, expected result, and owner are fixed, but no executable artifact exists. |
| `blocked` | A named parent package, source, adopter, or claim gate has not passed. |
| `passed` | The exact recorded command or review ran successfully on the exact recorded basis. |
| `failed` | Observed evidence contradicted the expected result or a required command could not complete. |
| `not_applicable` | A reviewed package decision proves the method does not apply; silence is not non-applicability. |

A command appearing here is a future contract, not evidence that it ran. Every
future `passed` result requires a retained receipt containing:

- verification/evidence ID, work package, parent-artifact revisions, source and
  fixture revisions, implementation commit, dirty-state check, and changed
  paths;
- OS, architecture, exact Rust/Cargo/tool versions, feature set, configuration,
  seed or exhaustive-domain revision, limits, and start/end time;
- exact command, exit code, result summary, retained output pointer, and any
  withheld/quarantined diagnostic posture;
- supported claim and explicit non-claims, known limitation, role disposition,
  and reopening trigger; and
- for an external adopter, immutable SWITCHYARD and consumer commits plus the
  consumer-owned evidence pointer.

Generated evidence is append-only and basis-bonded. A rerun creates a new
receipt; it does not edit a prior failure into a pass. Missing, corrupt,
restricted, stale, or partial evidence keeps the affected row open.

## Verification Matrix

The later Trace stage maps every individual requirement and specification to
these methods and concrete tests. Ranges below are complete verification
allocations, not permission to implement the corresponding package.

| Verification ID | Requirement coverage | Primary method and expected evidence | Owner / package | Minimum level | Status |
|---|---|---|---|---|---|
| VER-001 Exact admission | REQ-001..005, REQ-016, REQ-017, REQ-020, REQ-023, REQ-026, REQ-028..030, REQ-042 | Table-driven boundary tests, property checks, mutation, and source inspection accept one exact finite basis or return the required structural rejection before feasibility. | SWITCHYARD / WP-001 | L1 | passed for WP-001 L1 |
| VER-002 Outcome truth | REQ-006..010, REQ-016..019, REQ-024, REQ-025, REQ-027, REQ-031, REQ-038, REQ-043 | Every WP-002-applicable primary class, downgrade, deterministic precedence, diagnostic strength, replay relation, qualification, custody projection, and non-authority label passes retained positive/negative fixtures; model infeasibility and no repair are absent by construction. | SWITCHYARD / WP-002 | core L2 | passed; EVID-VER-002 |
| VER-003 Independent checker agreement | REQ-002, REQ-006..010, REQ-019, REQ-023, REQ-038 | Production checker and the separately reviewed simple oracle agree over the complete bounded domain on invalid versus complete candidate, satisfaction versus candidate violation, and normalized established violations; every mismatch blocks closure and is retained. | Verification custodian / WP-002 | core L2 | passed; EVID-VER-002 |
| VER-004 Determinism and exactness | REQ-004, REQ-005, REQ-016..019, REQ-030, REQ-031 | Exact arithmetic boundaries, repeated runs, input permutations, stale mutations, and result-order assertions preserve truth and documented total order. | SWITCHYARD / WP-001..003 | package L1/L2 | passed through WP-003 applicable scope |
| VER-005 Neutral job-shop control | REQ-001..010, REQ-016..020, REQ-023, REQ-026..031, REQ-038, REQ-042, REQ-043 | Invented same-boundary job-shop fixtures cover capacity, precedence, separation, profiles, saturation, omission, hard deadlines, policy labels, and negative states without transport or runtime-dispatch concepts. | SWITCHYARD / WP-003 | job-shop L2 | passed; EVID-VER-003 |
| VER-006 Rail contract canary | REQ-004, REQ-020, REQ-021, REQ-024..028, REQ-030..043 | Minimized synthetic round-trip/loss/custody/claim-removal tests preserve adapter-declared rail semantics and never produce a granted-path claim. | SWITCHYARD / WP-004 | L1 | blocked by WP-003 |
| VER-007 Rail adoption | REQ-021, REQ-024, REQ-025, applicable REQ-029..043 | GAUGE-owned cyclic timetable demonstration, transformation receipts, negative/stale cases, cross-repo tests, domain/authority review, and rollback evidence pass on immutable commits. | GAUGE / external adopter gate | adopter L2 | blocked by WP-004 |
| VER-008 Aviation contract canary | REQ-004, REQ-020, REQ-022, REQ-024..028, REQ-030..043 | Minimized synthetic round-trip/loss/custody/claim-removal tests preserve adapter-declared aviation semantics and keep request, candidate, and allocation distinct. | SWITCHYARD / WP-005 | L1 | blocked by WP-003 |
| VER-009 Aviation adoption | REQ-022, REQ-024, REQ-025, applicable REQ-029..043 | TARMAC-owned seasonal declared-capacity demonstration, transformation receipts, negative/stale cases, cross-repo tests, domain/authority review, and rollback evidence pass on immutable commits. | TARMAC / external adopter gate | adopter L2 | blocked by WP-005 |
| VER-010 Profile and service posture | REQ-029..038, REQ-042, REQ-043 | Applicable/missing/zero/excluded, peak through exceptional profiles, accessibility, last-mile, network-form, protected-obligation, tradeoff, and claim-removal fixtures preserve declared consumer posture without defaults. | SWITCHYARD plus adopters / WP-003..006 | applicable L2 | WP-003 declared-policy/unsupported-protected subset passed; later service scope blocked |
| VER-011 Candidate comparison | REQ-011..015, REQ-029..043 | Exact lexicographic, threshold, Pareto, and within-tier fixtures cover dominance, incomparability, missing evidence, category swaps, topology eligibility, and claim strengthening without a universal winner. | SWITCHYARD / WP-006 | comparison L2 | blocked by Consumer Gate |
| VER-012 Repair semantics | REQ-005, REQ-011..017, REQ-024, REQ-025, REQ-029..043 | Baseline mutation, allowed/forbidden relaxation, complete changed-commitment lineage, outage/capacity loss, cancellation, residual-conflict, and stale-handoff fixtures check supplied repairs only. | SWITCHYARD / WP-007 | repair L2 | blocked by WP-006 |
| VER-013 Harness compatibility | REQ-001..010, REQ-016..020, REQ-023..031, REQ-038, REQ-042, REQ-043 | Canonical/unknown-version, corrupt/oversized input, atomic-output, path, exit-code, machine/human parity, restricted-canary, packaging, and migration tests add no new analytical truth. | SWITCHYARD / WP-008 | harness L2 | blocked by separate entry review |
| VER-014 Capability integrity | REQ-006..010, REQ-014, REQ-015, REQ-019, REQ-024, REQ-025, REQ-027, REQ-038, REQ-043 | Frozen-corpus correctness gates, unsupported-feature results, boundary cancellation/fault tests, minimized-view inspection, diagnostic quarantine, removal, and clean no-backend behavior precede any measurement or selection. | SWITCHYARD / WP-009/010 | capability L2 | blocked by later gates |
| VER-015 Claim qualifiers | REQ-006..010, REQ-014, REQ-015, REQ-019, REQ-024, REQ-025, REQ-038 | Each infeasibility, bound, optimality, completeness, minimality, or no-repair qualifier passes an independent valid/malformed/substituted/stale/incomplete/overflow/cancellation checker suite; unavailable verification downgrades the claim. | Independent verifier owner / WP-011 | per-claim L2 | blocked by claim gate |
| VER-016 Code rigor | CR-001..014 | Static analysis, source/API inspection, exact boundary tests, dependency/license/advisory checks, packaging, role review, and required L0/L1/L2 commands pass without an active waiver. | SWITCHYARD / every package | package level | passed through WP-003 job-shop L2 |
| VER-017 Doctrine regression | SP-01..18, PIT-01..28 | Named structural checks and adversarial fixtures remain linked to every applicable package closeout; a deferred pitfall retains its named later owner and prohibited claim. | SWITCHYARD / every package | package level | passed through WP-003 applicable doctrine; later scope blocked |

No row verifies runtime FIFO, aging, fairness selection, backlog dispatch,
deadline dispatch, retry/circuit execution, or starvation prevention in
WP-001..008. Tests may verify exact declared constraints and preserve or reject
policy labels, but diagnostic ordering is never allocation priority.

## Independent Checker Oracle

### Purpose and independence

VER-003 checks one caller-supplied complete candidate. It is not a generator,
optimizer, dispatcher, proof that no candidate exists, or implementation of
`no admissible repair`.

The oracle shall:

1. use a deliberately plain test-only representation separate from production
   model, admission, interval, capacity, conflict, and outcome types;
2. receive a one-way, reviewable projection of already generated test values,
   never call production evaluation helpers, and never share comparison or
   arithmetic functions with the checker under test;
3. independently evaluate range, completeness, order/precedence, interval,
   separation, and capacity conditions using the algorithm below;
4. return only the semantic facts in its contract: invalid versus complete
   candidate and, only for a complete candidate, satisfies versus violates the
   projected exact hard basis plus normalized established violation tuples;
5. compare that projection with a separately defined projection of the
   production result, so formatting and internal representation cannot create
   false agreement; and
6. receive a Scheduling Researcher and Rust Systems Engineer algorithm review
   before its first evidence can close core L2.

A second programming language is optional and does not by itself establish
independence. If the oracle is Rust, it remains test-only and its module cannot
be imported by production code.

### Frozen exhaustive domain

Oracle domain revision `ORACLE-DOMAIN-001` exhaustively enumerates every
structurally admitted combination within all of these limits:

| Dimension | Bound |
|---|---|
| Operations | 0 through 3 opaque stable operation IDs. |
| Resources | 1 or 2 opaque stable resource IDs. |
| Horizon | Local ticks 0 through 4; no civil-time interpretation. |
| Duration | 1 or 2 ticks; interval end must remain within the horizon. |
| Capacity and use | Exact integers 1 or 2; one declared requirement per operation in the base stratum. |
| Precedence | No edge or stable-ID-forward edges; admitted graphs are acyclic. |
| Separation | 0 or 1 tick on a declared ordered pair. |
| Candidate starts | Every tick that yields an in-horizon interval, including touching and simultaneous placements. |
| Input order | Canonical declaration order for every semantic combination. Order invariance is a separate retained stratum covering canonical/reverse order across the 708-case smoke projection and targeted permutations of operations, resources, requirements, constraints, placements, and assignments. |

Zero/max numeric values, signed lags, multi-resource operations, capacity
profiles, setup rules, unsupported constraints, malformed identities, and
larger instances require explicit treatment. Two additional exhaustive strata
extend the base domain:

- `ORACLE-DOMAIN-001-PROFILE`: one resource, 0 through 2 operations, the same
  horizon/duration/use bounds, one capacity boundary at tick 1, 2, or 3, and
  capacity 1 or 2 independently on each adjacent segment; and
- `ORACLE-DOMAIN-001-MULTI`: two resources, 0 through 2 operations, the same
  horizon/duration/capacity/use bounds, and every non-empty resource subset as
  each operation's declared requirements.

Zero/max numeric values, signed lags, setup rules, unsupported constraints,
malformed identities, and larger instances belong to targeted boundary/
property/fuzz strata rather than being silently sampled into the exhaustive
claim. No test report may call those extensions exhaustive.

This input-order amendment removes factorial declaration-order multiplication
from the exhaustive semantic domain. It is a reviewed P2 narrowing: declaration
order is not a scheduling fact, production admission normalizes it, and the
separate permutation stratum must agree exactly without inflating the semantic
case count. The retained domain manifest records the exact enumerator revision, number of
generated/admitted/rejected cases by stratum, projection revision, and corpus
digest. Adding a semantic dimension creates `ORACLE-DOMAIN-002` or later and
retains prior-domain replay. Removing a case or narrowing a bound requires a
P2 review disposition.

### Oracle algorithm

For each projected candidate, the oracle independently:

1. verifies every required operation appears exactly once and every referenced
   identity/range belongs to the projected admitted basis;
2. computes interval ends with checked arithmetic and evaluates precedence and
   separation relations directly;
3. partitions the horizon at every operation start/end and capacity boundary;
4. for each resource and elementary half-open region, sums the declared use of
   every active operation with checked arithmetic and compares it to capacity;
5. emits normalized violation tuples ordered by constraint family, stable
   identities, time region, relation identity, and an oracle-local final tie
   breaker; and
6. returns invalid without a candidate-truth conclusion when validity fails,
   `satisfies` only for a complete candidate with an empty violation set, and
   `violates` only for a complete candidate with a nonempty violation set.

The production checker and oracle must agree on the projected semantic result,
not merely both avoid a panic. Any mismatch, oracle overflow, enumeration gap,
projection loss, or nondeterministic corpus count is `failed` and blocks WP-002.
Neither oracle branch nor its production projection can emit or imply model
`infeasible` or `no admissible repair`.

## Fixture and Adversarial Test Families

| Fixture family | Required cases and transformations | Primary coverage | Ownership |
|---|---|---|---|
| VF-001 Admission | Minimal accepted basis; missing/duplicate/conflicting identities; cycle/order; unit/scale; unsupported semantics; applicability; custody denial; stale basis. | VER-001, CR-003/004/008 | SWITCHYARD synthetic |
| VF-002 Exact boundaries | Touching intervals; zero/maximum values where admitted; signed-lag edges; overflow/underflow/narrowing; checked products/sums; scale mismatch. | VER-001/004, CR-004 | SWITCHYARD synthetic |
| VF-003 Outcomes | One retained case for each WP-002-applicable class and downgrade; deterministic precedence; candidate violation never maps to model infeasibility; model infeasibility/no repair are absent; no candidate is fabricated on invalid/incomplete/fault/stale/cancelled/limit paths. | VER-002, CR-003/013 | SWITCHYARD synthetic |
| VF-004 Permutation/replay | Every supported input permutation, repeated run, revision mutation, identical/changed/invalid/non-reproducible basis, deterministic total order. | VER-002/004, CR-005 | SWITCHYARD synthetic |
| VF-005 Oracle | Complete `ORACLE-DOMAIN-001`, independent projections, deliberately injected checker/oracle mutants, mismatch retention. | VER-003 | Verification custodian |
| VF-006 Saturation/policy | Simultaneous overcapacity, omitted operation, hard latest finish, equal-time permutation, protected operation, undeclared preemption, policy label, independent branch failure. | VER-005, PIT-15..20 | SWITCHYARD synthetic |
| VF-007 Limits/cancellation | Every declared work/memory/output bound; cancellation immediately before and after qualification; complete checked candidate under explicit incomplete-search posture only. | VER-002/014, CR-006/013 | SWITCHYARD synthetic; later backend-specific |
| VF-008 Custody/leakage | All source classes/modifiers; missing/stale/revoked authorization; over-requested minimized view; unmistakably synthetic non-secret restricted sentinels and canary strings absent from errors, panic/fault captures, snapshots, diffs, reports, packets, adapters, and CLI. | VER-001/002/013/014, REQ-026/027/043 | Source Custody Auditor-approved synthetic sentinels |
| VF-009 Authority | Remove, replace, or strengthen analytical/non-authority labels; renderer round trips; external accept/reject/revise as new provenance; absence of actuation interfaces. | VER-006..009/012/013, CR-011/014 | SWITCHYARD canary plus adopter-owned proof |
| VF-010 Profiles/topology | Missing/zero/excluded/applicable dimensions; peak, midday, evening, overnight, weekday, weekend, seasonal, exceptional; direct, hub, timed hub, grid, trunk/flexible feeder; accessibility/last-mile and protected obligations. | VER-010/011 | Synthetic core cases plus consumer-owned semantics |
| VF-011 Comparison | Lexicographic/threshold/Pareto/exact-tier boundaries; incomparable candidates; missing evidence; dimension category swap; policy revision; no hidden scalar or universal winner. | VER-011 | SWITCHYARD synthetic |
| VF-012 Repair | Immutable baseline; every relaxation boundary; delta lineage; residual conflict; outage/capacity loss; protected slack; zero supplied candidates; stale pre-handoff check. | VER-012 | SWITCHYARD synthetic plus adopter baselines |
| VF-013 Harness | Canonical round trip; unknown version/field; corrupt/oversized input; path safety; atomic output; exit code; machine/human parity; compatibility migration; package contents. | VER-013 | SWITCHYARD synthetic after WP-008 entry |
| VF-014 Capability | Unsupported workload; malformed/duplicate candidate; backend fault/timeout/exhaustion/cancellation; nondeterminism; diagnostic quarantine; removal and no-backend fallback. | VER-014 | Frozen authorized corpus plus synthetic faults |
| VF-015 Qualifier | Valid, malformed, substituted, stale, incomplete, overflowed, cancelled, unsupported, and claim-strengthened evidence for each independent qualifier. | VER-015 | Independent verifier owner |

Golden fixtures assert semantic fields, not debug text, platform paths, or
unordered serialization. Property and fuzz failures are minimized and retained
only when Source Plan permits the bytes; restricted failure material is reduced
to an authorized synthetic reproducer or recorded as a safe withheld receipt.

## Validation Commands and Lanes

### Current WP-003 verification amendment

WP-003 adds only the authorized test/support surface and Verification evidence.
The retained commands prove the production package surface is unchanged:

```powershell
git diff --check
$VerificationPaths = @(
    "docs/vtrace/VERIFICATION.md",
    "tests/support/mod.rs",
    "tests/wp003_neutral_control.rs",
    "context/waves/2026-08-29-wp003-neutral-control-entry/WAVE.md",
    "context/waves/2026-08-29-wp003-neutral-control-entry/pulses/pulse-04-wp003-verification.md",
    "signals/simulate/contract/switchyard-wp003-neutral-control-contract-2026-08-29.md",
    "signals/roles/check/switchyard-wp003-neutral-control-closeout-roles-check-2026-08-29.md"
)
$Unfinished = rg -n -i "T[B]D|T[O]DO|F[I]XME|P[L]ACEHOLDER|X[X]X" -- $VerificationPaths
if ($LASTEXITCODE -gt 1) { exit $LASTEXITCODE }
if ($Unfinished) { $Unfinished; exit 1 }
$ProductDiff = git diff main...HEAD --name-only -- Cargo.toml Cargo.lock src .github
if ($ProductDiff) { $ProductDiff; exit 1 }
git status --short
cargo test --locked --test wp003_neutral_control
```

Expected result: hygiene and all eight controls pass; only test/support Rust and
evidence paths differ; production, manifest/lockfile, and CI surfaces do not.

### Future L0

Run on every implementation change before commit:

```powershell
cargo fmt --all --check
cargo check --locked --all-targets --all-features
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked --lib
git diff --check
```

The active package closeout additionally records its exact focused positive and
negative test filters. L0 cannot close a work package or support a release.

### Future L1

Run before push and package closure:

```powershell
cargo fmt --all --check
cargo check --locked --all-targets --all-features
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked --all-targets --all-features
cargo test --locked --doc --all-features
cargo tree --locked --all-features
cargo metadata --locked --format-version 1
git diff --check
git status --short
```

The CI matrix repeats the full L1 suite on all four required lanes:

| OS | Toolchain | Required use |
|---|---|---|
| Windows | Rust 1.85.0 | Declared MSRV compatibility. |
| Linux | Rust 1.85.0 | Declared MSRV and platform independence. |
| Windows | Current stable pinned by the evidence receipt | Current compiler behavior. |
| Linux | Current stable pinned by the evidence receipt | Current compiler and release baseline. |

Local MSRV parity uses `rustup run 1.85.0` with the same Cargo commands. A
future CI workflow must contain equivalent commands rather than a weaker alias.
Platform-dependent neutral truth, ordering, identities, or fixture output fails
the package.

### Future L2

L2 includes required L1 lanes plus the package-applicable VF families and:

```powershell
cargo doc --locked --no-deps --all-features
cargo package --locked
cargo tree --locked --all-features --edges all
cargo metadata --locked --format-version 1
```

Before WP-001 creates a manifest, its entry review fixes and records the exact
versions/configuration for advisory, license, dependency-policy, fuzz, and
mutation tools. Those tools are development/CI controls, not SWITCHYARD runtime
dependencies. Their executable commands then become part of the immutable
package closeout basis; an unavailable required tool is a failure, not a waived
pass. Until that entry decision, this plan does not invent unreviewed tools or
configuration files.

Core L2 additionally requires complete `ORACLE-DOMAIN-001`, deterministic
property cases, retained fuzz regressions, and deliberate mutation/substitution
tests. Fuzz and property campaigns record seed/corpus revision, duration or
case count, limits, crashes, minimization, and retained reproducer posture.
Mutation evidence records the exact mutants and proves the suite rejects
semantic changes; a mutation score without mutant identity is insufficient.

Package/adopter L2 adds only the evidence named by its Work Package. WP-003 job-
shop L2 is not adopter L2; SWITCHYARD canary L1 is not GAUGE or TARMAC adopter
L2; no earlier level silently closes a later feature or claim.

## Code Rigor Verification

| Constraint | Verification method | Required evidence |
|---|---|---|
| CR-001 | Source/complexity inspection and focused behavioral tests. | Function-size exceptions, if any, name rationale and invariant owner. |
| CR-002 | Module/type dependency inspection plus tests that generation, checking, explanation, comparison, repair, and outcome mapping cannot substitute for one another. | Dependency map and negative compile/runtime contract tests. |
| CR-003 | Exhaustive outcome fixtures and match inspection. | Every primary/negative state is typed; no Boolean, empty list, panic, string, or backend status substitutes. |
| CR-004 | Arithmetic source inspection, boundary/property tests, and oracle comparison. | Checked operations/conversions and structural overflow/range/unit/scale outcomes. |
| CR-005 | Permutation, replay, golden semantic, and differential checks. | Same truth/order/identity on identical basis; permitted generator divergence remains explicit. |
| CR-006 | Bound inventory, limit/cancellation tests, and output-size inspection. | Every loop/traversal/capability/output has a named enforced bound. |
| CR-007 | Crate/source/dependency inspection and `#![forbid(unsafe_code)]`. | No forbidden first-slice unsafe, FFI, dynamic loading, shell, network, filesystem write, or native solver binding. |
| CR-008 | Constructor/admission/mutation/round-trip negative table. | No alternate path creates unchecked evidence-bearing values. |
| CR-009 | Clippy plus source/adversarial review. | No input/backend/resource-driven panic, unwrap, expect, unchecked index, or assertion. |
| CR-010 | Mutation, substitution, stale, and claim-removal tests. | Evidence remains append-only and inseparable from basis, checker revision, assumptions, limits, and qualification. |
| CR-011 | Neutral capability inspection, adapter contract tests, and domain/authority review. | No domain policy or operational/safety/approval/allocation/dispatch/compliance claim. |
| CR-012 | Exact L0/L1/L2 receipts, docs/package/dependency/license/advisory inspection, and clean scope. | Required lane passes or an unexpired reviewed waiver record blocks stronger closure. |
| CR-013 | Cancellation/exhaustion/timeout/capability-loss injection immediately before and after qualification. | No fabricated infeasibility, no-repair, completeness, optimality, or unqualified partial success. |
| CR-014 | Adapter/renderer round trip and label removal/strengthening mutations. | Every user-facing surface retains model/source/policy completeness and non-authority posture. |

## External Adopter Verification

GAUGE and TARMAC each own their adapter, source/standard choices, civil/calendar
transformation, fixtures, policy applicability, domain review, and operational
authority. An adopter receipt must include:

- an immutable released or committed SWITCHYARD contract identity and immutable
  consumer implementation identity, with no TRACKER-relative build dependency;
- consumer-owned source/custody records and synthetic/redistributable fixture
  evidence, while SWITCHYARD retains only minimized contract canaries and safe
  pointers/receipts;
- mapping completeness, semantic loss, round-trip, stale, denied, unsupported,
  calendar/time transformation, claim-removal/strengthening, and rollback tests;
- SWITCHYARD L1/L2 and consumer L1/L2 results on Windows/Linux where supported;
- rail continuity/headway/connection/possession evidence for GAUGE or seasonal
  capacity/separation and request/candidate/allocation evidence for TARMAC; and
- independent domain and Safety/Authority decisions stating exactly what the
  analytical proof does and does not establish.

Historic rights, new entry, fairness, priority, regulation, and acceptance are
TARMAC/consumer policy inputs; rail standards, path allocation, capacity rules,
and dispatch remain GAUGE/rail-authority concerns. Contrasting fixtures verify
that SWITCHYARD preserves supported declarations or rejects unsupported ones;
they do not test a universal policy answer.

Both adopter L2 receipts are required for the Consumer Gate. Failure, semantic
loss, unavailable consumer evidence, or a domain-local model mismatch pauses
WP-006/007/009/010/011 and triggers the planned shared-core/domain-local/pivot
review. Verification cannot waive that decision.

## Capability and Performance Evidence

No performance threshold or solver selection applies before WP-009. Later
capability evidence is admissible only after correctness, custody, and claim
qualification pass for each run. The frozen manifest records workload strata,
inclusion/exclusion, source/rights, feature support, model/decomposition size,
configuration, seed/divergence, work/memory/time/output limits, cancellation,
hardware, OS, toolchain, warmup/measured samples, raw retained measurements,
summary method, and unsupported/failure results.

Measurements compare like-for-like qualified outcomes. A faster invalid,
incomplete, unverified, custody-denied, or semantically weaker result cannot win.
Toy or favorable cases cannot support a general performance claim. Every claim
names the exact corpus and environment; no benchmark establishes operational
capacity, schedule quality, or future performance.

WP-010 also requires the backend dossier, fault injection at every capability/
qualification boundary, diagnostic quarantine, complete removal, and clean
no-backend fallback. Queue, fairness, aging, deadline, preemption, or retry
behavior is verified only if an authorized consumer-owned contract explicitly
defines it; no backend default becomes neutral policy.

## Planned Evidence Ledger

| Evidence ID | Type | Pointer / future receipt | Covers | Current result |
|---|---|---|---|---|
| EVID-VER-PLAN-001 | documentation commands | Pulse 09g command receipt | Historical Verification artifact hygiene and then-current no-code posture | passed |
| EVID-VER-PLAN-002 | role review | `signals/roles/check/switchyard-verification-roles-check-2026-08-21.md` | Eight-role fixed point | passed |
| EVID-VER-PLAN-003 | outcome-alignment role review | `signals/roles/check/switchyard-wp002-candidate-outcome-verification-roles-check-2026-08-21.md` | WP-002 outcome/oracle Verification amendment fixed point | passed for planning only |
| EVID-VER-001 | L1 receipts | Pulse 03; product commit `f6361f4`; PR #25 run `32513639906` | VER-001/004/016/017 | passed at WP-001 L1 |
| EVID-VER-002 | core L2 report | Pulse 07, contract simulation, role report, oracle/property/fuzz/mutation manifests, and PR CI receipt | VER-002..004/016 | passed for WP-002 core L2 |
| EVID-VER-003 | job-shop L2 report | Pulse 04, WP-003 contract simulation, closeout role report, `tests/wp003_neutral_control.rs`, and PR #40 CI receipt | VER-004/005, applicable VER-010, VER-016/017 | passed for WP-003 job-shop L2 |
| EVID-VER-004 | rail canary/adopter reports | SWITCHYARD WP-004 plus immutable GAUGE receipt | VER-006/007/010 | blocked by WP-003 |
| EVID-VER-005 | aviation canary/adopter reports | SWITCHYARD WP-005 plus immutable TARMAC receipt | VER-008..010 | blocked by WP-003 |
| EVID-VER-006 | comparison L2 report | Future WP-006 receipt | VER-010/011 | blocked by Consumer Gate |
| EVID-VER-007 | repair L2 report | Future WP-007 receipt | VER-012 | blocked by WP-006 |
| EVID-VER-008 | harness L2 report | Future WP-008 receipt | VER-013 | blocked by entry review |
| EVID-VER-009 | capability report | Future WP-009/010 frozen-manifest receipts and dossier | VER-014 | blocked by later gates |
| EVID-VER-010 | claim-specific reports | Future WP-011 independent verifier receipts | VER-015 | blocked by claim gate |

## Stop Rules and Gaps

| Condition or gap | Impact | Required disposition |
|---|---|---|
| WP-003 control passes, but its separate Validation component is not settled. | Verification cannot close usefulness or comprehension claims. | Keep WP-003 closure and WP-004/005 entry blocked until the bounded WP-003 Validation pulse settles. |
| Oracle projection, algorithm, domain enumeration, or corpus count is incomplete or shares production semantics. | Core checker independence is unproven. | Fail VER-003 and block WP-002 closure and every downstream package. |
| A checker/oracle mismatch or nondeterministic truth/order remains unexplained. | Candidate validity/satisfaction/violation evidence is unreliable. | Retain mismatch, open P1/P2 review, and block core L2. |
| A required negative, overflow, stale, limit, cancellation, custody, or claim-removal path lacks evidence. | Success-path tests can hide unsafe strengthening. | Block the affected package; do not accept aggregate coverage as a substitute. |
| Restricted/raw operational material appears in a fixture, log, diagnostic, report, or evidence bundle. | Custody breach and tainted evidence. | Stop use/distribution, invoke Source Plan incident posture, quarantine safely, and invalidate downstream evidence. |
| Job-shop fixture requires transport concepts or claims a queue/dispatcher. | Shared boundary is not neutral or scope has expanded. | Fail WP-003 L2 and perform shared-core/domain-local/pivot review. |
| Either adopter L2 fails or is unavailable. | Two-consumer shared-infrastructure thesis is unproven. | Pause the Consumer Gate and downstream shared expansion; do not simulate adoption in SWITCHYARD. |
| Rendering removes/strengthens outcome, evidence, custody, or authority posture. | Analytical output can be misread as action or approval. | Fail closed and block handoff/adoption. |
| Empty supplied repair set is reported as `no admissible repair`. | Completeness is fabricated. | Fail VER-012; keep incomplete/unevaluated unless VER-015 proves exact neighborhood completion. |
| Capability performance is measured before correctness/custody qualification. | Bakeoff can select a fast wrong or unauthorized result. | Exclude the run and block selection. |
| Required platform/tool/command is unavailable. | Evidence basis is incomplete. | Mark failed/blocked; a waiver must satisfy Code Rigor and cannot strengthen the claim. |
| Open P1/P2 role finding or stale parent artifact exists. | Verification contract is not at fixed point. | Stop the stage/package until amended and rerun. |

## Coverage and Orphan Check

- [x] REQ-001 through REQ-043 have one or more named verification methods.
- [x] CR-001 through CR-014 have explicit methods and evidence expectations.
- [x] WP-001 through WP-011 and both external adopter gates have minimum levels,
  owners, blocked-state semantics, and retained evidence destinations.
- [x] Exactness, oracle independence, primary negative states, determinism,
  limits, cancellation, custody, authority, compatibility, packaging, and
  supply-chain families are covered.
- [x] SP-01 through SP-18 and PIT-01 through PIT-28 remain package-linked through
  VER-017 without inventing runtime queue behavior.
- [x] Verification is separated from Validation, consumer acceptance,
  operational authority, backend selection, and implementation authorization.

## Gate

This Verification Plan reaches fixed point when all eight roles report no open
P1/P2, every accepted requirement and Code Rigor constraint has a credible
method/evidence destination, oracle independence and bounded exhaustive scope
are explicit, future commands are separated from current results, and all gaps
have blocking dispositions. Passing originally opened `VALIDATION.md` only.
This later status amendment records WP-003 job-shop L2 Verification only. The
contract simulation and eight-role closeout are retained with EVID-VER-003.
The separate WP-003 Validation component is next; no user/adopter/domain,
safety, operational, objective, generator, scheduler, or authority result is
claimed.
