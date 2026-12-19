use std::fmt;

use serde::{Deserialize, Serialize};

pub mod capacity;
pub mod corpus;
pub mod scoring;
pub mod tier;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DemandBasis {
    PeakSeason,
    Average,
}

impl DemandBasis {
    pub fn key(self) -> &'static str {
        match self {
            Self::PeakSeason => "peak-season",
            Self::Average => "average",
        }
    }
}

impl fmt::Display for DemandBasis {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.key())
    }
}
