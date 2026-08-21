use crate::EntityId;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum AdmissionStage {
    LeafValue,
    Contract,
    Custody,
    Identity,
    Limits,
    ExactBasis,
    Applicability,
    Structure,
    Completeness,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
#[non_exhaustive]
pub enum AdmissionCode {
    EmptyText,
    TextTooLong,
    InvalidTextCharacter,
    ZeroDuration,
    ZeroScale,
    EmptyInterval,
    NumericOverflow,
    ContractMismatch,
    ArtifactKindMismatch,
    MissingSourceMetadata,
    ProhibitedPayload,
    MissingAuthorization,
    AuthorizationDenied,
    ConflictingAuthorization,
    DuplicateIdentity,
    DuplicateRevision,
    DuplicateParentBond,
    UnresolvedReference,
    ParentCycle,
    StructuralLimitExceeded,
    HorizonMismatch,
    MissingTransformationReceipt,
    MissingExpansionReceipt,
    MissingBasisDimension,
    DuplicateBasisDimension,
    MissingApplicableRevision,
    MissingProfile,
    DuplicateProfile,
    CategoryMismatch,
    UnsupportedConstraint,
    EmptyReferenceSet,
    DuplicateOrder,
    RelationshipMismatch,
    MissingOperation,
    MissingResource,
    QuantityDimensionMismatch,
    CapacityProfileInvalid,
    ConstraintPayloadMismatch,
    PolicyOwnerMismatch,
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct Diagnostic {
    stage: AdmissionStage,
    code: AdmissionCode,
    subject: Option<EntityId>,
}

impl Diagnostic {
    #[must_use]
    pub const fn stage(&self) -> AdmissionStage {
        self.stage
    }

    #[must_use]
    pub const fn code(&self) -> AdmissionCode {
        self.code
    }

    #[must_use]
    pub fn subject(&self) -> Option<&EntityId> {
        self.subject.as_ref()
    }

    #[must_use]
    pub(crate) const fn new(
        stage: AdmissionStage,
        code: AdmissionCode,
        subject: Option<EntityId>,
    ) -> Self {
        Self {
            stage,
            code,
            subject,
        }
    }

    #[must_use]
    pub(crate) const fn leaf(code: AdmissionCode) -> Self {
        Self::new(AdmissionStage::LeafValue, code, None)
    }

    #[must_use]
    pub(crate) const fn numeric_overflow() -> Self {
        Self::leaf(AdmissionCode::NumericOverflow)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RejectionKind {
    Invalid,
    Unsupported,
    Denied,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Rejection {
    kind: RejectionKind,
    diagnostics: Vec<Diagnostic>,
}

impl Rejection {
    #[must_use]
    pub const fn kind(&self) -> RejectionKind {
        self.kind
    }

    #[must_use]
    pub fn diagnostics(&self) -> &[Diagnostic] {
        &self.diagnostics
    }

    pub(crate) fn from_diagnostics(mut diagnostics: Vec<Diagnostic>) -> Self {
        diagnostics.sort();
        diagnostics.dedup();
        let kind = classify(&diagnostics);
        Self { kind, diagnostics }
    }
}

fn classify(diagnostics: &[Diagnostic]) -> RejectionKind {
    if diagnostics.iter().any(is_denied) {
        RejectionKind::Denied
    } else if diagnostics.iter().any(is_unsupported) {
        RejectionKind::Unsupported
    } else {
        RejectionKind::Invalid
    }
}

fn is_denied(diagnostic: &Diagnostic) -> bool {
    matches!(
        diagnostic.code,
        AdmissionCode::MissingAuthorization
            | AdmissionCode::AuthorizationDenied
            | AdmissionCode::ConflictingAuthorization
    )
}

fn is_unsupported(diagnostic: &Diagnostic) -> bool {
    diagnostic.code == AdmissionCode::UnsupportedConstraint
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AdmissionOutcome {
    Accepted(Box<crate::AcceptedBasis>),
    Rejected(Rejection),
}
