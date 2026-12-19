//! Recorded dimension scores, rubric data, and the scorer interface.

use crate::corpus::CorpusEntry;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Dimension {
    Dim01,
    Dim02,
    Dim03,
    Dim04,
    Dim05,
    Dim06,
    Dim07,
    Dim08,
    Dim09,
    Dim10,
    Dim11,
    Dim12,
    Dim13,
}

impl Dimension {
    /// Stable textual code for the dimension, e.g. `DIM-01`.
    pub fn code(&self) -> &'static str {
        match self {
            Dimension::Dim01 => "DIM-01",
            Dimension::Dim02 => "DIM-02",
            Dimension::Dim03 => "DIM-03",
            Dimension::Dim04 => "DIM-04",
            Dimension::Dim05 => "DIM-05",
            Dimension::Dim06 => "DIM-06",
            Dimension::Dim07 => "DIM-07",
            Dimension::Dim08 => "DIM-08",
            Dimension::Dim09 => "DIM-09",
            Dimension::Dim10 => "DIM-10",
            Dimension::Dim11 => "DIM-11",
            Dimension::Dim12 => "DIM-12",
            Dimension::Dim13 => "DIM-13",
        }
    }

    /// All thirteen dimensions, in canonical order.
    pub fn all() -> [Dimension; 13] {
        [
            Dimension::Dim01,
            Dimension::Dim02,
            Dimension::Dim03,
            Dimension::Dim04,
            Dimension::Dim05,
            Dimension::Dim06,
            Dimension::Dim07,
            Dimension::Dim08,
            Dimension::Dim09,
            Dimension::Dim10,
            Dimension::Dim11,
            Dimension::Dim12,
            Dimension::Dim13,
        ]
    }
}

/// A bounded score in the inclusive range `0.0..=10.0`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Score(f64);

impl Score {
    const MIN: f64 = 0.0;
    const MAX: f64 = 10.0;

    /// Construct a `Score`, returning `None` if `value` is outside `0.0..=10.0`.
    pub fn new(value: f64) -> Option<Score> {
        if !(Self::MIN..=Self::MAX).contains(&value) {
            None
        } else {
            Some(Score(value))
        }
    }

    /// Construct a `Score`, clamping `value` into `0.0..=10.0`.
    pub fn clamped(value: f64) -> Score {
        Score(value.clamp(Self::MIN, Self::MAX))
    }

    /// The underlying floating-point value.
    pub fn value(&self) -> f64 {
        self.0
    }
}

/// A weighted rubric over the scoring dimensions.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Rubric {
    pub version: String,
    pub weights: BTreeMap<Dimension, f64>,
}

impl Rubric {
    /// The provisional `v0` rubric: every dimension weighted equally at `1.0`.
    pub fn v0() -> Rubric {
        let mut weights = BTreeMap::new();
        for dimension in Dimension::all() {
            weights.insert(dimension, 1.0);
        }
        Rubric {
            version: "v0".to_string(),
            weights,
        }
    }

    /// A short, human-readable explanation of the rubric.
    pub fn rationale(&self) -> &'static str {
        "Provisional v0 rubric: all thirteen dimensions weighted equally."
    }
}

/// Produces a `Score` for a given corpus entry and dimension.
pub trait DimensionScorer {
    fn score(&self, entry: &CorpusEntry, dimension: Dimension) -> Score;
}

/// Interpret a stored provisional score, defaulting a missing value to zero.
pub fn stored_provisional_score(entry: &CorpusEntry, dimension: Dimension) -> Score {
    let raw = entry.scores.get(dimension.code()).copied().unwrap_or(0.0);
    Score::clamped(raw)
}
