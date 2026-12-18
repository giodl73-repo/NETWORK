//! Value and graph-query contracts shared by DRAIN analysis crates.

use serde::{Deserialize, Serialize};

/// Read access to the number of connections at a wastewater network node.
pub trait NodeDegree {
    /// Return the degree of the identified node, or None if it is absent.
    fn degree(&self, id: &str) -> Option<usize>;
}

/// A dimension score on the DRAIN rubric's zero-to-ten scale.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Score(f64);

impl Score {
    pub fn new(value: f64) -> Option<Score> {
        if (0.0..=10.0).contains(&value) {
            Some(Score(value))
        } else {
            None
        }
    }

    pub fn clamped(value: f64) -> Score {
        Score(value.clamp(0.0, 10.0))
    }

    pub fn value(&self) -> f64 {
        self.0
    }
}
