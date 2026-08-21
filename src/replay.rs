use crate::{AcceptedBasis, Candidate, CheckerContractVersion, EvaluationResult};

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum ReplayRelation {
    Identical,
    ChangedCandidate,
    StaleBasis,
    IncompatibleChecker,
    Unavailable,
}

#[must_use]
pub fn classify_replay(
    prior: &EvaluationResult,
    basis: &AcceptedBasis,
    candidate: &Candidate,
) -> ReplayRelation {
    if prior.checker_contract() != CheckerContractVersion::WP002
        || candidate.checker_contract() != CheckerContractVersion::WP002
    {
        ReplayRelation::IncompatibleChecker
    } else if prior.basis() != basis.scenario_reference()
        || candidate.basis() != basis.scenario_reference()
        || prior.basis_artifacts() != basis.artifact_order()
        || candidate.basis_artifacts() != basis.artifact_order()
    {
        ReplayRelation::StaleBasis
    } else if prior.candidate_snapshot() != &candidate.normalized() {
        ReplayRelation::ChangedCandidate
    } else {
        ReplayRelation::Identical
    }
}

#[must_use]
pub fn classify_optional_replay(
    prior: Option<&EvaluationResult>,
    basis: &AcceptedBasis,
    candidate: &Candidate,
) -> ReplayRelation {
    prior.map_or(ReplayRelation::Unavailable, |available| {
        classify_replay(available, basis, candidate)
    })
}
