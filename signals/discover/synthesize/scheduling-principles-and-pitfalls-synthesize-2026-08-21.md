---
skill: discover-synthesize
topic: scheduling-principles-and-pitfalls
date: 2026-08-21
signal_count: 9
decision: PROCEED
confidence: 92
---

# Scheduling Principles and Pitfalls Synthesis

## Decision

PROCEED with a principles-and-pitfalls doctrine as a mandatory input to the
next Work Packages artifact. The evidence agrees that successful scheduling is
not “find the shortest route” or “maximize utilization.” It is the disciplined
management of promises over time-varying, shared capacity, with explicit policy,
truthful failure, bounded repair, and learning from actual outcomes.

This artifact does not open implementation, choose a solver, import a workflow
scheduler, or give SWITCHYARD operational authority.

## Signal Inventory

| Signal | Evidence | Most important finding | Weight |
|---|---|---|---|
| Major systems | `signals/discover/competitors/major-scheduling-systems-competitors-2026-08-21.md` | Mature systems combine multiple horizons, configurable rules, human inspection, scenario comparison, and recovery; SWITCHYARD's credible niche is a neutral analytical core. | High |
| Scheduling methods | `signals/discover/literature/scheduling-algorithm-and-proof-strategy-literature-2026-08-21.md` | Exact checking, decomposition, local repair, portfolios, and workload-specific evidence are complementary; no universal solver wins. | High |
| Service success | `signals/discover/literature/service-success-and-network-form-literature-2026-08-20.md` | Peak throughput, frequency, or utilization alone can worsen access, equity, transfer burden, and resilience. | High |
| Existing VTRACE baseline | Mission through Source Plan | Feasibility, comparison, repair, authority, custody, and service policy already have separate contracts and owners. | High |
| CRAFTWORKS implementation | `compiler-sdk/.../task-graph.ts`, `scheduler.ts`; `craftworks-sdk/src/schedule-daemon.ts`; tests and postmortems | DAG validation, bounded concurrency, snapshots, overlap policy, circuit breakers, audit, and failure propagation help; silent skips and creation-only gates fail in practice. | High for orchestration controls; not transport semantics |
| ICELINES pitfalls | `design/PITFALLS.md` | Institutional memory works when each pitfall has status, structural solution, and adversarial test; plausible output is not proof. | High for pitfall governance |
| BISECT pitfalls | `design/pitfalls/pitfalls-*.md` | Hard constraints must not compete with policy objectives; boundary units, partial failures, granularity, solver substitution, and compounding error need structural controls. | High for exactness and pipelines |
| ROUTE / GAUGE / TARMAC | Repo doctrine and ROUTE resilience research | Routes earn their place by a service promise; redundancy, topology, hubs, access, capacity, and authority are domain-owned and measurable. | High for network/service interpretation |
| STACK-AND-TRACK / SIGNALS / BAKER / MDPATH | Explicit principle and pitfall catalogs | Outcomes, guardrails, replay, provenance, visible exclusions, thin cores, exact vocabulary, customer tests, and structural ambiguity rejection are reusable system disciplines. | Medium-high |

The local portfolio evidence is implementation and process precedent, not an
external scientific source. Universal or historical scheduling claims remain
grounded in the cited literature and systems surveys. Local repo paths are
evidence pointers, not runtime dependencies or permission to copy data/code.

### Local evidence bonds

Inspected 2026-08-21. `Dirty / cited files clean` means the checkout contained
unrelated changes, but every path cited by this synthesis matched the recorded
HEAD. No conclusion depends on an uncommitted local edit.

