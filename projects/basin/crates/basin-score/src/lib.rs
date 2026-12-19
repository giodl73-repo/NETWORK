use basin_contract::corpus::CorpusEntry;

pub use basin_contract::scoring::{Dimension, Rubric, Score, ScoreError};

pub trait DimensionScorer {
    fn score(&self, entry: &CorpusEntry, dimension: Dimension) -> Result<Score, ScoreError>;
}

#[derive(Clone, Debug, PartialEq)]
pub struct StoredScoreScorer {
    fallback: Score,
}

impl StoredScoreScorer {
    pub fn new(fallback: Score) -> Self {
        Self { fallback }
    }
}

impl Default for StoredScoreScorer {
    fn default() -> Self {
        Self {
            fallback: Score::new(0.0).expect("zero is a valid score"),
        }
    }
}

impl DimensionScorer for StoredScoreScorer {
    fn score(&self, entry: &CorpusEntry, dimension: Dimension) -> Result<Score, ScoreError> {
        entry
            .scores
            .get(dimension.key())
            .copied()
            .map_or(Ok(self.fallback), Score::new)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn score_bounds_accept_zero_and_ten() {
        assert_eq!(Score::new(0.0).expect("zero valid").value(), 0.0);
        assert_eq!(Score::new(10.0).expect("ten valid").value(), 10.0);
    }

    #[test]
    fn score_bounds_reject_out_of_range_and_nan() {
        assert_eq!(Score::new(-0.1), Err(ScoreError::OutOfRange(-0.1)));
        assert_eq!(Score::new(10.1), Err(ScoreError::OutOfRange(10.1)));
        assert!(
            matches!(Score::new(f64::NAN), Err(ScoreError::OutOfRange(value)) if value.is_nan())
        );
    }

    #[test]
    fn default_rubric_v0_has_all_dimensions_and_rationale() {
        let rubric = Rubric::default_v0();

        assert_eq!(rubric.version, "v0");
        assert!(rubric.rationale.contains("no calibration claim"));
        assert_eq!(rubric.weights.len(), 13);
        assert_eq!(rubric.weight(Dimension::Dim13), Some(1.0));
    }

    #[test]
    fn stored_score_scorer_reads_dimension_key_from_corpus_entry() {
        let mut entry = CorpusEntry::default();
        entry.scores.insert("DIM-03".to_string(), 7.5);

        let scorer = StoredScoreScorer::default();

        assert_eq!(
            scorer
                .score(&entry, Dimension::Dim03)
                .expect("stored score valid")
                .value(),
            7.5
        );
        assert_eq!(
            scorer
                .score(&entry, Dimension::Dim04)
                .expect("fallback score valid")
                .value(),
            0.0
        );
    }

    #[test]
    fn stored_score_scorer_rejects_invalid_entry_score() {
        let mut entry = CorpusEntry::default();
        entry.scores.insert("DIM-01".to_string(), 12.0);

        let scorer = StoredScoreScorer::default();

        assert_eq!(
            scorer.score(&entry, Dimension::Dim01),
            Err(ScoreError::OutOfRange(12.0))
        );
    }
}
