$ErrorActionPreference = 'Stop'

$close = @'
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

## Craft dogfood record

WP-006 and this closeout used Craft `chat changeset` external-provider draft/check/propose/review/apply receipts. The WP-006 draft receipts record `aiDraftPerformed=true` with `sourceEditPerformed=false`; apply receipts record `sourceEditPerformed=true`. The smoke-test correction was also routed through a second Craft changeset rather than left as unreceipted manual source mutation.

## Validation at close

| Gate | Result |
|---|---|
| `cargo fmt --check` | passed |
| `cargo run -p pylon-cli -- --help` | passed |
| `cargo run -p pylon-cli -- corpus --input corpus\seed.md --output target\pylon-dogfood\wp006\corpus.json` | passed |
| `cargo run -p pylon-cli -- score --input corpus\seed.md --output target\pylon-dogfood\wp006\score.json` | passed |
| `cargo run -p pylon-cli -- tier-sla --input corpus\seed.md --output target\pylon-dogfood\wp006\tier-sla.json` | passed |
| `cargo run -p pylon-cli -- gap --input corpus\seed.md --output target\pylon-dogfood\wp006\gap.json` | passed |
| `cargo clippy --workspace -- -D warnings` | passed |
| `cargo test --workspace` | passed |
| `git diff --check` | passed |
| `C:\src\target\debug\proof.exe` | blocked: binary unavailable locally |

## Accepted risks and carry-forward

| Risk | Carry-forward |
|---|---|
| `proof.exe` unavailable locally at close. | Do not claim doc QA pass until the binary is restored and rerun. |
| Review gate not yet exercised on a real promoted corpus claim. | First corpus-population/calibration wave must run the `.roles` claim review on a concrete claim. |
| Dimension weights and per-tier SLA thresholds remain provisional. | Corpus-calibration wave owns calibration and label tightening. |
| CLI emits deterministic seed artifacts but does not prove real-world adequacy. | Public adequacy claims remain forbidden until corpus evidence + review gate exist. |

## Result

The wave delivered an executable, tested product skeleton and preserved the product/process boundary: PYLON exposes `corpus`, `score`, `tier-sla`, and `gap`; it does not expose VTRACE/process subcommands.
'@

$waveGoalMatch = @'
Build the PYLON pipeline from the accepted work packages (WP-001..006), one work
package per pulse, each compiling and testing green before the next starts.
'@
$waveGoalReplacement = @'
Build the PYLON pipeline from the accepted work packages (WP-001..006), one work
package per pulse, each compiling and testing green before the next starts.

Status: closed with risk accepted on 2026-06-26. See `CLOSE.md`.
'@

$waveProofMatch = '- `proof check .` stays clean.'
$waveProofReplacement = '- `proof check .` is rerun when `C:\src\target\debug\proof.exe` is available; closeout does not claim a local proof pass.'

$implLineMatch = '| Errors | Each lib crate defines a `thiserror` error enum; `pylon-cli` uses `anyhow`. | Typed library errors (CR-003), ergonomic CLI. |'
$implLineReplacement = '| Errors | Each lib crate defines a `thiserror` error enum; `pylon-cli` uses `thiserror` plus top-level exit reporting. | Typed library errors (CR-003), ergonomic CLI. |'

$implPushMatch = 'condition: L1 green (`cargo fmt --check`, `cargo clippy -D warnings`, `cargo test`,'
$implPushReplacement = 'condition: L1 green (`cargo fmt --check`, `cargo clippy -D warnings`, `cargo test`,'

$implProofMatch = '`proof check .`). Merge/readiness: WP exit criteria met and pulse recorded.'
$implProofReplacement = '`proof check .` when `proof.exe` is available, or explicit blocked-local disclosure). Merge/readiness: WP exit criteria met and pulse recorded.'

$implCliMatch = '| WP-006 | CLI orchestration | `crates/pylon-cli` | `cargo run -p pylon-cli -- demo`, `cargo test` | evidence/trace rows |'
$implCliReplacement = '| WP-006 | CLI orchestration | `crates/pylon-cli` | `cargo run -p pylon-cli -- --help`, seed corpus artifact commands, `cargo test` | evidence/trace rows |'

$implL0Match = '| L0 | Fast local sanity | `cargo test -p <crate>`, `proof check .` | commit |'
$implL0Replacement = '| L0 | Fast local sanity | `cargo test -p <crate>`; `proof check .` when available | commit |'

$implL1Match = '| L1 | Full repo confidence | `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test --workspace`, `proof check .` | push |'
$implL1Replacement = '| L1 | Full repo confidence | `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test --workspace`, plus proof rerun or blocked-local disclosure | push |'

$verDocReqMatch = '| REQ-DOC-001 | doc QA | `proof check .` | markdown QA clean across repo docs | passed | EVID-DOC-001 |'
$verDocReqReplacement = '| REQ-DOC-001 | doc QA | `proof check .` | markdown QA clean across repo docs | blocked_local | EVID-DOC-001 (`proof.exe` unavailable locally at close) |'

$verCommandsMatch = @'
# Doc QA (active now)
C:/src/target/debug/proof check .
git diff --check
'@
$verCommandsReplacement = @'
# Doc QA
C:/src/target/debug/proof check .  # blocked locally at close: binary unavailable
git diff --check
'@

