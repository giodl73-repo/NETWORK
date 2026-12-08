use crate::{ArtifactRef, Candidate, CheckerContractVersion, ExactQuantity, HalfOpenInterval};

pub const MAX_SELECTIONS: usize = 100_000;
pub const MAX_PLACEMENTS: usize = 100_000;
pub const MAX_ASSIGNMENTS: usize = 100_000;
pub const MAX_CAPACITY_SEGMENTS: usize = 100_000;
pub const MAX_CHECKED_ITEMS: usize = 1_000_000;
pub const MAX_SWEEP_EVENTS: usize = 1_000_000;
pub const MAX_VIOLATIONS: usize = 100_000;
pub const MAX_VIOLATION_REFERENCES: usize = 64;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LimitError {
    Zero,
    AboveAbsolute,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct EvaluationLimits {
    selections: usize,
    placements: usize,
    assignments: usize,
    capacity_segments: usize,
    checked_items: usize,
    sweep_events: usize,
    violations: usize,
}

impl EvaluationLimits {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        selections: usize,
        placements: usize,
        assignments: usize,
        capacity_segments: usize,
        checked_items: usize,
        sweep_events: usize,
        violations: usize,
    ) -> Result<Self, LimitError> {
        let values = [
            selections,
            placements,
            assignments,
            capacity_segments,
            checked_items,
            sweep_events,
            violations,
        ];
        if values.contains(&0) {
            return Err(LimitError::Zero);
        }
        let maxima = [
            MAX_SELECTIONS,
            MAX_PLACEMENTS,
            MAX_ASSIGNMENTS,
            MAX_CAPACITY_SEGMENTS,
            MAX_CHECKED_ITEMS,
            MAX_SWEEP_EVENTS,
            MAX_VIOLATIONS,
        ];
        if values.iter().zip(maxima).any(|(value, max)| *value > max) {
            return Err(LimitError::AboveAbsolute);
        }
        Ok(Self {
            selections,
            placements,
            assignments,
            capacity_segments,
            checked_items,
            sweep_events,
            violations,
        })
    }
    #[must_use]
    pub const fn maximum() -> Self {
        Self {
            selections: MAX_SELECTIONS,
            placements: MAX_PLACEMENTS,
            assignments: MAX_ASSIGNMENTS,
            capacity_segments: MAX_CAPACITY_SEGMENTS,
            checked_items: MAX_CHECKED_ITEMS,
            sweep_events: MAX_SWEEP_EVENTS,
            violations: MAX_VIOLATIONS,
        }
    }
    #[must_use]
    pub const fn selections(self) -> usize {
        self.selections
    }
    #[must_use]
    pub const fn placements(self) -> usize {
        self.placements
    }
    #[must_use]
    pub const fn assignments(self) -> usize {
        self.assignments
    }
    #[must_use]
    pub const fn capacity_segments(self) -> usize {
        self.capacity_segments
    }
    #[must_use]
    pub const fn checked_items(self) -> usize {
        self.checked_items
    }
    #[must_use]
    pub const fn sweep_events(self) -> usize {
        self.sweep_events
    }
    #[must_use]
    pub const fn violations(self) -> usize {
        self.violations
    }
}

