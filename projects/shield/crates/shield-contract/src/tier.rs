//! Shared service tiers and recorded bed-capacity shortfalls.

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
    pub fn label(&self) -> &'static str {
        match self {
            Tier::T1 => "T1",
            Tier::T2 => "T2",
            Tier::T3 => "T3",
            Tier::T4 => "T4",
        }
    }
}

/// Provisional service-level agreement targets for a tier.
/// Reported gap between a tier's required bed capacity and observed beds.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TierSlaGap {
    pub entry_id: String,
    pub tier: Tier,
    pub required_beds: f64,
    pub observed_beds: f64,
    pub label: EvidenceLabel,
}