| Repository | Inspected commit | Checkout posture |
|---|---|---|
| CRAFTWORKS | `5e3efef3091032786b99b37241a6e3eb3414a837` | Dirty / cited files clean |
| ICELINES | `fa0bebab3a33c5501f7cb78b242ea7cd260be499` | Dirty / cited file clean |
| BISECT | `7f35c4ebb974800a29f2881f73d0f031078da381` | Dirty / cited directory clean |
| ROUTE | `db3c9a86ef9347bd3c0325681a2068847cb01700` | Clean |
| GAUGE | `db738f0ae18f8f377762b36aa2ad5131258a91cf` | Clean |
| TARMAC | `ce73b47a08fe3f186e425798890a3de38ee2e4f7` | Clean |
| SIGNALS | `ea5f09070ea632c16bd4bfea8f03a1987d51aa46` | Clean |
| STACK-AND-TRACK | `ed9e0d871582dee95e197f751ee31bebcf922da0` | Clean |
| BAKER | `a57afadf68b1180e76a47f757dfe00090cbd12e0` | Clean |
| MDPATH | `a25c810299df7245ccb29e4e11b93dd44e7a36f7` | Clean |

### Portfolio principles/pitfalls scan

A case-insensitive scan of `TRACKER/repos` found 5,930 non-generated text files
containing `principle(s)` or `pitfall(s)`. Counts were dominated by broad
knowledge corpora (MAXIM, reference-site, LUCIA) and SIGNALS simulation
artifacts, so literal frequency was not treated as relevance.

Files explicitly named as principle/pitfall catalogs included:

- `ai-methodology/signals/PRINCIPLES.md` and
  `ai-methodology/stack-and-track/PRINCIPLES.md`;
- `applied-systems/icelines/design/PITFALLS.md` and
  `applied-systems/zones/docs/research/fairness-principles.md`;
- five BISECT catalogs covering algorithm, constitutional, data, pipeline, and
  research pitfalls;
- BAKER's `agent-platform-principles.md` and `agent-platform-pitfalls.md`;
- MDPATH/MDLOOM ambiguity and schema pitfall catalogs; and
- additional domain catalogs in HUNT, CERES, MAXIM, and other repos.

The synthesis selected catalogs only when their failure mechanism transferred
to scheduling: outcomes and guardrails, exact constraints, time/resource
boundaries, concurrency, partial failure, stale state, replay, ambiguity,
authority, or evidence closure. Domain content that merely used the words was
excluded. CRAFTWORKS was scanned separately because it is outside
`TRACKER/repos`.

## Agreement and Conflict Map

### Strong agreement

1. **Promise before machinery.** Service-success research, ROUTE, GAUGE,
   TARMAC, and STACK-AND-TRACK all begin with a measurable outcome rather than
   a route, asset, algorithm, or utilization target.
2. **Hard truth cannot be traded away.** Scheduling research, BISECT, and the
   VTRACE baseline separate admissibility/feasibility from policy objectives.
3. **Missing, skipped, stale, or partial is not success.** CRAFTWORKS
   postmortems, ICELINES, BISECT, BAKER, and SOURCE_PLAN independently expose
   silent omission as a dangerous failure class.
4. **Resilience requires slack and alternatives.** Transport literature,
   ROUTE, disruption roles, and portfolio planning principles reject a system
   tuned only to nominal average throughput.
5. **Learning must become structure.** ICELINES, BISECT, SIGNALS, CRAFTWORKS,
   and the SWITCHYARD bakeoff posture retain failures, fixtures, provenance,
   and revision history.

### Tensions to preserve rather than erase

| Tension | Resolution |
|---|---|
| Hub concentration improves coordinated transfers but creates transfer burden and correlated failure. | Compare hub, point-to-point, trunk-feeder, and flexible forms by time band and disruption scenario; select none universally. |
| High utilization appears efficient but consumes recovery margin. | Report productive use and resilience reserve separately; do not reward exhaustion of protected slack. |
| Parallelism shortens makespan but can overload scarce resources or hide partial failure. | Admit only resource-feasible concurrent work; bound it; inspect every result; retain an explicit queue/skip policy. |
| Local repair is fast but can export harm downstream. | Preserve immutable baseline and commitments, bound the neighborhood, recheck the whole affected closure, and show residual harms. |
| A single score is convenient but conceals policy and incomparable tradeoffs. | Keep hard constraints separate and expose a Pareto/lexicographic policy result with component values and owner. |
| A circuit breaker prevents repeated harm but can silently strand demand. | Make the open circuit, affected promises, backlog/disposition, reset authority, and alternatives visible. |

