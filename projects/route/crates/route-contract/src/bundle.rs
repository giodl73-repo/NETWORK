//! Service bundle identity, membership, and validation status.

#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
pub struct SegmentBundle {
    pub segment_bundle_id: String,
    pub bundle_role: String,
    pub member_segment_ids: Vec<String>,
    pub stitch_group_ids: Vec<String>,
    pub current_tiers: Vec<String>,
    pub current_zone_ids: Vec<String>,
    pub route_labels: Vec<String>,
    pub state_scope: Vec<String>,
    pub evidence_state_scope: Vec<String>,
    pub geometry_state_scope: Vec<String>,
    pub bundle_aliases: Vec<String>,
    pub source_artifacts: Vec<String>,
    pub registry_actions: Vec<String>,
    pub validation_statuses: Vec<String>,
    pub bundle_status: BundleStatus,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum BundleStatus {
    BundleReady,
    BundleReview,
    InvalidSingleSegmentBundle,
    MissingMembers,
    NeedsStitchedMembers,
    NeedsStopChain,
    NeedsTerminalStop,
}

impl BundleStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::BundleReady => "bundle-ready",
            Self::BundleReview => "bundle-review",
            Self::InvalidSingleSegmentBundle => "invalid-single-segment-bundle",
            Self::MissingMembers => "missing-members",
            Self::NeedsStitchedMembers => "needs-stitched-members",
            Self::NeedsStopChain => "needs-stop-chain",
            Self::NeedsTerminalStop => "needs-terminal-stop",
        }
    }

    pub fn validation_status(self) -> &'static str {
        if self == Self::BundleReady {
            "pass"
        } else {
            "review"
        }
    }

    pub fn from_label(label: &str) -> Self {
        match label {
            "bundle-ready" => Self::BundleReady,
            "invalid-single-segment-bundle" => Self::InvalidSingleSegmentBundle,
            "missing-members" => Self::MissingMembers,
            "needs-stitched-members" => Self::NeedsStitchedMembers,
            "needs-stop-chain" => Self::NeedsStopChain,
            "needs-terminal-stop" => Self::NeedsTerminalStop,
            _ => Self::BundleReview,
        }
    }
}
