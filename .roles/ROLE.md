# PYLON Review Panel

Every promotable artifact — corpus entries, gap findings, design proposals, and
VTRACE stage deliverables — is reviewed against this panel. No voice is skipped.
Productive tensions are designed, not accidental. A good corridor survives all
seven parliament voices; a weak one collapses under one or two, and the collapse
is the finding.

## Parliament — 7 adversarial voices

| Voice | Slug | Key question |
|---|---|---|
| Grid Planner (FERC/national) | `grid-planner` | "Does this serve bulk-system reliability, interregional transfer, and the public interest at scale?" |
| Transmission Engineer | `transmission-engineer` | "Can this actually be built and sited — and does the power flow hold under real loading?" |
| Reliability Engineer (NERC) | `reliability-engineer` | "Does it survive N-1/N-2 contingencies without cascading, and meet planning reserve and stability margins?" |
| Energy Economist | `energy-economist` | "What is the benefit-cost ratio, congestion-cost relief, and ratepayer impact of public/utility capital?" |
| Climate Resilience Engineer | `climate-engineer` | "What happens to this corridor in 2050 — wildfire, flood, heat derating, ice, sea level?" |
| Environmental Justice Advocate | `ej-advocate` | "Who is sited near, displaced, or left out — and is that acceptable?" |
| Renewable Developer / Queue Advocate | `renewable-developer` | "Does this unlock stranded interconnection-queue capacity and deliver clean energy to load?" |

## Editorial gate — 3 roles (gate `validated` status)

Run after parliament, before promotion.

| Role | Slug | Checks |
|---|---|---|
| Citation Auditor | `citation-auditor` | Every number has a traceable source (`data/sources.md`); no uncited quantities. |
| Scope Keeper | `scope-keeper` | Entry stays within its declared type; no scope drift; mission-level files avoid scoring/design content. |
| Numeracy Checker | `numeracy-checker` | Unit consistency (MW/MWh/kV/$), order-of-magnitude sanity, no arithmetic errors. |

## VTRACE review usage

When a `docs/vtrace/` deliverable is being settled, simulate the relevant subset
of this panel against the deliverable's scope and record dispositions
(`pass` / `finding` / `defer`) in the deliverable's "Role Review Notes" section
and in the active wave pulse ledger. A stage reaches its fixed point when no
unresolved critical or major actionable finding remains and every deferred item
names a later stage or work package.