$verL0Match = '| L0 | Fast doc/sanity for the active VTRACE stage. | `proof check .`, `git diff --check` | passed |'
$verL0Replacement = '| L0 | Fast doc/sanity for the active VTRACE stage. | `proof check .`, `git diff --check` | partial (`git diff --check` passed; `proof.exe` unavailable locally) |'

$verEvidenceDocMatch = '| EVID-DOC-001 | report | `proof check .` (33 files, 0 errors) | REQ-DOC-001 | passed |'
$verEvidenceDocReplacement = '| EVID-DOC-001 | report | `proof check .` | REQ-DOC-001 | blocked_local (`C:\src\target\debug\proof.exe` unavailable at close) |'

$verGapMatch = '| Review gate not yet exercised on a real corpus claim. | REQ-009/010/011 are process-verified, not outcome-verified. | accept risk until first corpus entry |'
$verGapReplacement = '| Review gate not yet exercised on a real corpus claim. | REQ-009/010/011 are process-verified, not outcome-verified. | carry to first corpus-population/calibration wave |'

$traceCrossMatch1 = '| Specifications | SPEC-001..012 | `VER-*` / `EVID-*` | planned | Verification IDs defined in `VERIFICATION.md` (next stage); evidence is greenfield-pending. |'
$traceCrossReplacement1 = '| Specifications | SPEC-001..012 | `VER-*` / `EVID-*` | partial | Product implementation evidence exists for WP-001..WP-006; promoted-claim review evidence remains future. |'

$traceCrossMatch2 = '| Requirements / specs | REQ-* / SPEC-* | `WP-*` | deferred | No work packages yet; implementation planning follows the minimum slice. |'
$traceCrossReplacement2 = '| Requirements / specs | REQ-* / SPEC-* | `WP-*` | implemented | WP-001..WP-006 completed in the implementation wave. |'

$traceGapsMatch = @'
- No `VER-*` evidence exists yet; verification methods are named but unrun. The
  next stage (`VERIFICATION.md`) defines `VER-*`; actual `EVID-*` accrue only
  once implementation work packages run.
- No `WP-*`, `ARCHITECTURE`, `INTERFACES`, or `CODE_RIGOR` artifacts exist; the
  trace marks these `deferred`, not satisfied.
'@
$traceGapsReplacement = @'
- WP-001..WP-006 product implementation evidence exists; `proof check .` remains
  blocked locally until `C:\src\target\debug\proof.exe` is available.
- Promoted-claim review evidence for REQ-009/010/011 remains future because no
  real corpus claim has been promoted yet.
'@

$contract = [ordered]@{
  intent = "Close PYLON implementation wave and correct stale VTRACE claims"
  changes = @(
    @{ operation = "create"; sourceTarget = "context\waves\2026-06-25-pylon-implementation\CLOSE.md"; matchText = ""; replacement = $close },
    @{ operation = "replace"; sourceTarget = "context\waves\2026-06-25-pylon-implementation\WAVE.md"; matchText = $waveGoalMatch; replacement = $waveGoalReplacement },
    @{ operation = "replace"; sourceTarget = "context\waves\2026-06-25-pylon-implementation\WAVE.md"; matchText = $waveProofMatch; replacement = $waveProofReplacement },
    @{ operation = "replace"; sourceTarget = "docs\vtrace\CODE_RIGOR.md"; matchText = $implLineMatch; replacement = $implLineReplacement },
    @{ operation = "replace"; sourceTarget = "docs\vtrace\IMPLEMENTATION_PLAN.md"; matchText = $implProofMatch; replacement = $implProofReplacement },
    @{ operation = "replace"; sourceTarget = "docs\vtrace\IMPLEMENTATION_PLAN.md"; matchText = $implCliMatch; replacement = $implCliReplacement },
    @{ operation = "replace"; sourceTarget = "docs\vtrace\IMPLEMENTATION_PLAN.md"; matchText = $implL0Match; replacement = $implL0Replacement },
    @{ operation = "replace"; sourceTarget = "docs\vtrace\IMPLEMENTATION_PLAN.md"; matchText = $implL1Match; replacement = $implL1Replacement },
    @{ operation = "replace"; sourceTarget = "docs\vtrace\VERIFICATION.md"; matchText = $verDocReqMatch; replacement = $verDocReqReplacement },
    @{ operation = "replace"; sourceTarget = "docs\vtrace\VERIFICATION.md"; matchText = $verCommandsMatch; replacement = $verCommandsReplacement },
    @{ operation = "replace"; sourceTarget = "docs\vtrace\VERIFICATION.md"; matchText = $verL0Match; replacement = $verL0Replacement },
    @{ operation = "replace"; sourceTarget = "docs\vtrace\VERIFICATION.md"; matchText = $verEvidenceDocMatch; replacement = $verEvidenceDocReplacement },
    @{ operation = "replace"; sourceTarget = "docs\vtrace\VERIFICATION.md"; matchText = $verGapMatch; replacement = $verGapReplacement },
    @{ operation = "replace"; sourceTarget = "docs\vtrace\TRACE.md"; matchText = $traceCrossMatch1; replacement = $traceCrossReplacement1 },
    @{ operation = "replace"; sourceTarget = "docs\vtrace\TRACE.md"; matchText = $traceCrossMatch2; replacement = $traceCrossReplacement2 },
    @{ operation = "replace"; sourceTarget = "docs\vtrace\TRACE.md"; matchText = $traceGapsMatch; replacement = $traceGapsReplacement }
  )
}

$contract | ConvertTo-Json -Depth 8
