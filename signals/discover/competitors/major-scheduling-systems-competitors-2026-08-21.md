---
skill: discover-competitors
topic: major-scheduling-systems
item: SWITCHYARD
date: 2026-08-21
skill_version: 1
input: private SWITCHYARD repository, amended VTRACE baseline, and public primary vendor/operator/authority sources
---

# Major Scheduling Systems Landscape

## Executive Decision

SWITCHYARD should not compete as another end-to-end railway, transit, airline,
airport, crew, or operations-control suite. Mature systems already own those
vertical workflows and their switching costs are enormous. The viable position
is a smaller, embeddable analytical core: revision-bonded feasibility,
explanation, bounded repair, comparison, and truthful negative outcomes, with
domain policy and operational authority retained by adapters and operators.

This survey covers eight representative commercial systems plus public
coordination systems, standards, and simulation tools. It is based on public
product claims; it does not infer proprietary algorithms, performance, safety,
or customer outcomes that the sources do not disclose.

## 1. The Primary Competitor: None / Status Quo

Threat: **HIGH**.

The real alternative is not a new vendor. It is the existing combination of
spreadsheets, graphical timetable editors, local databases, custom scripts,
legacy optimization modules, specialist judgment, standards-message tools, and
manual authorization. Teams stay because:

- their domain rules, labor agreements, infrastructure data, calendars, and
  operational exceptions have accumulated over decades;
- replacement requires data migration, validation, training, integration, and
  institutional trust, not merely a better solver;
- authorized planners understand where the legacy system is wrong, while a new
  opaque optimizer has no earned operational credibility;
- incumbents span planning, scheduling, resources, publication, control-room
  workflows, and reporting, so replacing one module can break the production
  chain;
- a manual workaround is slow but locally accountable and does not create a new
  certification, procurement, cybersecurity, or support dependency.

