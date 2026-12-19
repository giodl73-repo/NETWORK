use drain_contract::{corpus::CorpusEntry, scoring::stored_provisional_score};
pub use drain_contract::{
    scoring::{Dimension, DimensionScorer, Rubric},
    Score,
};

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
    fn score_new_rejects_out_of_range() {
        assert!(Score::new(10.5).is_none());
        assert!(Score::new(-0.1).is_none());
        assert!(Score::new(5.0).is_some());
        assert!(Score::new(0.0).is_some());
        assert!(Score::new(10.0).is_some());
    }

    #[test]
    fn score_clamped_maps_into_range() {
        assert_eq!(Score::clamped(-3.0).value(), 0.0);
        assert_eq!(Score::clamped(42.0).value(), 10.0);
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
    fn provisional_scorer_reads_scores_with_default() {
        let mut entry = CorpusEntry::default();
        entry
            .scores
            .insert(Dimension::Dim01.code().to_string(), 6.0);
        entry
            .scores
            .insert(Dimension::Dim02.code().to_string(), 99.0);

        let scorer = ProvisionalScorer::default();

        let present = scorer.score(&entry, Dimension::Dim01);
        assert_eq!(present.value(), 6.0);

        let clamped = scorer.score(&entry, Dimension::Dim02);
        assert_eq!(clamped.value(), 10.0);

        let absent = scorer.score(&entry, Dimension::Dim03);
        assert_eq!(absent.value(), 0.0);
    }
}
