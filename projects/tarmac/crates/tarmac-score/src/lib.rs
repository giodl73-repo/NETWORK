use tarmac_contract::{corpus::CorpusEntry, scoring::stored_provisional_score};

pub use tarmac_contract::scoring::{Dimension, DimensionScorer, Rubric, Score};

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
    fn score_new_rejects_above_range() {
        assert!(Score::new(10.5).is_none());
    }

    #[test]
    fn score_new_rejects_below_range() {
        assert!(Score::new(-0.5).is_none());
    }

    #[test]
    fn score_new_accepts_in_range() {
        let score = Score::new(7.5).unwrap();
        assert_eq!(score.value(), 7.5);
    }

    #[test]
    fn score_clamped_maps_out_of_range() {
        assert_eq!(Score::clamped(15.0).value(), 10.0);
        assert_eq!(Score::clamped(-3.0).value(), 0.0);
    }

    #[test]
    fn rubric_v0_is_complete() {
        let rubric = Rubric::v0();
        assert_eq!(rubric.version, "v0");
        for dimension in Dimension::all() {
            assert_eq!(rubric.weights.get(&dimension).copied(), Some(1.0));
        }
        assert_eq!(rubric.weights.len(), 13);
        assert!(!rubric.rationale().is_empty());
    }

    #[test]
    fn provisional_scorer_reads_present_dimension() {
        let mut entry = CorpusEntry::default();
        entry.scores.insert("DIM-01".to_string(), 4.0);
        let scorer = ProvisionalScorer::default();
        let score = scorer.score(&entry, Dimension::Dim01);
        assert_eq!(score.value(), 4.0);
    }

    #[test]
    fn provisional_scorer_defaults_when_absent() {
        let entry = CorpusEntry::default();
        let scorer = ProvisionalScorer::default();
        let score = scorer.score(&entry, Dimension::Dim02);
        assert_eq!(score.value(), 0.0);
    }

    #[test]
    fn provisional_scorer_bounds_out_of_range() {
        let mut entry = CorpusEntry::default();
        entry.scores.insert("DIM-03".to_string(), 42.0);
        let scorer = ProvisionalScorer::default();
        let score = scorer.score(&entry, Dimension::Dim03);
        assert_eq!(score.value(), 10.0);
    }
}