impl Default for EvaluationLimits {
    fn default() -> Self {
        Self::maximum()
    }
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum PrimaryOutcome {
    FeasibleCandidate,
    CandidateViolatesConstraints,
    InvalidInputOrModel,
    IncompleteEvaluation,
    InternalFailure,
    StaleResult,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum EvaluationCode {
    WrongArtifactKind,
    DuplicateSelection,
    MissingSelection,
    UnknownSelection,
    DuplicatePlacement,
    MissingPlacement,
    UnknownPlacement,
    DuplicateAssignment,
    MissingAssignment,
    UnknownAssignment,
    IneligibleResource,
    UnsupportedConstraintSemantics,
    NumericRange,
    LimitReached,
    Cancelled,
    InternalInvariant,
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct EvaluationDiagnostic {
    code: EvaluationCode,
    subject: Option<ArtifactRef>,
}

impl EvaluationDiagnostic {
    #[must_use]
    pub const fn code(&self) -> EvaluationCode {
        self.code
    }
    #[must_use]
    pub const fn subject(&self) -> Option<&ArtifactRef> {
        self.subject.as_ref()
    }
    pub(crate) const fn new(code: EvaluationCode, subject: Option<ArtifactRef>) -> Self {
        Self { code, subject }
    }
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum ViolationFamily {
    DomainRange,
    Precedence,
    TimeWindow,
    ExclusiveResource,
    CumulativeResource,
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct Violation {
    family: ViolationFamily,
    constraint: ArtifactRef,
    references: Vec<ArtifactRef>,
    region: Option<HalfOpenInterval>,
    observed: Option<ExactQuantity>,
    limit: Option<ExactQuantity>,
}

impl Violation {
    #[must_use]
    pub const fn family(&self) -> ViolationFamily {
        self.family
    }
    #[must_use]
    pub const fn constraint(&self) -> &ArtifactRef {
        &self.constraint
    }
    #[must_use]
    pub fn references(&self) -> &[ArtifactRef] {
        &self.references
    }
    #[must_use]
    pub const fn region(&self) -> Option<HalfOpenInterval> {
        self.region
    }
    #[must_use]
    pub const fn observed(&self) -> Option<&ExactQuantity> {
        self.observed.as_ref()
    }
    #[must_use]
    pub const fn limit(&self) -> Option<&ExactQuantity> {
        self.limit.as_ref()
    }
    pub(crate) fn new(
        family: ViolationFamily,
        constraint: ArtifactRef,
        mut references: Vec<ArtifactRef>,
        region: Option<HalfOpenInterval>,
        observed: Option<ExactQuantity>,
        limit: Option<ExactQuantity>,
    ) -> Self {
        references.sort();
        references.dedup();
        references.truncate(MAX_VIOLATION_REFERENCES);
        Self {
            family,
            constraint,
            references,
            region,
            observed,
            limit,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum CheckedRule {
    CandidateStructure,
    DomainRange,
    Selection,
    Precedence,
    TimeWindow,
    ExclusiveResource,
    CumulativeResource,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum EvaluationAssumption {
    ExactArithmetic,
    HalfOpenIntervals,
    NonPreemptiveOperations,
    AuthorizedHardFamiliesOnly,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum EvaluationPosture {
    QualifiedCandidateTruth,
    Unqualified,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum ObjectivePosture {
    NotEvaluated,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum CustodyPosture {
    InheritedFromAcceptedBasis,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum AuthorityPosture {
    AnalyticalOnlyNoOperationalAuthority,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Qualification {
    checked_rules: Vec<CheckedRule>,
    checked_constraints: Vec<ArtifactRef>,
    assumptions: Vec<EvaluationAssumption>,
}

impl Qualification {
    #[must_use]
    pub fn checked_rules(&self) -> &[CheckedRule] {
        &self.checked_rules
    }
    #[must_use]
    pub fn checked_constraints(&self) -> &[ArtifactRef] {
        &self.checked_constraints
    }
    #[must_use]
    pub fn assumptions(&self) -> &[EvaluationAssumption] {
        &self.assumptions
    }
    pub(crate) fn new(mut rules: Vec<CheckedRule>, mut constraints: Vec<ArtifactRef>) -> Self {
        rules.sort();
        rules.dedup();
        constraints.sort();
        constraints.dedup();
        Self {
            checked_rules: rules,
            checked_constraints: constraints,
            assumptions: vec![
                EvaluationAssumption::ExactArithmetic,
                EvaluationAssumption::HalfOpenIntervals,
                EvaluationAssumption::NonPreemptiveOperations,
                EvaluationAssumption::AuthorizedHardFamiliesOnly,
            ],
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EvaluationResult {
    primary: PrimaryOutcome,
    candidate: Candidate,
    basis: ArtifactRef,
    basis_artifacts: Vec<ArtifactRef>,
    checker_contract: CheckerContractVersion,
    limits: EvaluationLimits,
    evaluation_posture: EvaluationPosture,
    objective_posture: ObjectivePosture,
    custody_posture: CustodyPosture,
    authority_posture: AuthorityPosture,
    assumptions: Vec<EvaluationAssumption>,
    qualification: Option<Qualification>,
    violations: Vec<Violation>,
    diagnostics: Vec<EvaluationDiagnostic>,
}

impl EvaluationResult {
    #[must_use]
    pub const fn primary(&self) -> PrimaryOutcome {
        self.primary
    }
    #[must_use]
    pub const fn candidate(&self) -> &ArtifactRef {
        self.candidate.reference()
    }
    #[must_use]
    pub const fn candidate_snapshot(&self) -> &Candidate {
        &self.candidate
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
    pub const fn limits(&self) -> EvaluationLimits {
        self.limits
    }
    #[must_use]
    pub const fn evaluation_posture(&self) -> EvaluationPosture {
        self.evaluation_posture
    }
    #[must_use]
    pub const fn objective_posture(&self) -> ObjectivePosture {
        self.objective_posture
    }
    #[must_use]
    pub const fn custody_posture(&self) -> CustodyPosture {
        self.custody_posture
    }
    #[must_use]
    pub const fn authority_posture(&self) -> AuthorityPosture {
        self.authority_posture
    }
    #[must_use]
    pub fn assumptions(&self) -> &[EvaluationAssumption] {
        &self.assumptions
    }
    #[must_use]
    pub const fn qualification(&self) -> Option<&Qualification> {
        self.qualification.as_ref()
    }
    #[must_use]
    pub fn violations(&self) -> &[Violation] {
        &self.violations
    }
    #[must_use]
    pub fn diagnostics(&self) -> &[EvaluationDiagnostic] {
        &self.diagnostics
    }
    // One exhaustive constructor keeps every immutable evidence bond visible
    // at the single result-formation boundary.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn new(
        primary: PrimaryOutcome,
        candidate: Candidate,
        basis: ArtifactRef,
        basis_artifacts: Vec<ArtifactRef>,
        checker_contract: CheckerContractVersion,
        limits: EvaluationLimits,
        qualification: Option<Qualification>,
        mut violations: Vec<Violation>,
        mut diagnostics: Vec<EvaluationDiagnostic>,
    ) -> Self {
        let evaluation_posture = if qualification.is_some() {
            EvaluationPosture::QualifiedCandidateTruth
        } else {
            EvaluationPosture::Unqualified
        };
        violations.sort();
        violations.dedup();
        diagnostics.sort();
        diagnostics.dedup();
        Self {
            primary,
            candidate,
            basis,
            basis_artifacts,
            checker_contract,
            limits,
            evaluation_posture,
            objective_posture: ObjectivePosture::NotEvaluated,
            custody_posture: CustodyPosture::InheritedFromAcceptedBasis,
            authority_posture: AuthorityPosture::AnalyticalOnlyNoOperationalAuthority,
            assumptions: vec![
                EvaluationAssumption::ExactArithmetic,
                EvaluationAssumption::HalfOpenIntervals,
                EvaluationAssumption::NonPreemptiveOperations,
                EvaluationAssumption::AuthorizedHardFamiliesOnly,
            ],
            qualification,
            violations,
            diagnostics,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Checkpoint {
    AfterStructure,
    BeforeFamily(CheckedRule),
    PeriodicCandidateRecord,
    PeriodicSweepEvent,
    AfterFamily(CheckedRule),
    BeforeResultBond,
    AfterResultBond,
}

pub trait CancellationProbe {
    fn is_cancelled(&self, checkpoint: Checkpoint, ordinal: usize) -> bool;
}

#[derive(Clone, Copy, Debug, Default)]
pub struct NoCancellation;

impl CancellationProbe for NoCancellation {
    fn is_cancelled(&self, _checkpoint: Checkpoint, _ordinal: usize) -> bool {
        false
    }
}
