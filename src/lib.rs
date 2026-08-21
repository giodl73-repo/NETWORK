//! Exact structural admission for finite, product-neutral scheduling bases.
//!
//! An [`AcceptedBasis`] is structurally complete under the WP-001 contract. It
//! is not a feasibility, preference, safety, allocation, or operational result.

#![forbid(unsafe_code)]

mod admission;
mod candidate;
mod checker;
mod error;
mod exact;
mod model;
mod outcome;
mod replay;

pub use admission::{AcceptedBasis, admit};
pub use candidate::{
    AlternativeSelection, Candidate, CheckerContractVersion, OperationPlacement,
    RequirementAssignment,
};
pub use checker::{check_candidate, check_candidate_with_probe};
pub use error::{
    AdmissionCode, AdmissionOutcome, AdmissionStage, Diagnostic, Rejection, RejectionKind,
};
pub use exact::{Duration, ExactQuantity, HalfOpenInterval, Scale, Tick};
pub use model::{
    Applicability, ArtifactHeader, ArtifactKind, ArtifactRef, AuthorizationAction,
    AuthorizationDecision, BasisDeclaration, BasisDimension, CapacitySegment, ComparisonRole,
    Constraint, ConstraintCategory, ConstraintFamily, ConstraintSemantics, ContractVersion,
    EntityId, FiniteExpansion, NeutralAlternative, NeutralOperation, NeutralRequest,
    NeutralResource, OperationRequirement, OwnerId, PayloadPosture, PolicyDeclaration,
    ProfileDeclaration, RedistributionPosture, RevisionId, ScenarioDraft, SourceClass,
    SourceRecord, StructuralLimits, TimeDomain, ValidatedText,
};
pub use outcome::{
    AuthorityPosture, CancellationProbe, CheckedRule, Checkpoint, CustodyPosture,
    EvaluationAssumption, EvaluationCode, EvaluationDiagnostic, EvaluationLimits,
    EvaluationPosture, EvaluationResult, LimitError, NoCancellation, ObjectivePosture,
    PrimaryOutcome, Qualification, Violation, ViolationFamily,
};
pub use replay::{ReplayRelation, classify_optional_replay, classify_replay};
