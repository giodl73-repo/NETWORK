//! Read boundary for tier conformance against redundant conveyance capacity.

use thiserror::Error;

/// Incident capacity in acre-feet remaining after loss of the largest
/// incident conveyance at the named node.
pub trait RedundantCapacity {
    fn redundant_capacity_af(&self, node_id: &str) -> Result<f64, NetworkError>;
}

#[derive(Debug, Error, PartialEq)]
pub enum NetworkError {
    #[error("node id already exists: {0}")]
    DuplicateNode(String),
    #[error("conveyance id already exists: {0}")]
    DuplicateConveyance(String),
    #[error("unknown node id: {0}")]
    UnknownNode(String),
    #[error("conveyance capacity_af must be positive for {conveyance_id}: {capacity_af}")]
    NonPositiveCapacity {
        conveyance_id: String,
        capacity_af: f64,
    },
}