Ascent's airport material still contrasts advanced allocation with status
boards, handwritten notes, spreadsheets, and simple PC tools, showing that
inertia persists even in operationally complex environments
([Ascent SmartAirport Operations](https://www.ascent.com/pdf/operations-center-sap.pdf)).

## Historical Thread

- In the 1950s and 1960s, American Airlines and IBM built SABRE as a centralized
  real-time reservations and inventory system. It was foundational computing
  infrastructure, but not itself the modern schedule-feasibility product we are
  designing ([IBM history](https://www.ibm.com/history/sabre)).
- American later brought computerized flight planning, weight-and-balance, and
  crew scheduling into its Flight Operating System and centralized operational
  control in the early 1980s
  ([American Airlines IOC history](https://news.aa.com/centennial/our-stories/from-airmail-to-ioc/default.aspx)).
- Patrick Winston co-founded and chaired Ascent Technology, which his MIT vitae
  describes as solving complex resource-planning, scheduling, allocation, and
  situation-assessment problems
  ([Winston vitae](https://people.csail.mit.edu/phw/vitae.html)). Ascent says it
  began in 1986 and now offers airport, airline, and workforce planning,
  allocation, and recovery products
  ([Ascent products](https://www.ascent.com/products.html)). The user's 1997
  recollection most likely refers to this commercialization path; that is an
  evidence-backed inference, not a verified transcript of the conversation.
- SMA says Viriato was first presented in 1996 and evolved from strategic rail
  timetable design into the daily timetable process
  ([SMA history](https://sma-partner.com/storage/app/media/Dokumente/Gesch%C3%A4ftsberichte/AR-2010_en.pdf)).
- The modern market has converged on integrated suites, scenario comparison,
  domain-configurable rules, optimization, simulation, collaborative planning,
  and day-of-operation recovery rather than one monolithic notion of “AI.”

## 2. The Whitespace

Among the public positioning surveyed, no system visibly owns this complete
combination:

1. a product-neutral time/resource evaluation contract demonstrated across
   independent rail, aviation, and non-transport controls;
2. immutable revision bonds for every applicable input, policy, service profile,
   disruption, configuration, and result;
3. proof-strength outcome semantics that distinguish infeasible, invalid,
   incomplete, failed, stale, and no-admissible-repair states;
4. bounded repair and candidate comparison without silently relaxing hard or
   protected obligations;
5. provenance, authorization, and restricted-output custody as part of the
   analytical result;
6. an explicit boundary that refuses allocation, dispatch, safety,
   certification, regulatory, and universal-policy authority.

This is narrow whitespace. It is not a claim that the incumbents lack internal
audit, explanation, APIs, or modularity; public evidence is insufficient to make
that claim. SWITCHYARD's opportunity is a stable analytical protocol and Rust
component behind GAUGE/TARMAC adapters, not a replacement UI or control center.

## 3. Fifteen-plus Findings

1. **Integrated production chains are table stakes.** HASTUS spans planning,
   vehicle and crew scheduling, operations, on-demand transport, customer
   information, and integration
   ([GIRO](https://www.giro.ca/en-ca/our-solutions/hastus-software/)).
2. **Rail planning spans multiple horizons.** Viriato covers very-long-term,
   strategic, capacity, daily, and short-term operational planning
   ([SMA Viriato](https://sma-partner.com/storage/app/media/Dokumente/Brosch%C3%BCren/Viriato_E_240918.pdf)).
3. **Calendar validity is a domain object, not a date filter.** Viriato models
   weekend variations, holidays, per-train operating patterns, and day-specific
   timetables
   ([SMA calendar model](https://sma-partner.com/storage/app/media/Dokumente/Brosch%C3%BCren/Viriato_E_240122.pdf)).
4. **Infrastructure and operational detail vary by planning horizon.** RailSys
   covers route concepts through ad-hoc timetables, digital infrastructure,
   construction sites, access planning, capacity, simulation, and disposition
   ([RMCon RailSys](https://rmcon-int.de/en/railsys-suite-en/)).
5. **Microscopic simulation is separate evidence.** OpenTrack simulates train
   motion under timetable, block, signal, stochastic-delay, and rolling-stock
   dynamics and exchanges railML with planning tools
   ([OpenTrack](https://www.opentrack.it/opentrack_i/opentrack_i.html)).
6. **Visual human inspection remains central.** Viriato, RailSys, OpenTrack, and
   Trapeze expose graphical timetables, time-distance diagrams, occupancy, and
   conflict views; successful tooling augments planners rather than returning
   only a score
   ([Trapeze rail planning](https://trapezegroup.ae/rail/planning-scheduling/)).
7. **Transit success is explicitly multiobjective.** HASTUS evaluates crowding,
   coverage, accessibility, costs, vehicles, ridership, equity, time of day,
   headways, and connections
   ([HASTUS planning](https://www.giro.ca/en-ca/our-solutions/hastus-software/hastus-for-planners/)).
8. **Vehicle, crew, maintenance, energy, and service schedules are coupled.**
   HASTUS and IVU integrate timetable, rolling stock/vehicles, duties, personnel,
   maintenance or charging, dispatch, and operations
   ([HASTUS scheduling](https://www.giro.ca/en-us/our-solutions/hastus-software/hastus-for-schedulers/),
   [IVU suite](https://www.ivu.com/en/solutions)).
9. **Cloud collaboration and fast scenario iteration are competitive
   expectations.** Optibus positions a cloud-native platform with shared
   schedules, multiple scenarios, planning, crew/vehicle optimization, and
   real-time operations
   ([Optibus](https://optibus.com/product/?new_lang=en)).
10. **Configurable domain rules are essential.** Optibus treats labor rules as
    hard constraints; HASTUS and IVU emphasize configurable business rules and
    parameters rather than a universal model
    ([Optibus scheduling](https://optibus.com/product/scheduling/?new_lang=en),
    [IVU.plan](https://www.ivu.com/en/neo/ivuplan-essentials)).
11. **Airline planning is commercially and operationally coupled.** Lufthansa
    Systems separates network profitability, hub design, fleet assignment,
    schedule legality, rotation optimization, codeshare, and airport-slot
    handling in the NetLine family
    ([NetLine portfolio](https://www.lhsystems.com/solutions/network-planning-scheduling)).
12. **Day-of-operation recovery is a distinct product.** CAE Operations Control
    links fleet visibility, schedule/aircraft recovery, financial impact,
    passengers, and crew; it is not merely the strategic schedule optimizer
    ([CAE Operations Control](https://www.cae.com/civil-aviation/aviation-software/flight-operations-solutions/operations-control)).
13. **Airport resource allocation is a close conceptual precedent.** Ascent
    manages gates, stands, counters, belts, lounges, schedules, workforce, and
    real-time recovery and allows user-defined business rules and success
    criteria
    ([Ascent products](https://www.ascent.com/products.html),
    [Ascent training](https://www.ascent.com/services-training.html)).
14. **Allocation policy is institutionally separate from analysis.** The IATA
    Worldwide Airport Slot Guidelines define independent coordination,
    transparency, seasonality, capacity declaration, monitoring, and allocation
    principles
    ([IATA WASG](https://www.iata.org/en/programs/ops-infra/slots/slot-guidelines/)).
15. **Network flow management is multi-phase and collaborative.** EUROCONTROL
    separates strategic, pre-tactical, tactical, and post-operational activity,
    continuously balances demand and capacity, and uses collaborative decision
    making
    ([EUROCONTROL Network Operations](https://www.eurocontrol.int/network-operations)).
16. **The United States is replacing legacy flow-management infrastructure, not
    discarding the operating concept.** FAA FMDS is intended to replace aging
    TFMS while retaining NAS-wide strategic/tactical demand-capacity balancing
    and collaborative data exchange
    ([FAA FMDS](https://www.faa.gov/air_traffic/technology/fmds)).
17. **Interoperability is part of the product boundary.** railML supplies
    infrastructure, timetable, and rolling-stock interchange, while mature
    aviation and transit systems integrate standards messages and downstream
    systems; a new core cannot assume it owns source semantics
    ([railML product sheet](https://documents.railml.org/marketing/railml_produktblatt_en_www.pdf)).
18. **The strongest incumbents combine optimization with institutional
    workflow.** Their advantage is accumulated data, domain configuration,
    visualization, integration, and operator trust—not a single algorithm.
    SWITCHYARD must therefore win as a composable evidence contract, not claim a
    universally better schedule.

## 4. Table Stakes for SWITCHYARD

- explicit planning horizon and calendar-validity semantics;
- scenario branching, immutable baselines, change sets, and audit history;
- hard/soft/protected/unknown/applicable distinctions that never collapse;
- capacity, path, connection, and coupled-resource preservation through adapters;
- solver isolation with truthful incomplete and failure outcomes;
- visualizable conflicts, tradeoffs, and candidate differences even if the UI is
  consumer-owned;
- nominal, disrupted, recovery, and post-operational evidence separation;
- configurable operator policy without a universal topology or value score;
- standards-aware adapter boundaries and loss-detecting round trips;
- workload and benchmark evidence across strategic, tactical, and recovery
  scenarios before performance claims;
- provenance, authorization, redaction, and synthetic-data labeling;
- explicit human/authority handoffs and no operational actuation.

## 5. Competitive Matrix

| System | Primary domain and scope | Feature overlap | Positioning | Overall threat | What it teaches SWITCHYARD |
|---|---|---|---|---|---|
| SMA Viriato | Rail timetable planning from strategic concepts to daily plans, capacity, works, rostering, conflicts, calendars, and robustness. | HIGH | complementary incumbent and direct alternative to building a rail planner | HIGH | Preserve horizon, calendar, timetable, and graphical-conflict semantics; integrate through GAUGE rather than replace it. |
| RMCon RailSys | End-to-end rail infrastructure, timetable, capacity, simulation, access, works, rolling stock, and disposition suite. | HIGH | complementary incumbent and direct rail-suite threat | HIGH | Separate technical infrastructure truth, operational planning, simulation evidence, and day-of-ops disposition. |
| Trapeze Rail/Transit | Rail simulation/timetabling plus transit planning, scheduling, demand response, and operations. | HIGH | direct suite threat; possible adapter/integration context | HIGH | A generic core must preserve domain rules, connections, robustness, and workforce/resource boundaries without copying the suite. |
| GIRO HASTUS | Transit and passenger rail network design, accessibility/equity, vehicle/crew/resource optimization, on-demand, and operations. | HIGH | direct transit-planning threat and validation reference | HIGH | Service success, resource schedules, labor quality, accessibility, and operations are coupled but separately owned. |
| Optibus | Cloud transit planning, vehicle/crew scheduling, EVs, operations, passenger information, and collaboration. | MEDIUM | direct modern transit threat | HIGH | Fast scenario iteration, collaboration, configuration, standards exchange, and usability are expected around the analytical engine. |
| Lufthansa Systems NetLine | Airline network/hub/fleet/schedule/rotation/codeshare/slot planning and operations control. | MEDIUM | direct aviation-planning threat and TARMAC context | HIGH | Commercial demand/profit models, operational legality, capacity, slots, rotations, and recovery are distinct responsibility zones. |
| CAE Flightscape | Airline operations control, movement, crew, flight, and disruption recovery. | MEDIUM | direct recovery threat; downstream operational context | HIGH | Recovery requires synchronized operational state, cross-functional costs, audit, and authority; SWITCHYARD should return candidates, not run the OCC. |
| Ascent SmartAirport/WorkZone | Cross-resource airport, airline, workforce planning, allocation, day-of-ops management, and recovery. | HIGH | closest conceptual direct threat and historical precedent | HIGH | Domain-configurable resource allocation can be commercialized across contexts, but SWITCHYARD must differentiate on neutral contracts, traceability, custody, and adapter ownership. |

### Context systems, not direct competitors

- EUROCONTROL Network Manager/NEST and FAA TFMS/Future FMDS are authoritative
  network-flow ecosystems and boundary references, not packages SWITCHYARD may
  replace.
- IATA WASG is policy/standards authority; allocation semantics remain TARMAC and
  coordinator-owned.
- OpenTrack is high-fidelity railway simulation evidence and a likely
  complementary validation tool, not the neutral schedule contract.
- railML, GTFS/GTFS-RT, NeTEx/SIRI, IATA SSIM/WASG messages, and authority APIs
  belong in a source-controlled adapter map; exact adoption requires later
  primary-source and license review.

## 6. Risk Mode: The Cost of Building the Wrong Thing

| Wrong build | Likely cost |
|---|---|
| Another full vertical suite | Years spent reproducing calendars, editors, resources, standards, labor rules, publication, and operations before matching incumbent trust. |
| A solver-shaped API | Locks public semantics to one algorithm and misreports limits or failures as scheduling truth. |
| One “successful route” score | Silently trades coverage, equity, connections, obligations, recovery slack, or authority for whatever was easiest to measure. |
| One planning horizon | Makes strategic concepts, published schedules, day-specific operations, and recovery overwrite one another. |
| Domain standards in the neutral core | Couples SWITCHYARD to rail/aviation policy revisions and breaks the job-shop neutrality proof. |
| No visualizable evidence contract | Forces planners to trust a score they cannot inspect and makes incumbent graphical workflows impossible to integrate. |
| Real-time actuation too early | Creates operational, safety, cybersecurity, availability, and authority obligations before analytical correctness is established. |
| Benchmarking only toy instances | Produces misleading performance and optimality claims that collapse on national timetables, coupled resources, or disruption portfolios. |

## 7. Amendments

1. **Change:** Architecture must explicitly partition strategic, capacity,
   timetable-production, day-specific, disrupted, and post-operational horizons.
   **Output change:** the Architecture artifact will contain a horizon/state
   responsibility map rather than one undifferentiated evaluator.
2. **Change:** Architecture and Interfaces must define core/adapter/suite and
   standards/source boundaries, including visualization-ready evidence and
   loss-detecting round trips. **Output change:** the repository will gain an
   owned responsibility map and later a standards/interface registry, not
   embedded rail/aviation messages.
3. **Change:** Verification and Validation planning must include representative
   scale and workflow scenarios: Swiss-style cyclic/timed hubs with calendar
   variants, rail works/disruption, transit night/weekend and flexible feeders,
   seasonal airport capacity, coupled recovery resources, and negative/incomplete
   outcomes. **Output change:** performance and correctness claims will be tied
   to a workload/evidence matrix instead of a toy benchmark.

## Recommendation

**PROCEED to one Architecture deliverable with conditions.** The survey does not
expose another missing Mission-level product need: the amended 43 requirements
and 31 specs already cover applicability, horizons via profiles and controlled
unknowns, comparison, resilience, custody, authority, and adapter ownership.
It does expose architecture obligations that must be resolved before Interfaces
or solver selection. Architecture should remain a boundary-allocation exercise,
not an implementation or vendor-replacement plan.
