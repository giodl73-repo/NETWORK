use pylon_contract::{
    capacity::NMinusOneHeadroom,
    corpus::{CorpusEntry, EvidenceLabel},
    scoring::Score,
};
use serde::{Deserialize, Serialize};

pub use pylon_contract::tier::{Gap, Tier, TierError, classify, tier_sla_gap};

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

pub fn conformance(
    entry: &CorpusEntry,
    grid: &(impl NMinusOneHeadroom + ?Sized),
) -> Result<Score, TierError> {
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

pub fn tier_sla_gap_with_grid(
    entry: &CorpusEntry,
    grid: &(impl NMinusOneHeadroom + ?Sized),
) -> Result<Option<Gap>, TierError> {
    let tier = classify(entry)?;
    Gap::from_score(entry, tier, conformance(entry, grid)?)
}

fn required_capacity_mw(entry: &CorpusEntry) -> Option<f64> {
    entry
        .quantities
        .iter()
        .find(|quantity| quantity.unit.eq_ignore_ascii_case("MW"))
        .map(|quantity| quantity.value)
}

#[cfg(test)]
mod tests {
    use super::*;
    use pylon_contract::{corpus::Quantity, scoring::Dimension};
    use pylon_network::{Bus, Grid, Line};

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