## Scheduling Doctrine

Each principle is stated as a rule, a pitfall it prevents, and proof expected
before the principle can be called implemented.

| ID | Principle | Prevents | Required proof |
|---|---|---|---|
| SP-01 | **Start with the promise.** Declare population/customer, origin-destination or task purpose, time band, arrival/service window, quality, owner, and horizon before choosing routes or resources. | Optimizing activity, mileage, departures, or machine use while the actual service fails. | A fixture where a higher-throughput plan loses because it breaks the declared promise. |
| SP-02 | **Feasibility precedes preference.** Hard and protected obligations are enforced, never converted into objective weights. Optimization ranks only feasible candidates. | A cheap or popular solution buying its way out of safety, headway, slot, access, or required-service constraints. | Candidate checker rejects a numerically attractive hard-constraint violation. |
| SP-03 | **A route is a resource-time path.** Every movement occupies typed resources over intervals, with separation, setup/turn, connection, and release semantics. | Treating a geographic line or dependency edge as an executable schedule. | Boundary and overlap fixtures across shared resource sequences. |
| SP-04 | **Capacity is a vector, not a scalar.** Capacity is resource-, direction-, time-, state-, and policy-specific and may couple vehicles, crews, platforms/gates, maintenance, energy, or downstream flow. | “Ten slots” or “four workers” appearing interchangeable across place, time, direction, and qualification. | Same nominal count produces different feasibility under different capacity bases. |
| SP-05 | **Calendars and horizons are model inputs.** Peak, midday, evening, overnight, weekday, weekend, holiday, seasonal, planning, and disrupted states remain distinct. | A Monday-rush-hour schedule masquerading as an all-week service plan. | Cross-time-band and calendar-boundary fixtures, including clock discontinuities where applicable. |
| SP-06 | **Evaluate the whole journey and network.** Access, egress, transfer, connection protection, downstream propagation, and last mile stay visible. | A locally excellent segment causing missed connections, impossible transfers, or downstream gridlock. | End-to-end and cascade fixtures, not only isolated link tests. |
| SP-07 | **Network form is a policy choice.** Hub, point-to-point, pulse, trunk-feeder, and flexible service are configurable alternatives, not embedded defaults. | Hub worship, point-to-point worship, or one topology winning by undocumented transfer assumptions. | Matched scenario comparison across forms, time bands, and demand/service purposes. |
| SP-08 | **Keep tradeoffs plural and owned.** Cost, delay, access, coverage, equity, directness, transfers, robustness, and other objectives retain units, direction, policy owner, and component values. | An opaque weighted score laundering political or operational policy into “the algorithm.” | Dominance/lexicographic tests plus a no-hidden-scalarization inspection. |
| SP-09 | **Protect slack and redundancy.** Recovery margin, alternate paths, spare capacity, and connection buffers are explicit assets, not automatically waste. | Nominal efficiency producing brittle saturation and cascading failure. | N-1/capacity-loss scenarios compare nominal gain with recovery loss. |
| SP-10 | **Repair is bounded conservation.** A disruption starts from an immutable accepted baseline, names preserved commitments and prohibited relaxations, and returns bounded shift/reroute/reassignment/cancellation deltas. | Silent global rescheduling, preference erosion, or a “repair” unrelated to the accepted plan. | Delta, bound, preserved-commitment, and residual-harm checks followed by full affected-scope revalidation. |
| SP-11 | **Every negative state has meaning.** Infeasible, invalid, incomplete, stale, unsupported, unavailable, denied, internal failure, and no admissible repair remain distinct. | Missing data becoming zero, capacity skip becoming success, or backend failure becoming infeasibility. | One retained negative fixture for every public outcome class. |
| SP-12 | **State is revision-bonded and replayable.** Inputs, policies, calendars, disruptions, capability/configuration, custody, and result share an immutable basis. | TOCTOU, stale projections, irreproducible answers, and repairs against a state that never existed. | Mutation/staleness rejection and deterministic replay from a frozen basis. |
| SP-13 | **Concurrency is capacity allocation.** Parallel work requires explicit resource admission, deterministic tie order, bounded WIP, and visible queue/skip/preemption/fairness policy. | Head-of-line blocking, starvation, retry storms, oversubscription, and silent loss at a global cap. | Saturation, tie, aging/fairness, overlap, backlog, and partial-failure fixtures. |
| SP-14 | **Failure containment is directional.** A failed activity blocks true dependents, not unrelated work; downstream effects and partial success are reported explicitly. | All-or-nothing blast radius or, conversely, silently continuing invalid dependents. | Diamond/fan-out failure fixtures with independent branch survival and complete error collection. |
| SP-15 | **Check independently and deterministically.** Generated candidates are checked by a smaller trusted contract with exact arithmetic and total ordering. | Solver/provider confidence, nondeterministic ties, overflow, or a plausible invalid schedule. | Permutation, replay, overflow, boundary, negative, and independent-checker tests. |
| SP-16 | **Use a capability portfolio, not solver faith.** Methods enter through a common contract and frozen workload corpus; substitution cannot erase a modeling/decomposition bottleneck. | Benchmark theater, solver lock-in, and “try another engine” masking a bad model. | Correctness-gated bakeoff by workload stratum with resource/environment receipts. |
| SP-17 | **Explain for action without claiming authority.** Show conflicts, bottlenecks, tradeoffs, withheld facts, and repair deltas; an authorized external actor accepts/rejects/revises. | A score nobody trusts or an analytical candidate being mistaken for an allocation, dispatch, or safety approval. | Claim-removal/strengthening tests and explicit handoff provenance. |
| SP-18 | **Learn from operation without rewriting history.** Predicted versus realized outcomes, misses, incidents, and pitfall status update future scenarios and priorities. | Repeating failures, celebrating shipment as service gain, or deleting embarrassing negative evidence. | Versioned evidence update and pitfall-link requirement at work-package closure. |

