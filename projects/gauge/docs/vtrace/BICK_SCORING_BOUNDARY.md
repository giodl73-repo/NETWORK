# Proposed work package: BICK scoring boundary bakeoff

Status: proposed for owner and role review. Baseline is
NETWORK `8d1172deddb7ab44b4d0bf1f39151e1f3f68df45`, project `projects/gauge`.

## Boundary to review

Workspace BICK reports seven implementation-to-implementation edges.
Start with `gauge-score -> gauge-corpus`. The stored scorer reads
`CorpusEntry.scores`, but the public `DimensionScorer::score` signature
takes the entire corpus entry. The CLI calls this interface. Existing
downstream implementations may also rely on its signature.

## Candidates

1. Keep the current score and corpus APIs as the control.
2. Add a scoring entry point that accepts the score map or a single score
   value. Exercise it from the CLI and record whether keeping the old
   public trait as a compatibility adapter retains the dependency.
3. Compare a scoring-input contract if more than one consumer needs the
   same boundary. The contract exposes score lookup only. Keep corpus
   parsing, evidence validation, and the score transform with their owners.

Before accepting a signature change, inventory consumers and document either
a source-compatible path or an owner-approved migration. Moving the public
struct to another crate also moves the authority to define its inherent
methods. Include `CorpusEntry::from_markdown` and `CorpusEntry::validate`
in the compatibility check.

## Verification

- Compare BICK internal edges and maximum chain depth for each variant.
- Compare warm incremental rebuilds after a corpus-parser-only change.
- Prove unchanged stored score fallback, out-of-range handling, native gap
  JSON, and browser example JSON against the pinned baseline.
- Run locked workspace tests, strict Clippy, and the applicable exact-head
  browser/WASM verification before promoting a candidate.
- Keep source custody, corpus entries, evidence labels, and rail claims
  within their existing scope.

## Review status

The proposal has producer inspection of the Cargo edge and score call site.
GAUGE's parliament and editorial dispositions and owner acceptance remain
pending. Implementation starts after work package acceptance.
