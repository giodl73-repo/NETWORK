use slate_contract::{corpus::CorpusEntry, scoring::stored_provisional_score};

pub use slate_contract::scoring::{Dimension, DimensionScorer, Rubric, Score};

/// A baseline scorer that reads precomputed scores from a corpus entry.
#[derive(Clone, Debug)]
pub struct ProvisionalScorer {
    pub rubric: Rubric,
}

impl Default for ProvisionalScorer {
    fn default() -> Self {
        ProvisionalScorer {
            rubric: Rubric::v0(),
        }
    }
}

impl DimensionScorer for ProvisionalScorer {
    fn score(&self, entry: &CorpusEntry, dimension: Dimension) -> Score {
        stored_provisional_score(entry, dimension)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn score_new_rejects_above_max() {
        assert!(Score::new(10.000_1).is_none());
    }

    #[test]
    fn score_new_rejects_below_min() {
        assert!(Score::new(-0.000_1).is_none());
    }

    #[test]
    fn score_new_accepts_in_range() {
        assert!(Score::new(0.0).is_some());
        assert!(Score::new(10.0).is_some());
        let mid = Score::new(5.5).unwrap();
        assert_eq!(mid.value(), 5.5);
    }

    #[test]
    fn score_clamped_maps_out_of_range() {
        assert_eq!(Score::clamped(-3.0).value(), 0.0);
        assert_eq!(Score::clamped(42.0).value(), 10.0);
        assert_eq!(Score::clamped(7.25).value(), 7.25);
    }

    #[test]
    fn rubric_v0_has_expected_shape() {
        let rubric = Rubric::v0();
        assert_eq!(rubric.version, "v0");
        for dimension in Dimension::all() {
            assert_eq!(rubric.weights.get(&dimension), Some(&1.0));
        }
        assert_eq!(rubric.weights.len(), 13);
        assert!(!rubric.rationale().is_empty());
    }

    #[test]
    fn provisional_scorer_reads_present_score() {
        let mut entry = CorpusEntry::default();
        entry
            .scores
            .insert(Dimension::Dim03.code().to_string(), 6.5);

        let scorer = ProvisionalScorer::default();
        let score = scorer.score(&entry, Dimension::Dim03);
        assert_eq!(score.value(), 6.5);
    }

    #[test]
    fn provisional_scorer_defaults_absent_to_zero() {
        let entry = CorpusEntry::default();
        let scorer = ProvisionalScorer::default();
        let score = scorer.score(&entry, Dimension::Dim07);
        assert_eq!(score.value(), 0.0);
    }

    #[test]
    fn provisional_scorer_bounds_out_of_range_values() {
        let mut entry = CorpusEntry::default();
        entry
            .scores
            .insert(Dimension::Dim01.code().to_string(), 99.0);

        let scorer = ProvisionalScorer::default();
        let score = scorer.score(&entry, Dimension::Dim01);
        assert_eq!(score.value(), 10.0);
    }
}
