use std::collections::BTreeSet;

use pylon_contract::corpus::{CorpusEntry, EvidenceLabel};
use pylon_contract::scoring::{Dimension, Rubric, Score, ScoreError};
use pylon_contract::tier::{TierError, tier_sla_gap};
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
