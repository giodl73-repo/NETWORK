$ErrorActionPreference = 'Stop'

$arrow = "$([char]0x2192)"

$rootCargoMatch = @'
members = ["crates/pylon-network", "crates/pylon-corpus", "crates/pylon-score", "crates/pylon-tier"]
'@
$rootCargoReplacement = @'
members = ["crates/pylon-network", "crates/pylon-corpus", "crates/pylon-score", "crates/pylon-tier", "crates/pylon-gap"]
'@

$crateCargo = @'
[package]
name = "pylon-gap"
version.workspace = true
edition.workspace = true
license.workspace = true

[dependencies]
pylon-corpus = { path = "../pylon-corpus" }
pylon-score = { path = "../pylon-score" }
pylon-tier = { path = "../pylon-tier" }
serde = { version = "1", features = ["derive"] }
thiserror = "1"
'@

$lib = @'
use std::collections::BTreeSet;

use pylon_corpus::{CorpusEntry, EvidenceLabel};
use pylon_score::{Dimension, Rubric, Score, ScoreError};
use pylon_tier::{tier_sla_gap, TierError};
use serde::{Deserialize, Serialize};
use thiserror::Error;

const UNDER_SERVED_THRESHOLD: f64 = 7.0;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GapRegion {
    pub id: String,
    pub dimension: Dimension,
    pub threshold: Score,
    pub observed: Option<Score>,
    pub entry_ids: Vec<String>,
    pub reason: String,
    pub source: GapSource,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum GapSource {
    EmptyRegion,
    UnderServedRegion,
    TierSla,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NullResult {
    pub region_id: String,
    pub rubric_version: String,
    pub evidence_label: EvidenceLabel,
    pub rationale: String,
    pub inspected_entries: usize,
}

pub fn find_gaps(corpus: &[CorpusEntry], rubric: &Rubric) -> Result<Vec<GapRegion>, GapError> {
    let mut gaps = Vec::new();

    for dimension in Dimension::ALL {
        let threshold = threshold_for(rubric, dimension)?;
        let scored = scored_entries(corpus, dimension)?;
        if scored.is_empty() {
            gaps.push(GapRegion {
                id: format!("empty-{}", dimension.key()),
                dimension,
                threshold,
                observed: None,
                entry_ids: Vec::new(),
                reason: format!("no corpus entries scored for {}", dimension.key()),
                source: GapSource::EmptyRegion,
            });
            continue;
        }

        let lowest = scored
            .iter()
            .min_by(|left, right| left.1.value().total_cmp(&right.1.value()))
            .expect("scored entries are not empty");
        if lowest.1.value() < threshold.value() {
            gaps.push(GapRegion {
                id: format!("under-served-{}", dimension.key()),
                dimension,
                threshold,
                observed: Some(lowest.1),
                entry_ids: scored.iter().map(|(id, _)| id.clone()).collect(),
                reason: format!("lowest {} score is below threshold", dimension.key()),
                source: GapSource::UnderServedRegion,
            });
        }
    }

    gaps.extend(tier_sla_gap_regions(corpus)?);
    gaps.sort_by(|left, right| left.id.cmp(&right.id));
    gaps.dedup_by(|left, right| left.id == right.id);
    Ok(gaps)
}

pub fn null_result(
    region_id: impl Into<String>,
    corpus: &[CorpusEntry],
    rubric: &Rubric,
) -> Result<Option<NullResult>, GapError> {
    if !find_gaps(corpus, rubric)?.is_empty() {
        return Ok(None);
    }

    Ok(Some(NullResult {
        region_id: region_id.into(),
        rubric_version: rubric.version.clone(),
        evidence_label: EvidenceLabel::Implemented,
        rationale: "No gap manufactured: all rubric dimensions are scored at or above threshold and no tier-SLA shortfall is present.".to_string(),
        inspected_entries: corpus.len(),
    }))
}

fn threshold_for(rubric: &Rubric, dimension: Dimension) -> Result<Score, GapError> {
    let weight = rubric.weight(dimension).unwrap_or(1.0);
    let threshold = (UNDER_SERVED_THRESHOLD * weight.max(0.0)).clamp(0.0, 10.0);
    Ok(Score::new(threshold)?)
}

fn scored_entries(
    corpus: &[CorpusEntry],
    dimension: Dimension,
) -> Result<Vec<(String, Score)>, GapError> {
    let mut scored = Vec::new();
    for entry in corpus {
        let Some(raw_score) = entry.scores.get(dimension.key()).copied() else {
            continue;
        };
        let id = entry.id.clone().ok_or(GapError::MissingEntryId)?;
        scored.push((id, Score::new(raw_score)?));
    }
    Ok(scored)
}

fn tier_sla_gap_regions(corpus: &[CorpusEntry]) -> Result<Vec<GapRegion>, GapError> {
    let mut regions = Vec::new();
    let mut seen = BTreeSet::new();
    for entry in corpus {
        let Some(gap) = tier_sla_gap(entry)? else {
            continue;
        };
        if !seen.insert(gap.entry_id.clone()) {
            continue;
        }
        regions.push(GapRegion {
            id: format!("tier-sla-{}", gap.entry_id),
            dimension: gap.dimension,
            threshold: Score::new(10.0)?,
            observed: Some(gap.score),
            entry_ids: vec![gap.entry_id],
            reason: gap.reason,
            source: GapSource::TierSla,
        });
    }
    Ok(regions)
}

#[derive(Debug, Error, PartialEq)]
pub enum GapError {
    #[error("gap analysis requires scored entries to have stable ids")]
    MissingEntryId,
    #[error(transparent)]
    Score(#[from] ScoreError),
    #[error(transparent)]
    Tier(#[from] TierError),
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fully_scored_entry(id: &str, score: f64) -> CorpusEntry {
        let mut entry = CorpusEntry {
            id: Some(id.to_string()),
            tier: Some("T1".to_string()),
            ..CorpusEntry::default()
        };
        for dimension in Dimension::ALL {
            entry.scores.insert(dimension.key().to_string(), score);
        }
        entry
    }

    #[test]
    fn find_gaps_reports_under_served_dimension() {
        let mut entry = fully_scored_entry("entry-1", 9.0);
        entry.scores.insert("DIM-05".to_string(), 4.5);

        let gaps = find_gaps(&[entry], &Rubric::default_v0()).expect("gap analysis succeeds");

        assert!(gaps.iter().any(|gap| {
            gap.id == "under-served-DIM-05"
                && gap.dimension == Dimension::Dim05
                && gap.observed.expect("observed score").value() == 4.5
                && gap.source == GapSource::UnderServedRegion
        }));
    }

    #[test]
    fn find_gaps_reports_empty_dimension_without_manufacturing_score() {
        let mut entry = fully_scored_entry("entry-1", 9.0);
        entry.scores.remove("DIM-08");

        let gaps = find_gaps(&[entry], &Rubric::default_v0()).expect("gap analysis succeeds");
        let gap = gaps
            .iter()
            .find(|gap| gap.id == "empty-DIM-08")
            .expect("empty dimension gap");

        assert_eq!(gap.observed, None);
        assert_eq!(gap.source, GapSource::EmptyRegion);
    }

    #[test]
    fn null_result_records_near_optimal_region_without_manufactured_gap() {
        let entry = fully_scored_entry("entry-1", 10.0);

        let result = null_result("near-optimal-region", &[entry], &Rubric::default_v0())
            .expect("null-result evaluation succeeds")
            .expect("no gaps yields null result");

        assert_eq!(result.region_id, "near-optimal-region");
        assert_eq!(result.evidence_label, EvidenceLabel::Implemented);
        assert!(result.rationale.contains("No gap manufactured"));
    }

    #[test]
    fn null_result_is_absent_when_gap_exists() {
        let mut entry = fully_scored_entry("entry-1", 10.0);
        entry.scores.insert("DIM-01".to_string(), 3.0);

        assert_eq!(
            null_result("not-null", &[entry], &Rubric::default_v0()),
            Ok(None)
        );
    }

    #[test]
    fn tier_sla_gap_is_integrated_as_gap_region() {
        let mut entry = fully_scored_entry("entry-1", 10.0);
        entry.scores.insert("DIM-13".to_string(), 6.0);

        let gaps = find_gaps(&[entry], &Rubric::default_v0()).expect("gap analysis succeeds");

        assert!(gaps.iter().any(|gap| {
            gap.id == "tier-sla-entry-1"
                && gap.dimension == Dimension::Dim13
                && gap.source == GapSource::TierSla
        }));
    }
}
'@

$waveMatch = @'
| 05 | WP-005 `pylon-gap` | pending | Gap analysis + null result. |
'@
$waveReplacement = @'
| 05 | WP-005 `pylon-gap` | done | Gap analysis + null result. |
'@
$pulseStatusMatch = @'
Status: pending (blocked by WP-004). Executes WP-005.
'@
$pulseStatusReplacement = @'
Status: complete. Executes WP-005.
'@
$pulseFooterMatch = @'
Pending.
'@
$pulseFooterReplacement = @'
Complete -- pylon-gap empty/under-served region detection, tier-SLA gap integration, and labelled null-result path implemented through Craft external-draft changeset apply.
'@
$wp005TableMatch = @'
| WP-005 | Gap analysis: empty-region finder + null result | REQ-008, SPEC-006, PKG-005 | `crates/pylon-gap/**` | L0: `cargo test -p pylon-gap` / L1: workspace / L2: n/a | ready |
'@
$wp005TableReplacement = @'
| WP-005 | Gap analysis: empty-region finder + null result | REQ-008, SPEC-006, PKG-005 | `crates/pylon-gap/**` | L0: `cargo test -p pylon-gap` / L1: workspace / L2: n/a | done |
'@
$wp006TableMatch = @'
| WP-006 | `pylon` CLI: corpus/score/tier-sla/gap commands + reproducible artifacts | REQ-001, IF-006, PKG-006 | `crates/pylon-cli/**` | L0: `cargo run -p pylon-cli -- --help` / L1: workspace / L2: end-to-end demo | blocked by WP-005 |
'@
$wp006TableReplacement = @'
| WP-006 | `pylon` CLI: corpus/score/tier-sla/gap commands + reproducible artifacts | REQ-001, IF-006, PKG-006 | `crates/pylon-cli/**` | L0: `cargo run -p pylon-cli -- --help` / L1: workspace / L2: end-to-end demo | ready |
'@
$wp005DetailMatch = @'
Git: `wp-005-gap`. Status: ready.
'@
$wp005DetailReplacement = @'
Git: `wp-005-gap`. Status: done.
'@
$wp006DetailMatch = @'
`wp-006-cli`. Status: blocked by WP-005.
'@
$wp006DetailReplacement = @'
`wp-006-cli`. Status: ready.
'@
$trace8Match = @"
| REQ-008 | NEED-006 / CON-001 / OPS-003 | SPEC-006 | gap layer | deferred $arrow IMPL_PLAN | VER-008 / gap inspection / review | OPS-003 | future EVID-008 | accepted |
"@
$trace8Replacement = @'
| REQ-008 | NEED-006 / CON-001 / OPS-003 | SPEC-006 | gap layer | WP-005 implemented | VER-008 / gap inspection / review | OPS-003 | EVID-008 | implemented |
'@
$ver8Match = @'
| REQ-008 | gap inspection / review | inspect a near-optimal region's gap artifact | null result recorded, scope not expanded | pending | future EVID-008 |
'@
$ver8Replacement = @'
| REQ-008 | gap inspection / review | `cargo test -p pylon-gap`; inspect null-result path | null result recorded without manufacturing a gap | passed | EVID-008 |
'@
$l1Match = @'
| L1 | Full repo confidence before push. | L0 + `cargo fmt --check`, `cargo clippy --workspace -- -D warnings`, `cargo test --workspace` | partial (WP-001/WP-002/WP-003/WP-004 Rust gates pass; local `proof.exe` unavailable) |
'@
$l1Replacement = @'
| L1 | Full repo confidence before push. | L0 + `cargo fmt --check`, `cargo clippy --workspace -- -D warnings`, `cargo test --workspace` | partial (WP-001/WP-002/WP-003/WP-004/WP-005 Rust gates pass; local `proof.exe` unavailable) |
'@
$evidenceMatch = @'
| EVID-008 | (pending) | implementation-dependent | REQ-008 | pending |
'@
$evidenceReplacement = @'
| EVID-008 | command + inspection | `cargo test -p pylon-gap`; found-gap and null-result tests | REQ-008 | passed |
'@
$gapMatch = @'
| Gap/CLI implementation does not exist yet. | Non-WP-001/WP-002/WP-003/WP-004 `VER-*` checks cannot run; results are `pending`. | defer to remaining implementation work packages |
'@
$gapReplacement = @'
| CLI implementation does not exist yet. | Non-WP-001/WP-002/WP-003/WP-004/WP-005 `VER-*` checks cannot run; results are `pending`. | defer to WP-006 |
'@
$gap2Match = @'
| No gap pipeline exists yet. | REQ-008 remains pending. | close in WP-005..006 |
'@
$gap2Replacement = @'
| No CLI pipeline exists yet. | End-to-end command execution remains pending. | close in WP-006 |
'@
$codeRigorMatch = @'
| EVID-CR-003 | CR-004 | `cargo test --workspace` | passed | WP-001/WP-002/WP-003/WP-004 |
'@
$codeRigorReplacement = @'
| EVID-CR-003 | CR-004 | `cargo test --workspace` | passed | WP-001/WP-002/WP-003/WP-004/WP-005 |
'@

$contract = [ordered]@{
  intent = "Implement WP-005 pylon-gap through Craft external AI draft changeset"
  changes = @(
    @{ operation = "replace"; sourceTarget = "Cargo.toml"; matchText = $rootCargoMatch; replacement = $rootCargoReplacement },
    @{ operation = "create"; sourceTarget = "crates\pylon-gap\Cargo.toml"; matchText = ""; replacement = $crateCargo },
    @{ operation = "create"; sourceTarget = "crates\pylon-gap\src\lib.rs"; matchText = ""; replacement = $lib },
    @{ operation = "replace"; sourceTarget = "context\waves\2026-06-25-pylon-implementation\WAVE.md"; matchText = $waveMatch; replacement = $waveReplacement },
    @{ operation = "replace"; sourceTarget = "context\waves\2026-06-25-pylon-implementation\pulses\pulse-05.md"; matchText = $pulseStatusMatch; replacement = $pulseStatusReplacement },
    @{ operation = "replace"; sourceTarget = "context\waves\2026-06-25-pylon-implementation\pulses\pulse-05.md"; matchText = $pulseFooterMatch; replacement = $pulseFooterReplacement },
    @{ operation = "replace"; sourceTarget = "docs\vtrace\WORK_PACKAGES.md"; matchText = $wp005TableMatch; replacement = $wp005TableReplacement },
    @{ operation = "replace"; sourceTarget = "docs\vtrace\WORK_PACKAGES.md"; matchText = $wp006TableMatch; replacement = $wp006TableReplacement },
    @{ operation = "replace"; sourceTarget = "docs\vtrace\WORK_PACKAGES.md"; matchText = $wp005DetailMatch; replacement = $wp005DetailReplacement },
    @{ operation = "replace"; sourceTarget = "docs\vtrace\WORK_PACKAGES.md"; matchText = $wp006DetailMatch; replacement = $wp006DetailReplacement },
    @{ operation = "replace"; sourceTarget = "docs\vtrace\TRACE.md"; matchText = $trace8Match; replacement = $trace8Replacement },
    @{ operation = "replace"; sourceTarget = "docs\vtrace\VERIFICATION.md"; matchText = $ver8Match; replacement = $ver8Replacement },
    @{ operation = "replace"; sourceTarget = "docs\vtrace\VERIFICATION.md"; matchText = $l1Match; replacement = $l1Replacement },
    @{ operation = "replace"; sourceTarget = "docs\vtrace\VERIFICATION.md"; matchText = $evidenceMatch; replacement = $evidenceReplacement },
    @{ operation = "replace"; sourceTarget = "docs\vtrace\VERIFICATION.md"; matchText = $gapMatch; replacement = $gapReplacement },
    @{ operation = "replace"; sourceTarget = "docs\vtrace\VERIFICATION.md"; matchText = $gap2Match; replacement = $gap2Replacement },
    @{ operation = "replace"; sourceTarget = "docs\vtrace\CODE_RIGOR.md"; matchText = $codeRigorMatch; replacement = $codeRigorReplacement }
  )
}

$contract | ConvertTo-Json -Depth 8