## Pitfall Register and Structural Countermeasures

Statuses mean: `identified` has evidence but no implemented control;
`controlled-by-contract` is already prohibited or required in the VTRACE
baseline; `future-proof` requires executable evidence before closure. No entry
is called solved until a structural control and retained test both exist.

| ID | Pitfall | Evidence pattern | SWITCHYARD countermeasure | Current status |
|---|---|---|---|---|
| PIT-01 | Optimize the visible proxy | Throughput/utilization can rise while access or reliability falls. | SP-01, SP-05, SP-06, SP-08; service-policy-owned outcome vector. | controlled-by-contract |
| PIT-02 | Hide a hard rule in weights | BISECT shows policy objectives must not compete with constitutional enforcement. | SP-02; independent exact candidate checker. | controlled-by-contract |
| PIT-03 | Average away a harmed cohort or tail | Service research and STACK-AND-TRACK reject aggregate wins that conceal unacceptable regressions. | Cohort/scenario/tail guardrails and explicit residual harm. | controlled-by-contract |
| PIT-04 | Peak-only truth | Daytime/rush-hour analysis misses night, weekend, shift, healthcare, and accessibility needs. | Revisioned temporal profiles and cross-profile fixtures. | controlled-by-contract |
| PIT-05 | Geography equals schedulability | A route line or graph reachability ignores resource occupation, separation, connections, and calendars. | SP-03/04; exact resource-time semantics. | controlled-by-contract |
| PIT-06 | Local optimum, network failure | A link improvement causes missed connections or pushes congestion downstream. | SP-06 and affected-closure revalidation. | controlled-by-contract |
| PIT-07 | Topology dogma | Hub or direct service is selected without time-, transfer-, access-, and disruption-sensitive comparison. | SP-07 matched topology scenarios. | controlled-by-contract |
| PIT-08 | Saturate the system | Near-100% use removes recovery margin and amplifies small delays. | SP-09; report reserve separately and never score protected slack as waste. | controlled-by-contract |
| PIT-09 | Static capacity fiction | Declared availability is reused across direction, time, weather, qualification, or degraded state. | SP-04/05 with revision bonds and disruption basis. | controlled-by-contract |
| PIT-10 | Silent relaxation | Infeasibility disappears because a hard/protected obligation is dropped. | No implicit relaxation; named authorized repair deltas only. | controlled-by-contract |
| PIT-11 | Missing becomes zero/satisfied | ICELINES partial fetch and CRAFTWORKS silent-skip incidents produce plausible partial outputs. | SP-11; completeness ledger and fail-loud mandatory evidence. | controlled-by-contract |
| PIT-12 | Stale-state scheduling | CRAFTWORKS found stale branch/projection paths; schedule state changes between check and use. | SP-12; immutable snapshot, revision conflict, revalidation before handoff. | controlled-by-contract |
| PIT-13 | Ambiguous identity or unit | ICELINES name collisions, BISECT identifiers/units, and MDPATH selectors show silent boundary ambiguity. | Typed identities/quantities, explicit conversions, ambiguity rejection. | future-proof |
| PIT-14 | Nondeterministic ties | Equal candidates reorder by map iteration, backend, or platform. | Exact total ordering with stable final identity tie-break. | controlled-by-contract |
| PIT-15 | Batch barriers waste capacity | CRAFTWORKS's simple scheduler deliberately yields dependency-ready batches; that shape can hold fast work behind a slow peer if generalized. | Event-driven admission after completions; batch mode only when its barrier is explicit and measured. | identified |
| PIT-16 | Global concurrency cap masquerades as policy | CRAFTWORKS explicitly skips a firing at its cap; transport demand may instead require queue, priority, diversion, or refusal. | SP-13 requires an owner-selected disposition and visible affected promises. | identified |
| PIT-17 | Starvation and priority inversion | Deterministic FIFO alone can indefinitely delay protected or low-frequency work under recurring load. | Declared fairness/aging/reservation policy at adapter edge; starvation fixtures. | future-proof |
| PIT-18 | Retry/overlap storm | Recurring triggers and failures can duplicate work or consume the same capacity repeatedly. | Idempotency, overlap policy, bounded retry/backoff, circuit state, and visible backlog. | future-proof |
| PIT-19 | Circuit breaker hides stranded work | Stopping repeated failure protects the system but does not fulfill or dispose of demand. | Report affected promises, reset authority, alternatives, and no silent catch-up assumption. | future-proof |
| PIT-20 | Failure propagation too broad or too narrow | DAG failure must skip actual dependents while preserving independent branches and inspecting all partial results. | SP-14 directional propagation with complete error collection. | future-proof |
| PIT-21 | Creation-time safety gate | CRAFTWORKS branch management was bypassed by manually created waves. | Recheck invariants at execution/admission and handoff, independent of provenance. | controlled-by-contract |
| PIT-22 | Mandatory step hidden behind fallback | CRAFTWORKS mandatory reviewers resolved to an empty list and silently vanished. | Mandatory rules explicit in accepted input; unresolved requirement is invalid, never an empty success. | controlled-by-contract |
| PIT-23 | Description mistaken for executable artifact | CRAFTWORKS planning produced prose about waves rather than runnable waves. | Work-package exit requires the specified artifact/evidence, not narrative completion. | identified |
| PIT-24 | Partial success silently filtered | BISECT showed parallel errors disappearing when only successful items were collected. | Collect `Result` completely; fail or publish an explicit partial/incomplete result according to contract. | future-proof |
| PIT-25 | Solver substitution masks model failure | BISECT found decomposition/witness structure, not solver brand, dominated exact search. | Instrument decomposition, checker, and model size; bake off identical frozen inputs. | controlled-by-contract |
| PIT-26 | Overfit the showcase | ICELINES schedule overfitting and BAKER demo warnings show one attractive fixture is weak proof. | Positive, negative, boundary, perturbation, metamorphic, consumer, and customer/operator scenarios. | future-proof |
| PIT-27 | Feasible becomes authorized | Analytical output is mistaken for a path allocation, airport slot, dispatch, safety, or regulatory decision. | SP-17; adapter/authority boundary and separate decision provenance. | controlled-by-contract |
| PIT-28 | Pitfall list becomes folklore | Advice without owner, status, structural solution, and test decays or is declared solved socially. | Persistent register; closure needs control + retained evidence; superseded entries remain. | identified |

