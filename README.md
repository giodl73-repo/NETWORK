# SWITCHYARD

SWITCHYARD is a product-neutral system for testing whether requested
paths can use scarce resources at compatible times, explaining conflicts, and
proposing bounded schedule repairs after disruptions.

Its destination is a working Rust scheduling engine with an experimental
scenario harness and consumer-owned adapters. The repository now contains
exact neutral scheduling records, deterministic structural admission, and a
bounded checker for one complete caller-supplied candidate. It still contains
no candidate generator, solver, operational timetable, airport slot allocator,
adapter, or dispatch integration.

“Principles first” is a sequencing rule, not the final product. We are studying
successful scheduling systems and settling the meaning of capacity, service,
feasibility, disruption, tradeoffs, and explanation before those decisions
become expensive code and APIs. Once the pre-code review gate passes, those
contracts will drive the Rust implementation.

## Product boundary

| Owner | Responsibility |
|---|---|
| SWITCHYARD | Time/resource requests, feasibility, conflict explanations, bounded repair alternatives, and deterministic scenario replay. |
| RLINE | Reusable graph, statistics, math, and optimization kernels after a demonstrated shared edge. |
| GAUGE | Rail timetable, infrastructure, service, standards, and authority semantics. |
| TARMAC | Aviation capacity, airport, airline, slot-policy, standards, and authority semantics. |
| VTRACE / ROLES | Engineering process and review evidence; never SWITCHYARD product commands or schedule concepts. |

GAUGE and TARMAC are the first intended adopters. If only one domain proves the
model, the capability should remain in that domain rather than forcing a shared
infrastructure repo.

## First scenarios

- a cyclic rail timetable with blocks, junctions, platforms, separation, and
  protected connections;
- a seasonal airport plan evaluated against declared capacity through an
  aviation-owned adapter;
- a capacity-reduction disruption that returns bounded shift, reroute,
  reassignment, or cancellation alternatives;
- a small job-shop control fixture that checks the core is not secretly
  transport-specific.

## Status

VTRACE `MISSION`, `CONOPS`, `REQUIREMENTS`, and `SPECIFICATION_BASELINE` now have settled service-success amendments
covering time-of-week profiles, accessibility, topology and transfer comparison,
resilience, multiobjective route value, actors, revisioned inputs, workflows,
negative paths, authority handoffs, 43 testable requirements, and 31 controlled
target specifications. All five service-success gaps are closed at the semantic
baseline. A major-systems survey now covers representative rail, transit,
airline, airport-resource, and network-flow platforms plus the Patrick
Winston/Ascent history and converted their lessons into eight Architecture
entry conditions. `ARCHITECTURE` now allocates all 31 target specifications
across neutral, adapter, evaluation-capability, evidence, custody, harness, and
authority boundaries and has reached an eight-role fixed point. `INTERFACES` is
now settled as twelve encoding-neutral semantic surfaces covering all 31 target
specifications, including solver isolation, evidence qualification, repair,
replay, service profiles, adapter loss detection, custody, and compatibility.
A nineteen-source scheduling-method review then grounded `DESIGN`, which now
selects exact scenario-local scheduling semantics, a deterministic independent
candidate checker, explicit multiobjective comparison, immutable bounded repair,
and an evidence-first capability bakeoff without selecting a solver product.
`CODE_RIGOR` is now settled: Rust 2024/MSRV 1.85.0, exact checked arithmetic,
deterministic ordering, one initial library package, dependency/unsafe policy,
and L0/L1/L2 validation are fixed. A portfolio audit also
defines how exact graph/math/optimization kernels can graduate into RLINE after
real consumer evidence. The reopened `IMPLEMENTATION_PLAN` is now amended and
deep-revalidated: it aligns with Product Plan ordering, separates SWITCHYARD,
GAUGE, TARMAC, and TRACKER ownership, maps the full accepted baseline, chooses no
solver through the experimental harness, and gates later bakeoff/generation/
proof claims explicitly. `SOURCE_PLAN` is now settled with deny-by-default,
first-slice synthetic/public-
redistributable-only custody, owner-local adopter fixtures, declared rather than
authenticated authorization, minimized capability views, and explicit
derivation/projection/retention/incident gates. A cross-repository scheduling-
doctrine synthesis adds eighteen
principles and twenty-eight named pitfalls with structural countermeasures,
retained-proof closure rules, and explicit separation between CRAFTWORKS-style
workflow controls and transport capacity semantics. `WORK_PACKAGES` settles
the doctrine mapping across eleven blocked packages and separate adopter gates,
including saturation/deadline/starvation fixtures that test supplied schedules
without creating a runtime dispatcher or generator. `VERIFICATION` now defines
seventeen proof families, a separately implemented bounded checker oracle,
future locked MSRV/stable Windows/Linux lanes, retained adversarial evidence,
and hard stop rules without pretending greenfield tests ran. `VALIDATION` now
defines twelve actor/adopter scenarios, twelve non-compensating acceptance
rules, independent GAUGE/TARMAC lanes, explicit shared-core pivot choices, and
research/authority boundaries without preclaiming user evidence. `TRACE` now
provides 43 exact requirement rows, bidirectional package/proof/acceptance
coverage, complete controlled-deferral and doctrine destinations, and strict
status/evidence inheritance rules. `REVIEW` passed WP-001 and subsequently
authorized the bounded WP-002 Candidate Truth entry. WP-001 is implemented and
passes L1 on pinned
MSRV/current-stable Windows and Linux lanes: the dependency-free
`switchyard-core` package admits one complete finite exact basis or rejects it
structurally. WP-002 now implements exact candidate checking for six authorized
hard families and passes core L2: the independent bounded oracle, deterministic
property and 100,000-case fuzz-style campaigns, semantic mutation gate, and
pinned Windows/Linux lanes are retained as EVID-VER-002. A
feasible candidate is analytical evidence for only the supplied candidate and
is not model feasibility, usefulness, adoption, approval, safety, or
operational authority. Every solver, adapter, adopter, operational, RLINE,
publication, and TRACKER action remains blocked.

## Validation

For the current WP-001/WP-002 library surface:

```powershell
rustup run 1.85.0 cargo fmt --all --check
rustup run 1.85.0 cargo check --locked --all-targets --all-features
rustup run 1.85.0 cargo clippy --locked --all-targets --all-features -- -D warnings
rustup run 1.85.0 cargo test --locked --all-targets --all-features
rustup run 1.85.0 cargo package --locked
cargo deny check
cargo audit
git diff --check
rg -n "T[B]D|T[O]DO"
```

CI repeats the Cargo checks on exact Rust 1.85.0 and 1.95.0 on Windows and
Ubuntu. No solver has been selected.

## License

MIT. See `LICENSE`.
