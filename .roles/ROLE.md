# PYLON — Role Index

Four tiers of review roles. Read this before opening any role file. Reviews of
corpus entries, gap findings, design proposals, tier/SLA definitions, and VTRACE
deliverables run against these files and record dispositions
(`pass` / `finding` / `defer`).

---

## Parliament roles (7 voices)

Adversarial expert voices. They plant incompatible stakes; the argument record is
the output, not consensus. No voice is skipped. A good corridor survives all
seven; a weak one collapses under one or two, and the collapse is the finding.

| File | Voice | Primary tension |
|---|---|---|
| `parliament/grid-planner.md` | Grid Planner (FERC/national) | System-scale transfer + public interest vs. local framing |
| `parliament/transmission-engineer.md` | Transmission Engineer | Buildability + power-flow realism vs. paper redundancy |
| `parliament/reliability-engineer.md` | Reliability Engineer (NERC lens) | Contingency survival vs. transfer/deliverability optimism |
| `parliament/energy-economist.md` | Energy Economist | Benefit-cost + ratepayer impact vs. benefit inflation |
| `parliament/climate-engineer.md` | Climate Resilience Engineer | 2050 hazard hardening vs. near-term cost |
| `parliament/ej-advocate.md` | Environmental Justice Advocate | Siting/access equity vs. aggregate-metric optimization |
| `parliament/renewable-developer.md` | Renewable Developer / Queue Advocate | Stranded-queue deliverability vs. reliability/cost limits |

---

## Editorial roles (3 voices)

Form gate before `validated` status. Run after parliament, not instead of it.

| File | Role | Checks |
|---|---|---|
| `editorial/citation-auditor.md` | Citation Auditor | Every quantity sourced in `data/sources.md` or labelled |
| `editorial/scope-keeper.md` | Scope Keeper | Artifact stays within its declared type, schema, pool, and tier model |
| `editorial/numeracy-checker.md` | Numeracy Checker | Units consistent (MW/MWh/kV/$); magnitudes sane; arithmetic and 0–10 scale clean |

---

## Stakeholder roles (cross-cutting lenses)

Not reviewers — lenses for who the system serves, used during corpus scoring,
gap analysis, and tier/SLA assignment.

| File | Stakeholder | Primary concern |
|---|---|---|
| `stakeholders/residential-ratepayer.md` | Residential Ratepayer | Bill impact, delivery reliability, who pays |
| `stakeholders/rural-coop.md` | Rural Electric Cooperative | Long radial feeds, weak import paths, restoration, affordability |
| `stakeholders/large-load.md` | Large Industrial / Data-Center Load | Firm high-capacity delivery, speed, reliability SLA |
| `stakeholders/grid-operator.md` | Grid Operator (ISO/RTO) | Real-time security, contingency margins, redispatch cost |
| `stakeholders/frontline-community.md` | Frontline / Host Community | Siting burden, land use, local benefit, outage exposure |

---

## Panel reviewer roles (illustrative peer panel)

Archetype academic/practitioner peer reviewers for PYLON research outputs. See
`panel-reviewer/panel.md`. Used for paper-grade methodology review, distinct from
parliament and editorial.

---

## PITFALL gates

| Gate | Roles | Blocks |
|---|---|---|
| `PYL-PF-05` first public run review | Grid Planner (FERC/national); Transmission Engineer; Reliability Engineer (NERC lens); Energy Economist; Climate Resilience Engineer; Environmental Justice Advocate; Renewable Developer / Queue Advocate; Citation Auditor; Scope Keeper; Numeracy Checker | Promoting a corpus, gap, corridor, design, tier/SLA, reliability, compliance, procurement, regulatory, advocacy, or build claim until command, scale, sources, held claims, role dispositions, and downstream owner acceptance are visible. |

---

## How reviews are recorded

When a `docs/vtrace/` deliverable, corpus entry, gap finding, design proposal, or
tier/SLA definition is being settled, the relevant subset of this panel is applied
and dispositions are recorded in:

- the deliverable's **Role Review Notes** section, and
- the active wave pulse ledger.

A stage reaches its **fixed point** when no unresolved critical or major
actionable finding remains and every deferred item names a later stage or work
package.
