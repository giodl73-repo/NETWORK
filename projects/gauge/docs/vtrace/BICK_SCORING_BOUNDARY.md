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

## Reproduced control

NETWORK 74960148 and ecaa985b contain identical GAUGE project trees.
The control has 14 internal normal edges and seven inferred
implementation-to-implementation findings. The longest path has five
packages, in order: gauge-web, gauge-gap, gauge-tier, gauge-score,
and gauge-corpus. All 48 locked workspace tests passed on Windows.

Run these commands from the GAUGE project root:

    cargo test --locked --workspace
    cargo run --quiet --locked -p gauge-cli -- gap --input corpus
    cargo run --quiet --locked -p gauge-web --bin gauge-browser -- fixtures/browser-baseline.json

Hash stdout as UTF-8 after normalizing line endings to LF and removing
the terminal newline. The native gap output parsed as JSON and matched
SHA-256 c8562cc09958886bd5412e51b386df455ff51b3d50134996b4f1c0ecff019243.
The native browser adapter produced these controls using the four
checked-in browser requests.

| Fixture | SHA-256 |
| --- | --- |
| baseline | a6cefc7603da75d41eb614ab36e35920208267a4627c8546fb95ada7137e9547 |
| single | 6b86ef705cc3bc4ed7b6b4075181e118cb89872e74d20a55336d5d366741c580 |
| portfolio | aa760f6c92a2f9c9c51fcc50dd5b1488a778376b11c3eb65ce2d4c59ae8a718c |
| exact-bar | f41d95794cf7af482944e7eb10b1b4a9c681787ddd3a6b1a60fe22f41ca7af4e |

An oversized request using fixtures/pre-correction-results.json exited
with status 2 and reported Scenario exceeds 8 KB. Build the browser adapter with:

    cargo +1.95.0 build --locked --release --target wasm32-unknown-unknown -p gauge-web --lib --features wasm

Using wasm-bindgen 0.2.127 web bindings in Node, all four fixtures
returned byte-identical JSON to the native adapter. The oversized
request also produced the expected error in WASM. Candidate timing and
browser UI validation remain open.

## Candidate review evidence

The consumer inventory at NETWORK 8726504e found one production call to
DimensionScorer::score, in the GAUGE CLI. GAUGE gap, tier, and web depend on
gauge-score for score values, rubric data, dimensions, or the frequency
transform. They do not call the corpus-shaped scoring trait. A tracked-source
search found no GAUGE score imports elsewhere in NETWORK. Downstream Rust callers
outside NETWORK have not been inventoried.

For the source-compatible candidate, let the CLI select the optional stored
value by dimension key and pass it to the scorer. Keep its existing fallback
for an absent value and its validation for a present value. The existing
DimensionScorer implementation can delegate to the same operation, preserving
both the trait signature and the CorpusEntry parser and validator. This candidate
changes the CLI call boundary. BICK still counts the gauge-score to gauge-corpus
edge while the public trait mentions CorpusEntry.

For the dependency-removing candidate, migrate the public scoring trait to the
narrow input and relocate any full-entry adapter to a caller that already
depends on both crates. Keep CorpusEntry::from_markdown and CorpusEntry::validate
in gauge-corpus. Moving those methods across crates solely to retain the
existing trait signature would also move their parser and evidence policy.

The current evidence supports comparing the source-compatible candidate first.
An owner decision is required before a public signature migration. The two
candidate timings, hosted browser validation, and role dispositions remain open.
