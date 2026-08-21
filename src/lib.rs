//! Exact structural admission for finite, product-neutral scheduling bases.
//!
//! An [`AcceptedBasis`] is structurally complete under the WP-001 contract. It
//! is not a feasibility, preference, safety, allocation, or operational result.

#![forbid(unsafe_code)]

mod admission;
mod error;
mod exact;
mod model;

pub use admission::{AcceptedBasis, admit};
pub use error::{
    AdmissionCode, AdmissionOutcome, AdmissionStage, Diagnostic, Rejection, RejectionKind,
};
pub use exact::{Duration, ExactQuantity, HalfOpenInterval, Scale, Tick};
pub use model::{
    Applicability, ArtifactHeader, ArtifactKind, ArtifactRef, AuthorizationAction,
    AuthorizationDecision, BasisDeclaration, BasisDimension, ComparisonRole, Constraint,
    ConstraintCategory, ConstraintFamily, ContractVersion, EntityId, FiniteExpansion,
    NeutralAlternative, NeutralOperation, NeutralRequest, NeutralResource, OperationRequirement,
    OwnerId, PayloadPosture, PolicyDeclaration, ProfileDeclaration, RedistributionPosture,
    RevisionId, ScenarioDraft, SourceClass, SourceRecord, StructuralLimits, TimeDomain,
    ValidatedText,
};
