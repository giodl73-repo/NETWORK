//! Value and graph-query contracts shared by DRAIN analysis crates.

use serde::{Deserialize, Serialize};

pub mod corpus;
pub mod scoring;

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

/// The provenance status of corpus and analysis evidence.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum EvidenceLabel {
    Estimated,
    Cited,
    Validated,
    Provisional,
}

/// The service tier used to select an SLA.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Tier {
    T1,
    T2,
    T3,
    T4,
}

impl Tier {
    pub fn label(&self) -> &'static str {
        match self {
            Tier::T1 => "T1",
            Tier::T2 => "T2",
            Tier::T3 => "T3",
            Tier::T4 => "T4",
        }
    }
}

/// A recorded shortfall against the capacity required for a service tier.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TierSlaGap {
    pub entry_id: String,
    pub tier: Tier,
    pub required_mgd: f64,
    pub observed_mgd: f64,
    pub label: EvidenceLabel,
}
