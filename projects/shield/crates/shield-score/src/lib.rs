use shield_contract::{corpus::CorpusEntry, scoring::stored_provisional_score};

pub use shield_contract::scoring::{Dimension, DimensionScorer, Rubric, Score};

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
    fn score_new_rejects_above_ten() {
        assert!(Score::new(10.5).is_none());
    }

    #[test]
    fn score_new_rejects_below_zero() {
        assert!(Score::new(-0.5).is_none());
    }

    #[test]
    fn score_new_accepts_in_range() {
        let score = Score::new(5.0).unwrap();
        assert_eq!(score.value(), 5.0);
    }

    #[test]
    fn score_clamped_maps_out_of_range() {
        assert_eq!(Score::clamped(-3.0).value(), 0.0);
        assert_eq!(Score::clamped(42.0).value(), 10.0);
        assert_eq!(Score::clamped(7.5).value(), 7.5);
    }

    #[test]
    fn rubric_v0_has_expected_shape() {
        let rubric = Rubric::v0();
        assert_eq!(rubric.version, "v0");
        for dimension in Dimension::all() {
            assert_eq!(rubric.weights.get(&dimension), Some(&1.0));
        }
        assert!(!rubric.rationale().is_empty());
    }

    #[test]
    fn provisional_scorer_reads_score_from_entry() {
        let mut entry = CorpusEntry::default();
        entry.scores.insert("DIM-01".to_string(), 6.0);

        let scorer = ProvisionalScorer::default();
        assert_eq!(scorer.score(&entry, Dimension::Dim01).value(), 6.0);
    }

    #[test]
    fn provisional_scorer_defaults_missing_dimension_to_zero() {
        let entry = CorpusEntry::default();
        let scorer = ProvisionalScorer::default();
        assert_eq!(scorer.score(&entry, Dimension::Dim02).value(), 0.0);
    }
}
