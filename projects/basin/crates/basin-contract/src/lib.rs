use serde::{Deserialize, Serialize};

/// Typed hydrologic basis for a conveyance rating (REQ-007): is the capacity
/// stated against firm yield (drought-of-record) or an average year?
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum HydroBasis {
    FirmYield,
    AverageYear,
}
