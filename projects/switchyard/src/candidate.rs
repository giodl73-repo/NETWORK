use crate::{ArtifactRef, Tick};

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct CheckerContractVersion(u16);

impl CheckerContractVersion {
    pub const WP002: Self = Self(2);
    #[must_use]
    pub const fn new(value: u16) -> Self {
        Self(value)
    }
    #[must_use]
    pub const fn get(self) -> u16 {
        self.0
    }
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct AlternativeSelection {
    request: ArtifactRef,
    alternative: ArtifactRef,
}

impl AlternativeSelection {
    #[must_use]
    pub const fn new(request: ArtifactRef, alternative: ArtifactRef) -> Self {
        Self {
            request,
            alternative,
        }
    }
    #[must_use]
    pub const fn request(&self) -> &ArtifactRef {
        &self.request
    }
    #[must_use]
    pub const fn alternative(&self) -> &ArtifactRef {
        &self.alternative
    }
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct OperationPlacement {
    operation: ArtifactRef,
    start: Tick,
}

impl OperationPlacement {
    #[must_use]
    pub const fn new(operation: ArtifactRef, start: Tick) -> Self {
        Self { operation, start }
    }
    #[must_use]
    pub const fn operation(&self) -> &ArtifactRef {
        &self.operation
    }
    #[must_use]
    pub const fn start(&self) -> Tick {
        self.start
    }
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct RequirementAssignment {
    requirement: ArtifactRef,
    resource: ArtifactRef,
}

impl RequirementAssignment {
    #[must_use]
    pub const fn new(requirement: ArtifactRef, resource: ArtifactRef) -> Self {
        Self {
            requirement,
            resource,
        }
    }
    #[must_use]
    pub const fn requirement(&self) -> &ArtifactRef {
        &self.requirement
    }
    #[must_use]
    pub const fn resource(&self) -> &ArtifactRef {
        &self.resource
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Candidate {
    reference: ArtifactRef,
    basis: ArtifactRef,
    basis_artifacts: Vec<ArtifactRef>,
    checker_contract: CheckerContractVersion,
    selections: Vec<AlternativeSelection>,
    placements: Vec<OperationPlacement>,
    assignments: Vec<RequirementAssignment>,
}

impl Candidate {
    #[must_use]
    pub const fn new(
        reference: ArtifactRef,
        basis: ArtifactRef,
        basis_artifacts: Vec<ArtifactRef>,
        checker_contract: CheckerContractVersion,
        selections: Vec<AlternativeSelection>,
        placements: Vec<OperationPlacement>,
        assignments: Vec<RequirementAssignment>,
    ) -> Self {
        Self {
            reference,
            basis,
            basis_artifacts,
            checker_contract,
            selections,
            placements,
            assignments,
        }
    }
    #[must_use]
    pub const fn reference(&self) -> &ArtifactRef {
        &self.reference
    }
    #[must_use]
    pub const fn basis(&self) -> &ArtifactRef {
        &self.basis
    }
    #[must_use]
    pub fn basis_artifacts(&self) -> &[ArtifactRef] {
        &self.basis_artifacts
    }
    #[must_use]
    pub const fn checker_contract(&self) -> CheckerContractVersion {
        self.checker_contract
    }
    #[must_use]
    pub fn selections(&self) -> &[AlternativeSelection] {
        &self.selections
    }
    #[must_use]
    pub fn placements(&self) -> &[OperationPlacement] {
        &self.placements
    }
    #[must_use]
    pub fn assignments(&self) -> &[RequirementAssignment] {
        &self.assignments
    }

    pub(crate) fn normalized(&self) -> Self {
        let mut value = self.clone();
        value.selections.sort();
        value.placements.sort();
        value.assignments.sort();
        value
    }
}
