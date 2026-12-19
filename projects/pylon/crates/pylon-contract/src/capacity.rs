//! Grid capacity query used by PYLON tier conformance.

use thiserror::Error;

/// Read the N-1 headroom in MW at a named bus.
pub trait NMinusOneHeadroom {
    fn n_minus_1_headroom_mw(&self, bus_id: &str) -> Result<f64, GridError>;
}

#[derive(Debug, Error, PartialEq)]
pub enum GridError {
    #[error("bus id already exists: {0}")]
    DuplicateBus(String),
    #[error("line id already exists: {0}")]
    DuplicateLine(String),
    #[error("unknown bus id: {0}")]
    UnknownBus(String),
    #[error("line capacity must be positive for {line_id}: {capacity_mw}")]
    NonPositiveCapacity { line_id: String, capacity_mw: f64 },
}