## Avoidance System

The pitfall register is useful only if it changes delivery. Each future Work
Package must therefore contain:

1. principle IDs it implements or preserves;
2. pitfall IDs it could introduce or closes;
3. explicit admission, execution, failure, recovery, and handoff states;
4. one positive, negative, boundary, stale/revision, and deterministic replay
   fixture appropriate to its scope;
5. a capacity/WIP/resource bound and behavior at saturation;
6. a statement of what is queued, skipped, retried, repaired, cancelled, or
   escalated, by whose policy;
7. independent result checking and complete partial-failure accounting;
8. authority, custody, and claim limits; and
9. an exit rule that cannot be satisfied by documentation about an absent
   executable artifact once implementation is authorized.

Pitfall closure states are:

```text
identified -> contract assigned -> structural control implemented
           -> adversarial evidence retained -> independently validated -> solved
```

`mitigated` is allowed when the control remains procedural. `superseded` keeps
history and maps the old vocabulary to the current architecture. Reopening is
mandatory when an incident, new consumer, new backend, new source class, or new
time/capacity semantic invalidates the old proof.

## Cross-signal Insights

1. **Scheduling quality is promise preservation under contention.** Transport
   research supplies the promise; workflow schedulers expose contention and
   failure mechanics; neither view alone is sufficient.
