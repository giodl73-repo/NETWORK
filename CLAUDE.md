# PYLON — House Rules

## 1. Project Identity

PYLON is a **research and design project for Grid 2.0** — a data-driven upgrade
plan for the US electric transmission grid. The mission: score the existing
network against a calibrated dimension pool, find the gaps (congested
interfaces, missing interties, low-redundancy load pockets, stranded renewable
interconnection, resilience-fragile corridors), and design into them.

**The architectural bet** — borrowed from ROUTE/TIGRIS: score enough existing
transmission corridors on enough dimensions and the design space tells you its
own structure. The gaps aren't invented; they're found. A corridor designed into
a real gap is better evidence than one invented from first principles.

**The testable hypothesis**: there is a set of ≤20 transmission corridors or
interties that, if built or upgraded to Grid 2.0 standards, would produce
disproportionate gains in reliability, renewable deliverability, and congestion
relief. **A rigorous null result is as valid as a positive one.** Silent scope
expansion to rescue a failing hypothesis is not acceptable.

Sibling project: **ROUTE** (`route` — Interstate 2.0). PYLON borrows ROUTE's
structural patterns; PYLON's own rules apply here.

## 2. The Pipeline

```
CORPUS (score existing transmission) → RUBRIC CALIBRATES → GAP MAP
  → CONCEPT → SCORE → PARLIAMENT → DESIGN → HANDOFF
```

**Anchor rule**: one existing corridor must go through the full pipeline
(corpus entry → calibration pass → gap-map entry) before any proposed corridor
is analyzed. One proposed corridor must survive parliament manually before any
skill is built. YAGNI is the law.

## 3. Quality Bar

- Research-paper-level estimates. Order-of-magnitude capacity, flow, and cost
  figures with citations.
- Every number cited. An uncited number blocks promotion to `validated`.
- No power-flow or stability claims dressed as solved engineering — conceptual
  analysis only, with evidence labels.
- No hand-waving on economics. Marginal or negative-benefit corridors are
  reported as such.
- Data sources declared. Every corridor entry names its source
  (`data/sources.md`).

## 4. Forbidden Vocabulary

In corpus entries and design proposals: no "obviously needed," "critical gap,"
"long overdue," or any pre-judged framing before the score supports it. Claims
must cite (a) dimension, (b) score, (c) corpus comparison. "This interface scores
8.4 on Congestion vs. a corpus mean of 5.1" beats "this is a critical
bottleneck."

## 5. VTRACE Governance

PYLON's planning baseline lives in `docs/vtrace/` and is authored one deliverable
at a time to a `.roles` review fixed point. Do not start implementation code
until the relevant work package is accepted. See
`repos/standards-protocols/vtrace/docs/framework/vtrace-process.md` in the
portfolio for the process.

## 6. Review Panel

Seven adversarial parliament voices and a three-role editorial gate review every
promotable artifact. See `.roles/ROLE.md`. No voice is skipped. A good corridor
survives all seven; a weak one collapses under one or two, and the collapse is
the finding.

## 7. Portfolio Discipline

PYLON implementation changes belong in this repo. TRACKER receives only
intentional submodule pointer updates, and only after PYLON intake completes. Do
not make build or validation correctness depend on TRACKER-relative paths.
