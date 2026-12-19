use packet_contract::{corpus::CorpusEntry, scoring::stored_provisional_score};

pub use packet_contract::scoring::{Dimension, DimensionScorer, Rubric, Score};

/// A scorer that reads raw values from a corpus entry's `scores` map.
///
/// The scores it produces are provisional: they are derived directly from
/// recorded values and clamped into range, without further calibration.
#[derive(Clone, Debug)]
pub struct ProvisionalScorer {
    pub rubric: Rubric,
}

impl DimensionScorer for ProvisionalScorer {
    fn score(&self, entry: &CorpusEntry, dimension: Dimension) -> Score {
        stored_provisional_score(entry, dimension)
    }
}

impl Default for ProvisionalScorer {
    fn default() -> Self {
        ProvisionalScorer {
            rubric: Rubric::v0(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn score_new_enforces_bounds() {
        assert!(Score::new(10.5).is_none());
        assert!(Score::new(-0.5).is_none());
        let inside = Score::new(5.0).unwrap();
        assert_eq!(inside.value(), 5.0);
    }

    #[test]
    fn score_clamped_maps_into_range() {
        assert_eq!(Score::clamped(11.0).value(), 10.0);
        assert_eq!(Score::clamped(-1.0).value(), 0.0);
        assert_eq!(Score::clamped(7.5).value(), 7.5);
    }

    #[test]
    fn rubric_v0_is_complete() {
        let rubric = Rubric::v0();
        assert_eq!(rubric.version, "v0");
        for dimension in Dimension::all() {
            assert_eq!(rubric.weights.get(&dimension).copied(), Some(1.0));
        }
        assert!(!rubric.rationale().is_empty());
    }

    #[test]
    fn provisional_scorer_reads_bounded_score() {
        let scorer = ProvisionalScorer::default();
        let mut entry = CorpusEntry::default();
        entry
            .scores
            .insert(Dimension::Dim01.code().to_string(), 12.0);
        let score = scorer.score(&entry, Dimension::Dim01);
        assert_eq!(score.value(), 10.0);
    }

    #[test]
    fn provisional_scorer_defaults_absent_dimension_to_zero() {
        let scorer = ProvisionalScorer::default();
        let entry = CorpusEntry::default();
        let score = scorer.score(&entry, Dimension::Dim07);
        assert_eq!(score.value(), 0.0);
    }
}