2. **Slack is an option, not waste.** It supports incident absorption,
   replacement capacity, alternative routing, and learning; a system that
   optimizes it away may be efficient only in the scenario it assumed.
3. **Negative outcomes are product outputs.** Infeasible, incomplete, stale,
   denied, skipped, and circuit-open states tell an operator what cannot safely
   proceed and why.
4. **The most reusable portfolio asset is the control pattern, not the domain
   model.** SWITCHYARD should borrow typed states, exact boundaries, pitfall
   registers, replay, and tests—not CRAFTWORKS tasks, BISECT districts, or
   ICELINES players.
5. **Avoidance must be executable.** “Be careful” loses to structural
   admission checks, immutable snapshots, bounded state machines, independent
   checkers, and adversarial fixtures.

## Recommendation and Gaps

Answer: **PROCEED**. Confidence: **92/100**.

Use SP-01 through SP-18 and PIT-01 through PIT-28 as required planning inputs,
not as new implementation scope. The next Work Packages artifact should map its
packages to these IDs and either supply a proof destination or explicitly state
why an item is not applicable.

The case for proceeding is the strong independent agreement across commercial
systems, research, transport repos, exact-analysis repos, and real orchestration
postmortems. The case for pausing is that adopter-owned rail and aviation
fixtures do not yet exist. The case for pivoting would arise only if GAUGE and
TARMAC cannot express their first scenarios without moving domain policy into
the core.

Signal gaps that could materially change details, not the doctrine:

- a consumer-owned GAUGE pitfall pass over cyclic paths, junction/platform
  capacity, headways, and protected connections;
- a TARMAC pitfall pass over declared capacity, slot series, historic/new-entry
  policy, gates/runways, curfews, and disruption recovery; and
- one additional operational/workflow repo with explicit backlog, fairness,
  deadline, and starvation behavior under saturation.
