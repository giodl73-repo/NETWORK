# Pulse 07 - PITFALL Doctrine

## Scope

Add PYLON's PITFALL doctrine index for recurring transmission-analysis failure
classes, then tie it back to README discovery, VTRACE evidence, and the role
panel.

## Findings

- Map lines, queues, renewable potential, or project ambition must not become
  reliability or deliverability claims before scored gap evidence supports
  them.
- Proxy, planned, simulated, heuristic, source-needed, or confidence-limited
  numbers must retain their posture through corpus, score, tier, gap, and CLI
  artifacts.
- A null result must not be rescued by widening scope, changing dimensions, or
  selecting a new corridor after seeing the result.
- Conceptual outputs must not be presented as power-flow, stability,
  interconnection, procurement, compliance, or endorsement authority.
- The review gate remains an open first-public-run risk until a real promoted
  corpus, gap, or design claim records role dispositions.

## Integration

- `.pitfall/PITFALL.md` indexes PYLON principles, invariants, and pitfalls.
- `.pitfall/pylon-principles.md` maps durable decision rules to CLAUDE, README,
  adoption, VTRACE, and role evidence.
- `.pitfall/pylon-invariants.md` records identity, evidence-label, contingency,
  tier/SLA, and product-local dependency properties.
- `.pitfall/pylon-pitfalls.md` records mitigated and open failure classes for
  reuse in future public-run and role reviews.

## Validation

Planned before commit:

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --locked
cargo run -p pylon-cli -- --help
git diff --check
```
