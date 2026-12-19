//! PACKET corpus, scoring, and recorded service-gap contracts.

pub mod corpus;
pub mod scoring;
pub mod tier;

/// Read the number of connections at a named network node.
pub trait NodeDegree {
    fn degree(&self, id: &str) -> Option<usize>;
}
