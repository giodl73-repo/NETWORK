//! Shared service tiers and recorded seat shortfalls.

use crate::corpus::EvidenceLabel;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Tier {
    T1,
    T2,
    T3,
    T4,
}

impl Tier {
    /// Returns a stable, human-readable label for the tier.
    pub fn label(&self) -> &'static str {
        match self {
            Tier::T1 => "T1",
            Tier::T2 => "T2",
            Tier::T3 => "T3",
            Tier::T4 => "T4",
        }
    }
}

/// Service-level agreement targets for a tier.
/// Reported gap between an entry's observed seats and its tier's required capacity.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TierSlaGap {
    pub entry_id: String,
    pub tier: Tier,
    pub required_seats: f64,
    pub observed_seats: f64,
    pub label: EvidenceLabel,
}
