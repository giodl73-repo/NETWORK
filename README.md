# SWITCHYARD

SWITCHYARD is a planned, product-neutral system for testing whether requested
paths can use scarce resources at compatible times, explaining conflicts, and
proposing bounded schedule repairs after disruptions.

The repository is currently governance-only. It contains no solver, Rust crate,
operational timetable, airport slot allocator, or dispatch integration.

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

VTRACE `MISSION`, `CONOPS`, and `REQUIREMENTS` reached earlier fixed points. The
`SPECIFICATION_BASELINE` is reopened and blocked after research exposed missing
requirements for time-of-week service profiles, accessibility, topology and
transfer comparison, resilience, and multiobjective route value. `ARCHITECTURE`
remains unopened. No code is authorized until the upstream amendment is traced
and the left-side design and right-side verification/validation plans reach a
recorded pre-code review decision.

## Validation

For the governance-only foundation:

```powershell
git diff --check
rg -n "T[B]D|T[O]DO"
git ls-files
```

Rust validation commands will be selected in `docs/vtrace/CODE_RIGOR.md`, not
invented before package and solver decisions exist.

## License

MIT. See `LICENSE`.
