//! Incident lane-capacity input for maritime tier conformance.

use thiserror::Error;

/// Sum of the incident lane ratings at a named port, in TEU.
pub trait IncidentCapacity {
    fn incident_capacity_teu(&self, port_id: &str) -> Result<f64, NetworkError>;
}

#[derive(Debug, Error, PartialEq)]
pub enum NetworkError {
    #[error("port id already exists: {0}")]
    DuplicatePort(String),
    #[error("lane id already exists: {0}")]
    DuplicateLane(String),
    #[error("unknown port id: {0}")]
    UnknownPort(String),
    #[error("lane capacity_teu must be positive for {lane_id}: {capacity_teu}")]
    NonPositiveCapacity { lane_id: String, capacity_teu: f64 },
}
