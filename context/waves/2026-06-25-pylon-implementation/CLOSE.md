# PYLON Implementation Wave Close

Date: 2026-06-26

## Decision

Closed with risk accepted.

The implementation wave completed WP-001 through WP-006 and produced the first buildable PYLON product slice: graph kernel, corpus model, scoring, tier/SLA conformance, gap analysis, and a product-only CLI.

## Landed scope

| WP | Product surface | Merge commit | Status |
|---|---|---|---|
| WP-001 | `pylon-network` graph kernel | pre-close history | done |
| WP-002 | `pylon-corpus` model/schema/sources | pre-close history | done |
| WP-003 | `pylon-score` DIM-01..13 scoring | pre-close history | done |
| WP-004 | `pylon-tier` tier/SLA conformance | `1dfb2ad` | done |
| WP-005 | `pylon-gap` gap/null-result analysis | `11215fe` | done |
| WP-006 | `pylon-cli` corpus/score/tier-sla/gap commands | `e07d21a` | done |

TRACKER pointer advanced through WP-006 at `ac7002b`.

<<<<<<< HEAD
## implementation automation implementation record

WP-006 and this closeout used implementation automation `chat changeset` external-provider draft/check/propose/review/apply receipts. The WP-006 draft receipts record `aiDraftPerformed=true` with `sourceEditPerformed=false`; apply receipts record `sourceEditPerformed=true`. The smoke-test correction was also routed through a second implementation automation changeset rather than left as unreceipted manual source mutation.
=======
## Craft dogfood record

WP-006 and this closeout used Craft `chat changeset` external-provider draft/check/propose/review/apply receipts. The WP-006 draft receipts record `aiDraftPerformed=true` with `sourceEditPerformed=false`; apply receipts record `sourceEditPerformed=true`. The smoke-test correction was also routed through a second Craft changeset rather than left as unreceipted manual source mutation.
>>>>>>> origin/preserve/windows-reinstall-20260814

## Validation at close

| Gate | Result |
|---|---|
| `cargo fmt --check` | passed |
| `cargo run -p pylon-cli -- --help` | passed |
<<<<<<< HEAD
| `cargo run -p pylon-cli -- corpus --input corpus\seed.md --output target\pylon-implementation\wp006\corpus.json` | passed |
| `cargo run -p pylon-cli -- score --input corpus\seed.md --output target\pylon-implementation\wp006\score.json` | passed |
| `cargo run -p pylon-cli -- tier-sla --input corpus\seed.md --output target\pylon-implementation\wp006\tier-sla.json` | passed |
| `cargo run -p pylon-cli -- gap --input corpus\seed.md --output target\pylon-implementation\wp006\gap.json` | passed |
| `cargo clippy --workspace -- -D warnings` | passed |
| `cargo test --workspace` | passed |
| `git diff --check` | passed |
| `proof` | blocked: binary unavailable locally |
=======
| `cargo run -p pylon-cli -- corpus --input corpus\seed.md --output target\pylon-dogfood\wp006\corpus.json` | passed |
| `cargo run -p pylon-cli -- score --input corpus\seed.md --output target\pylon-dogfood\wp006\score.json` | passed |
| `cargo run -p pylon-cli -- tier-sla --input corpus\seed.md --output target\pylon-dogfood\wp006\tier-sla.json` | passed |
| `cargo run -p pylon-cli -- gap --input corpus\seed.md --output target\pylon-dogfood\wp006\gap.json` | passed |
| `cargo clippy --workspace -- -D warnings` | passed |
| `cargo test --workspace` | passed |
| `git diff --check` | passed |
| `C:\src\target\debug\proof.exe` | blocked: binary unavailable locally |
>>>>>>> origin/preserve/windows-reinstall-20260814

## Accepted risks and carry-forward

| Risk | Carry-forward |
|---|---|
| `proof.exe` unavailable locally at close. | Do not claim doc QA pass until the binary is restored and rerun. |
| Review gate not yet exercised on a real promoted corpus claim. | First corpus-population/calibration wave must run the `.roles` claim review on a concrete claim. |
| Dimension weights and per-tier SLA thresholds remain provisional. | Corpus-calibration wave owns calibration and label tightening. |
| CLI emits deterministic seed artifacts but does not prove real-world adequacy. | Public adequacy claims remain forbidden until corpus evidence + review gate exist. |

## Result

<<<<<<< HEAD
The wave delivered an executable, tested product skeleton and preserved the product/process boundary: PYLON exposes `corpus`, `score`, `tier-sla`, and `gap`; it does not expose VTRACE/process subcommands.
=======
The wave delivered an executable, tested product skeleton and preserved the product/process boundary: PYLON exposes `corpus`, `score`, `tier-sla`, and `gap`; it does not expose VTRACE/process subcommands.
>>>>>>> origin/preserve/windows-reinstall-20260814
