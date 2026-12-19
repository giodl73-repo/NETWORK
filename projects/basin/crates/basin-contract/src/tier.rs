//! Shared tier labels and DIM-13 evidence records.

use crate::{
    capacity::NetworkError,
    corpus::CorpusEntry,
    scoring::{Dimension, Score, ScoreError},
};
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Tier {
    T1,
    T2,
    T3,
    T4,
}

impl Tier {
    pub const ALL: [Self; 4] = [Self::T1, Self::T2, Self::T3, Self::T4];

    pub fn key(self) -> &'static str {
        match self {
            Self::T1 => "T1",
            Self::T2 => "T2",
            Self::T3 => "T3",
            Self::T4 => "T4",
        }
    }

    pub fn parse(value: &str) -> Result<Self, TierError> {
        match value.trim().to_ascii_uppercase().as_str() {
            "T1" => Ok(Self::T1),
            "T2" => Ok(Self::T2),
            "T3" => Ok(Self::T3),
            "T4" => Ok(Self::T4),
            other => Err(TierError::UnknownTier(other.to_string())),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Gap {
    pub entry_id: String,
    pub tier: Tier,
    pub dimension: Dimension,
    pub score: Score,
    pub reason: String,
    pub basis: String,
}

pub fn classify(entry: &CorpusEntry) -> Result<Tier, TierError> {
    let tier = entry.tier.as_deref().ok_or(TierError::MissingTier)?;
    Tier::parse(tier)
}

/// Read the stored DIM-13 result and project its tier-SLA gap, if any.
pub fn tier_sla_gap(entry: &CorpusEntry) -> Result<Option<Gap>, TierError> {
    let tier = classify(entry)?;
    let Some(raw_score) = entry.scores.get(Dimension::Dim13.key()).copied() else {
        return Ok(None);
    };
    Gap::from_score(entry, tier, Score::new(raw_score)?)
}

impl Gap {
    /// Build a gap record from a validated DIM-13 score and its tier.
    pub fn from_score(
        entry: &CorpusEntry,
        tier: Tier,
        score: Score,
    ) -> Result<Option<Self>, TierError> {
        if score.value() >= 10.0 {
            return Ok(None);
        }

        Ok(Some(Self {
            entry_id: entry.id.clone().ok_or(TierError::MissingEntryIdForGap)?,
            tier,
            dimension: Dimension::Dim13,
            score,
            reason: "DIM-13 score below full tier-SLA conformance".to_string(),
            basis: "tier SLA evaluated against redundant firm-yield (AF) basis".to_string(),
        }))
    }
}

#[derive(Debug, Error, PartialEq)]
pub enum TierError {
    #[error("missing tier")]
    MissingTier,
    #[error("unknown tier: {0}")]
    UnknownTier(String),
    #[error("missing AF capacity quantity")]
    MissingCapacityAf,
    #[error("missing terminus for tier-SLA conformance")]
    MissingTerminus,
    #[error("missing entry id for tier-SLA gap")]
    MissingEntryIdForGap,
    #[error(transparent)]
    Network(#[from] NetworkError),
    #[error(transparent)]
    Score(#[from] ScoreError),
}
