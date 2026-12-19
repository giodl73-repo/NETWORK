//! SLATE corpus, scoring, and service-gap contracts.

pub mod corpus;
pub mod scoring;
pub mod tier;

/// Read the number of connections at a named school.
pub trait SchoolDegree {
    fn degree(&self, id: &str) -> Option<usize>;
}
