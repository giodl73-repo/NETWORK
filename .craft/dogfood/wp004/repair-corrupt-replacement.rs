use pylon_corpus::{CorpusEntry, EvidenceLabel};
use pylon_network::{Grid, GridError};
use pylon_score::{Dimension, Score, ScoreError};
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Tier {
    T1,
    T2,
    T3,
    T4,
}

impl Tier {
    pub const ALL: [Self; 4] = [Self::T1, Self::T2, Self::T3, Self::T4];

    pub fn key(self) -> &'static str {
        match self {
            Self::T1 => "T1",
            Self::T2 => "T2",
            Self::T3 => "T3",
            Self::T4 => "T4",
        }
    }

    pub fn parse(value: &str) -> Result<Self, TierError> {
        match value.trim().to_ascii_uppercase().as_str() {
            "T1" => Ok(Self::T1),
            "T2" => Ok(Self::T2),
            "T3" => Ok(Self::T3),
            "T4" => Ok(Self::T4),
            other => Err(TierError::UnknownTier(other.to_string())),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sla {
    pub tier: Tier,
    pub capacity_firmness: String,
    pub reliability: String,
    pub deliverability: String,
    pub restoration: String,
    pub evidence_label: EvidenceLabel,
    pub rationale: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Gap {
    pub entry_id: String,
    pub tier: Tier,
    pub dimension: Dimension,
    pub score: Score,
    pub reason: String,
    pub basis: String,
}

pub fn classify(entry: &CorpusEntry) -> Result<Tier, TierError> {
    let tier = entry.tier.as_deref().ok_or(TierError::MissingTier)?;
    Tier::parse(tier)
}

pub fn default_sla(tier: Tier) -> Sla {
    let (capacity_firmness, reliability, deliverability, restoration) = match tier {
        Tier::T1 => ("firm", "highest", "network-backed", "priority restoration"),
        Tier::T2 => ("firm", "high", "network-backed", "standard restoration"),
        Tier::T3 => (
            "conditional",
            "moderate",
            "area-backed",
            "planned restoration",
        ),
        Tier::T4 => (
            "interruptible",
            "baseline",
            "local-backed",
            "best-effort restoration",
        ),
    };
    Sla {
        tier,
        capacity_firmness: capacity_firmness.to_string(),
        reliability: reliability.to_string(),
        deliverability: deliverability.to_string(),
        restoration: restoration.to_string(),
        evidence_label: EvidenceLabel::Planned,
        rationale: "Provisional tier-SLA record pending calibrated operational evidence."
            .to_string(),
    }
}

pub fn conformance(entry: &CorpusEntry, grid: &Grid) -> Result<Score, TierError> {
    classify(entry)?;
    let required_mw = required_capacity_mw(entry).ok_or(TierError::MissingCapacityMw)?;
    let mut observed = 0_usize;
    let mut worst_score = 10.0_f64;

    for terminus in entry
        .termini
        .iter()
        .filter(|value| !value.trim().is_empty())
    {
        observed += 1;
        let headroom_mw = grid.n_minus_1_headroom_mw(terminus)?;
        let score = if required_mw <= 0.0 {
            10.0
        } else {
            (headroom_mw / required_mw * 10.0).clamp(0.0, 10.0)
        };
        worst_score = worst_score.min(score);
    }

    if observed == 0 {
        return Err(TierError::MissingTerminus);
    }

    Score::new(worst_score).map_err(TierError::Score)
}

pub fn tier_sla_gap(entry: &CorpusEntry) -> Result<Option<Gap>, TierError> {
    let tier = classify(entry)?;
    let Some(raw_score) = entry.scores.get(Dimension::Dim13.key()).copied() else {
        return Ok(None);
    };
    gap_from_score(entry, tier, Score::new(raw_score)?)
}

pub fn tier_sla_gap_with_grid(entry: &CorpusEntry, grid: &Grid) -> Result<Option<Gap>, TierError> {
    let tier = classify(entry)?;
    gap_from_score(entry, tier, conformance(entry, grid)?)
}

fn gap_from_score(entry: &CorpusEntry, tier: Tier, score: Score) -> Result<Option<Gap>, TierError> {
    if score.value() >= 10.0 {
        return Ok(None);
    }

    Ok(Some(Gap {
        entry_id: entry.id.clone().ok_or(TierError::MissingEntryIdForGap)?,
        tier,
        dimension: Dimension::Dim13,
        score,
        reason: "DIM-13 score below full tier-SLA conformance".to_string(),
        basis: "tier SLA evaluated against N-1 headroom basis".to_string(),
    }))
}

fn required_capacity_mw(entry: &CorpusEntry) -> Option<f64> {
    entry
        .quantities
        .iter()
        .find(|quantity| quantity.unit.eq_ignore_ascii_case("MW"))
        .map(|quantity| quantity.value)
}

#[derive(Debug, Error, PartialEq)]
pub enum TierError {
    #[error("missing tier")]
    MissingTier,
    #[error("unknown tier: {0}")]
    UnknownTier(String),
    #[error("missing MW capacity quantity")]
    MissingCapacityMw,
    #[error("missing terminus for tier-SLA conformance")]
    MissingTerminus,
    #[error("missing entry id for tier-SLA gap")]
    MissingEntryIdForGap,
    #[error(transparent)]
    Grid(#[from] GridError),
    #[error(transparent)]
    Score(#[from] ScoreError),
}

#[cfg(test)]
mod tests {
    use super::*;
    use pylon_corpus::Quantity;
    use pylon_network::{Bus, Line};

    fn bus(id: &str) -> Bus {
        Bus {
            id: id.to_string(),
            name: format!("{id} bus"),
            kv: 500.0,
        }
    }

    fn line(id: &str, capacity_mw: f64) -> Line {
        Line {
            id: id.to_string(),
            capacity_mw,
        }
    }

    fn entry_with_tier(tier: &str) -> CorpusEntry {
        CorpusEntry {
            id: Some("entry-1".to_string()),
            tier: Some(tier.to_string()),
            ..CorpusEntry::default()
        }
    }

    fn meshed_grid() -> Grid {
        let mut grid = Grid::new();
        grid.add_bus(bus("a")).expect("bus a accepted");
        grid.add_bus(bus("b")).expect("bus b accepted");
        grid.add_bus(bus("c")).expect("bus c accepted");
        grid.add_line("a", "b", line("ab", 80.0))
            .expect("line ab accepted");
        grid.add_line("a", "c", line("ac", 60.0))
            .expect("line ac accepted");
        grid
    }

    #[test]
    fn classify_reads_declared_tier() {
        let entry = entry_with_tier("T2");

        assert_eq!(classify(&entry), Ok(Tier::T2));
    }

    #[test]
    fn default_sla_records_provisional_label() {
        let sla = default_sla(Tier::T1);

        assert_eq!(sla.evidence_label, EvidenceLabel::Planned);
        assert!(sla.rationale.contains("Provisional"));
    }

    #[test]
    fn conformance_uses_n_minus_1_headroom_for_dim13() {
        let mut entry = entry_with_tier("T1");
        entry.termini.push("a".to_string());
        entry.quantities.push(Quantity {
            value: 50.0,
            unit: "MW".to_string(),
            label: Some(EvidenceLabel::Planned),
            source_id: None,
        });

        let score = conformance(&entry, &meshed_grid()).expect("entry conforms");

        assert_eq!(score.value(), 10.0);
    }

    #[test]
    fn tier_sla_gap_reports_dim13_shortfall() {
        let mut entry = entry_with_tier("T3");
        entry.scores.insert("DIM-13".to_string(), 6.5);

        let gap = tier_sla_gap(&entry)
            .expect("gap evaluation succeeds")
            .expect("shortfall produces gap");

        assert_eq!(gap.entry_id, "entry-1");
        assert_eq!(gap.tier, Tier::T3);
        assert_eq!(gap.dimension, Dimension::Dim13);
        assert_eq!(gap.score.value(), 6.5);
        assert!(gap.basis.contains("N-1"));
    }

    #[test]
    fn full_dim13_score_has_no_gap() {
        let mut entry = entry_with_tier("T4");
        entry.scores.insert("DIM-13".to_string(), 10.0);

        assert_eq!(tier_sla_gap(&entry), Ok(None));
    }
}
