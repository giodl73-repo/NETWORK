//! Shared SHIELD corpus, scoring, and service-gap contracts.

pub mod corpus;
pub mod scoring;
pub mod tier;

/// Read the number of connections at a named facility.
pub trait FacilityDegree {
    fn degree(&self, id: &str) -> Option<usize>;
}
