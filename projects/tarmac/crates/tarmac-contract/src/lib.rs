//! Shared TARMAC corpus, scoring, and service-gap contracts.

pub mod corpus;
pub mod scoring;
pub mod tier;

/// Read the number of connections at a named airport.
pub trait AirportDegree {
    fn degree(&self, id: &str) -> Option<usize>;
}
