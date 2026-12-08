use crate::{
    AdmissionCode, AdmissionStage, Diagnostic, Duration, ExactQuantity, HalfOpenInterval, Scale,
};

pub const MAX_TEXT_BYTES: usize = 256;
pub const ABSOLUTE_ENTITY_LIMIT: usize = 100_000;

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct ValidatedText(String);

impl ValidatedText {
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<&str> for ValidatedText {
    type Error = Diagnostic;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        validate_text(value)?;
        Ok(Self(value.to_owned()))
    }
}

impl TryFrom<String> for ValidatedText {
    type Error = Diagnostic;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        validate_text(&value)?;
        Ok(Self(value))
    }
}

fn validate_text(value: &str) -> Result<(), Diagnostic> {
    if value.is_empty() {
        return Err(Diagnostic::leaf(AdmissionCode::EmptyText));
    }
    if value.len() > MAX_TEXT_BYTES {
        return Err(Diagnostic::leaf(AdmissionCode::TextTooLong));
    }
    if !value.bytes().all(is_allowed_text_byte) {
        return Err(Diagnostic::leaf(AdmissionCode::InvalidTextCharacter));
    }
    Ok(())
}

const fn is_allowed_text_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b':' | b'/' | b'@')
}

macro_rules! text_id {
    ($name:ident) => {
        #[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
        pub struct $name(ValidatedText);

        impl $name {
            pub fn new(
                value: impl TryInto<ValidatedText, Error = Diagnostic>,
            ) -> Result<Self, Diagnostic> {
                Ok(Self(value.try_into()?))
            }

            #[must_use]
            pub fn as_str(&self) -> &str {
                self.0.as_str()
            }
        }
    };
}

text_id!(OwnerId);
text_id!(RevisionId);

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct EntityId {
    owner: OwnerId,
    namespace: ValidatedText,
    local: ValidatedText,
}

impl EntityId {
    pub fn new(
        owner: OwnerId,
        namespace: impl TryInto<ValidatedText, Error = Diagnostic>,
        local: impl TryInto<ValidatedText, Error = Diagnostic>,
    ) -> Result<Self, Diagnostic> {
        Ok(Self {
            owner,
            namespace: namespace.try_into()?,
            local: local.try_into()?,
        })
    }

    #[must_use]
    pub const fn owner(&self) -> &OwnerId {
        &self.owner
    }

    #[must_use]
    pub fn namespace(&self) -> &str {
        self.namespace.as_str()
    }

    #[must_use]
    pub fn local(&self) -> &str {
        self.local.as_str()
    }
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum ArtifactKind {
    Scenario,
    TimeDomain,
    TransformationReceipt,
    ExpansionReceipt,
    Source,
    Authorization,
    Request,
    Operation,
    Alternative,
    Resource,
    Requirement,
    Constraint,
    ServiceProfile,
    Policy,
    Objective,
    Accessibility,
    ServiceValue,
    Resilience,
    Disruption,
    EvaluationConfiguration,
    Provenance,
    Candidate,
    EvaluationResult,
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct ArtifactRef {
    id: EntityId,
    revision: RevisionId,
    kind: ArtifactKind,
}

impl ArtifactRef {
    #[must_use]
    pub const fn new(id: EntityId, revision: RevisionId, kind: ArtifactKind) -> Self {
        Self { id, revision, kind }
    }

    #[must_use]
    pub const fn id(&self) -> &EntityId {
        &self.id
    }

    #[must_use]
    pub const fn revision(&self) -> &RevisionId {
        &self.revision
    }

    #[must_use]
    pub const fn kind(&self) -> ArtifactKind {
        self.kind
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ArtifactHeader {
    reference: ArtifactRef,
    parents: Vec<ArtifactRef>,
}

impl ArtifactHeader {
    #[must_use]
    pub fn new(reference: ArtifactRef, parents: Vec<ArtifactRef>) -> Self {
        Self { reference, parents }
    }

    #[must_use]
    pub const fn reference(&self) -> &ArtifactRef {
        &self.reference
    }

    #[must_use]
    pub fn parents(&self) -> &[ArtifactRef] {
        &self.parents
    }

    pub(crate) fn normalize(&mut self) {
        self.parents.sort();
    }
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct ContractVersion(u16);

impl ContractVersion {
    pub const WP001: Self = Self(1);

    #[must_use]
    pub const fn new(value: u16) -> Self {
        Self(value)
    }

    #[must_use]
    pub const fn get(self) -> u16 {
        self.0
    }
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum BasisDimension {
    Request,
    ResourceCapacity,
    Rule,
    Objective,
    ServiceProfile,
    Accessibility,
    NetworkPolicy,
    ServiceValue,
    Resilience,
    Disruption,
    EvaluationConfiguration,
    Provenance,
}

impl BasisDimension {
    pub const ALL: [Self; 12] = [
        Self::Request,
        Self::ResourceCapacity,
        Self::Rule,
        Self::Objective,
        Self::ServiceProfile,
        Self::Accessibility,
        Self::NetworkPolicy,
        Self::ServiceValue,
        Self::Resilience,
        Self::Disruption,
        Self::EvaluationConfiguration,
        Self::Provenance,
    ];
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Applicability {
    Applicable(Vec<ArtifactRef>),
    NotApplicable {
        owner: OwnerId,
        rationale: ValidatedText,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BasisDeclaration {
    dimension: BasisDimension,
    applicability: Applicability,
}

impl BasisDeclaration {
    #[must_use]
    pub const fn new(dimension: BasisDimension, applicability: Applicability) -> Self {
        Self {
            dimension,
            applicability,
        }
    }

    #[must_use]
    pub const fn dimension(&self) -> BasisDimension {
        self.dimension
    }

    #[must_use]
    pub const fn applicability(&self) -> &Applicability {
        &self.applicability
    }

    pub(crate) fn normalize(&mut self) {
        if let Applicability::Applicable(items) = &mut self.applicability {
            items.sort();
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum ComparisonRole {
    Primary,
    Comparator,
    Context,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProfileDeclaration {
    header: ArtifactHeader,
    covered_period: HalfOpenInterval,
    role: ComparisonRole,
}

impl ProfileDeclaration {
    pub fn new(
        header: ArtifactHeader,
        covered_period: HalfOpenInterval,
        role: ComparisonRole,
    ) -> Result<Self, Diagnostic> {
        require_kind(&header, ArtifactKind::ServiceProfile)?;
        Ok(Self {
            header,
            covered_period,
            role,
        })
    }

    #[must_use]
    pub const fn header(&self) -> &ArtifactHeader {
        &self.header
    }

    #[must_use]
    pub const fn covered_period(&self) -> HalfOpenInterval {
        self.covered_period
    }

    #[must_use]
    pub const fn role(&self) -> ComparisonRole {
        self.role
    }
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum SourceClass {
    Synthetic,
    Public,
    Licensed,
    Restricted,
    PointerOnly,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum RedistributionPosture {
    NotApplicable,
    Permitted,
    Prohibited,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum PayloadPosture {
    None,
    RepositoryFixture,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SourceRecord {
    header: ArtifactHeader,
    class: SourceClass,
    pointer: Option<ValidatedText>,
    citation: Option<ValidatedText>,
    license: Option<ValidatedText>,
    redistribution: RedistributionPosture,
    payload: PayloadPosture,
}

impl SourceRecord {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        header: ArtifactHeader,
        class: SourceClass,
        pointer: Option<ValidatedText>,
        citation: Option<ValidatedText>,
        license: Option<ValidatedText>,
        redistribution: RedistributionPosture,
        payload: PayloadPosture,
    ) -> Result<Self, Diagnostic> {
        require_kind(&header, ArtifactKind::Source)?;
        Ok(Self {
            header,
            class,
            pointer,
            citation,
            license,
            redistribution,
            payload,
        })
    }

    #[must_use]
    pub const fn header(&self) -> &ArtifactHeader {
        &self.header
    }

    #[must_use]
    pub const fn class(&self) -> SourceClass {
        self.class
    }

    #[must_use]
    pub const fn pointer(&self) -> Option<&ValidatedText> {
        self.pointer.as_ref()
    }

    #[must_use]
    pub const fn citation(&self) -> Option<&ValidatedText> {
        self.citation.as_ref()
    }

    #[must_use]
    pub const fn license(&self) -> Option<&ValidatedText> {
        self.license.as_ref()
    }

    #[must_use]
    pub const fn redistribution(&self) -> RedistributionPosture {
        self.redistribution
    }

    #[must_use]
    pub const fn payload(&self) -> PayloadPosture {
        self.payload
    }
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum AuthorizationAction {
    Allow,
    Deny,
    NotApplicable,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AuthorizationDecision {
    header: ArtifactHeader,
    source: ArtifactRef,
    purpose: ValidatedText,
    audience: ValidatedText,
    action: AuthorizationAction,
}

impl AuthorizationDecision {
    pub fn new(
        header: ArtifactHeader,
        source: ArtifactRef,
        purpose: ValidatedText,
        audience: ValidatedText,
        action: AuthorizationAction,
    ) -> Result<Self, Diagnostic> {
        require_kind(&header, ArtifactKind::Authorization)?;
        Ok(Self {
            header,
            source,
            purpose,
            audience,
            action,
        })
    }

    #[must_use]
    pub const fn header(&self) -> &ArtifactHeader {
        &self.header
    }

    #[must_use]
    pub const fn source(&self) -> &ArtifactRef {
        &self.source
    }

    #[must_use]
    pub fn purpose(&self) -> &str {
        self.purpose.as_str()
    }

    #[must_use]
    pub fn audience(&self) -> &str {
        self.audience.as_str()
    }

    #[must_use]
    pub const fn action(&self) -> AuthorizationAction {
        self.action
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FiniteExpansion {
    required: bool,
    receipt: Option<ArtifactRef>,
}

impl FiniteExpansion {
    #[must_use]
    pub const fn new(required: bool, receipt: Option<ArtifactRef>) -> Self {
        Self { required, receipt }
    }

    #[must_use]
    pub const fn required(&self) -> bool {
        self.required
    }

    #[must_use]
    pub const fn receipt(&self) -> Option<&ArtifactRef> {
        self.receipt.as_ref()
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TimeDomain {
    header: ArtifactHeader,
    source_domain: ArtifactRef,
    transformation_receipt: ArtifactRef,
    origin: ValidatedText,
    tick_scale: Scale,
    horizon: HalfOpenInterval,
    expansion: FiniteExpansion,
}

impl TimeDomain {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        header: ArtifactHeader,
        source_domain: ArtifactRef,
        transformation_receipt: ArtifactRef,
        origin: ValidatedText,
        tick_scale: Scale,
        horizon: HalfOpenInterval,
        expansion: FiniteExpansion,
    ) -> Result<Self, Diagnostic> {
        require_kind(&header, ArtifactKind::TimeDomain)?;
        Ok(Self {
            header,
            source_domain,
            transformation_receipt,
            origin,
            tick_scale,
            horizon,
            expansion,
        })
    }

    #[must_use]
    pub const fn header(&self) -> &ArtifactHeader {
        &self.header
    }
    #[must_use]
    pub const fn source_domain(&self) -> &ArtifactRef {
        &self.source_domain
    }
    #[must_use]
    pub const fn transformation_receipt(&self) -> &ArtifactRef {
        &self.transformation_receipt
    }
    #[must_use]
    pub fn origin(&self) -> &str {
        self.origin.as_str()
    }
    #[must_use]
    pub const fn tick_scale(&self) -> Scale {
        self.tick_scale
    }
    #[must_use]
    pub const fn horizon(&self) -> HalfOpenInterval {
        self.horizon
    }
    #[must_use]
    pub const fn expansion(&self) -> &FiniteExpansion {
        &self.expansion
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NeutralRequest {
    header: ArtifactHeader,
}

impl NeutralRequest {
    pub fn new(header: ArtifactHeader) -> Result<Self, Diagnostic> {
        require_kind(&header, ArtifactKind::Request)?;
        Ok(Self { header })
    }
    #[must_use]
    pub const fn header(&self) -> &ArtifactHeader {
        &self.header
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NeutralOperation {
    header: ArtifactHeader,
    request: ArtifactRef,
    order: u32,
    duration: Duration,
    allowed_window: HalfOpenInterval,
}

impl NeutralOperation {
    pub fn new(
        header: ArtifactHeader,
        request: ArtifactRef,
        order: u32,
        duration: Duration,
        allowed_window: HalfOpenInterval,
    ) -> Result<Self, Diagnostic> {
        require_kind(&header, ArtifactKind::Operation)?;
        Ok(Self {
            header,
            request,
            order,
            duration,
            allowed_window,
        })
    }
    #[must_use]
    pub const fn header(&self) -> &ArtifactHeader {
        &self.header
    }
    #[must_use]
    pub const fn request(&self) -> &ArtifactRef {
        &self.request
    }
    #[must_use]
    pub const fn order(&self) -> u32 {
        self.order
    }
    #[must_use]
    pub const fn duration(&self) -> Duration {
        self.duration
    }
    #[must_use]
    pub const fn allowed_window(&self) -> HalfOpenInterval {
        self.allowed_window
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NeutralAlternative {
    header: ArtifactHeader,
    request: ArtifactRef,
    ordered_operations: Vec<ArtifactRef>,
}

impl NeutralAlternative {
    pub fn new(
        header: ArtifactHeader,
        request: ArtifactRef,
        ordered_operations: Vec<ArtifactRef>,
    ) -> Result<Self, Diagnostic> {
        require_kind(&header, ArtifactKind::Alternative)?;
        Ok(Self {
            header,
            request,
            ordered_operations,
        })
    }
    #[must_use]
    pub const fn header(&self) -> &ArtifactHeader {
        &self.header
    }
    #[must_use]
    pub const fn request(&self) -> &ArtifactRef {
        &self.request
    }
    #[must_use]
    pub fn ordered_operations(&self) -> &[ArtifactRef] {
        &self.ordered_operations
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NeutralResource {
    header: ArtifactHeader,
    capacity: ExactQuantity,
    capacity_segments: Vec<CapacitySegment>,
}

impl NeutralResource {
    pub fn new(header: ArtifactHeader, capacity: ExactQuantity) -> Result<Self, Diagnostic> {
        require_kind(&header, ArtifactKind::Resource)?;
        Ok(Self {
            header,
            capacity,
            capacity_segments: Vec::new(),
        })
    }

    pub fn with_capacity_profile(
        header: ArtifactHeader,
        capacity_segments: Vec<CapacitySegment>,
    ) -> Result<Self, Diagnostic> {
        require_kind(&header, ArtifactKind::Resource)?;
        let capacity = capacity_segments
            .first()
            .ok_or_else(|| Diagnostic::leaf(AdmissionCode::EmptyReferenceSet))?
            .capacity
            .clone();
        Ok(Self {
            header,
            capacity,
            capacity_segments,
        })
    }
    #[must_use]
    pub const fn header(&self) -> &ArtifactHeader {
        &self.header
    }
    #[must_use]
    pub const fn capacity(&self) -> &ExactQuantity {
        &self.capacity
    }
    #[must_use]
    pub fn capacity_segments(&self) -> &[CapacitySegment] {
        &self.capacity_segments
    }

    pub(crate) fn normalize(&mut self, horizon: HalfOpenInterval) {
        self.header.normalize();
        if self.capacity_segments.is_empty() {
            self.capacity_segments
                .push(CapacitySegment::new(horizon, self.capacity.clone()));
        }
        self.capacity_segments.sort();
    }
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct CapacitySegment {
    interval: HalfOpenInterval,
    capacity: ExactQuantity,
}

impl CapacitySegment {
    #[must_use]
    pub const fn new(interval: HalfOpenInterval, capacity: ExactQuantity) -> Self {
        Self { interval, capacity }
    }
    #[must_use]
    pub const fn interval(&self) -> HalfOpenInterval {
        self.interval
    }
    #[must_use]
    pub const fn capacity(&self) -> &ExactQuantity {
        &self.capacity
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OperationRequirement {
    header: ArtifactHeader,
    operation: ArtifactRef,
    eligible_resources: Vec<ArtifactRef>,
    demand: ExactQuantity,
}

impl OperationRequirement {
    pub fn new(
        header: ArtifactHeader,
        operation: ArtifactRef,
        eligible_resources: Vec<ArtifactRef>,
        demand: ExactQuantity,
    ) -> Result<Self, Diagnostic> {
        require_kind(&header, ArtifactKind::Requirement)?;
        Ok(Self {
            header,
            operation,
            eligible_resources,
            demand,
        })
    }
    #[must_use]
    pub const fn header(&self) -> &ArtifactHeader {
        &self.header
    }
    #[must_use]
    pub const fn operation(&self) -> &ArtifactRef {
        &self.operation
    }
    #[must_use]
    pub fn eligible_resources(&self) -> &[ArtifactRef] {
        &self.eligible_resources
    }
    #[must_use]
    pub const fn demand(&self) -> &ExactQuantity {
        &self.demand
    }
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum ConstraintCategory {
    Hard,
    Protected,
    Soft,
    Objective,
    Relaxation,
    Uncertainty,
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum ConstraintFamily {
    DomainRange,
    Selection,
    Precedence,
    TimeWindow,
    ExclusiveResource,
    CumulativeResource,
    WindowQuota,
    CoupledChoice,
    Guarded,
    ProtectedObligation,
    Unsupported(ValidatedText),
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum ConstraintSemantics {
    DomainRange {
        operation: ArtifactRef,
    },
    Selection {
        request: ArtifactRef,
    },
    Precedence {
        before: ArtifactRef,
        after: ArtifactRef,
        minimum_lag: u64,
    },
    TimeWindow {
        operation: ArtifactRef,
    },
    ExclusiveResource {
        resource: ArtifactRef,
        separation: u64,
    },
    CumulativeResource {
        resource: ArtifactRef,
    },
}

impl ConstraintSemantics {
    #[must_use]
    pub const fn family(&self) -> ConstraintFamily {
        match self {
            Self::DomainRange { .. } => ConstraintFamily::DomainRange,
            Self::Selection { .. } => ConstraintFamily::Selection,
            Self::Precedence { .. } => ConstraintFamily::Precedence,
            Self::TimeWindow { .. } => ConstraintFamily::TimeWindow,
            Self::ExclusiveResource { .. } => ConstraintFamily::ExclusiveResource,
            Self::CumulativeResource { .. } => ConstraintFamily::CumulativeResource,
        }
    }

    #[must_use]
    pub fn references(&self) -> Vec<ArtifactRef> {
        match self {
            Self::DomainRange { operation } | Self::TimeWindow { operation } => {
                vec![operation.clone()]
            }
            Self::Selection { request } => vec![request.clone()],
            Self::Precedence { before, after, .. } => vec![before.clone(), after.clone()],
            Self::ExclusiveResource { resource, .. } | Self::CumulativeResource { resource } => {
                vec![resource.clone()]
            }
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Constraint {
    header: ArtifactHeader,
    category: ConstraintCategory,
    family: ConstraintFamily,
    references: Vec<ArtifactRef>,
    semantics: Option<ConstraintSemantics>,
}

impl Constraint {
    pub fn new(
        header: ArtifactHeader,
        category: ConstraintCategory,
        family: ConstraintFamily,
        references: Vec<ArtifactRef>,
    ) -> Result<Self, Diagnostic> {
        require_kind(&header, ArtifactKind::Constraint)?;
        Ok(Self {
            header,
            category,
            family,
            references,
            semantics: None,
        })
    }
    pub fn typed(
        header: ArtifactHeader,
        category: ConstraintCategory,
        semantics: ConstraintSemantics,
    ) -> Result<Self, Diagnostic> {
        require_kind(&header, ArtifactKind::Constraint)?;
        let family = semantics.family();
        let references = semantics.references();
        Ok(Self {
            header,
            category,
            family,
            references,
            semantics: Some(semantics),
        })
    }
    #[must_use]
    pub const fn header(&self) -> &ArtifactHeader {
        &self.header
    }
    #[must_use]
    pub const fn category(&self) -> ConstraintCategory {
        self.category
    }
    #[must_use]
    pub const fn family(&self) -> &ConstraintFamily {
        &self.family
    }
    #[must_use]
    pub fn references(&self) -> &[ArtifactRef] {
        &self.references
    }
    #[must_use]
    pub const fn semantics(&self) -> Option<&ConstraintSemantics> {
        self.semantics.as_ref()
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PolicyDeclaration {
    header: ArtifactHeader,
    owner: OwnerId,
}

impl PolicyDeclaration {
    pub fn new(header: ArtifactHeader, owner: OwnerId) -> Result<Self, Diagnostic> {
        require_kind(&header, ArtifactKind::Policy)?;
        Ok(Self { header, owner })
    }
    #[must_use]
    pub const fn header(&self) -> &ArtifactHeader {
        &self.header
    }
    #[must_use]
    pub const fn owner(&self) -> &OwnerId {
        &self.owner
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct StructuralLimits {
    max_artifacts: usize,
    max_parent_bonds: usize,
    max_references_per_record: usize,
}

impl StructuralLimits {
    pub fn new(
        max_artifacts: usize,
        max_parent_bonds: usize,
        max_references_per_record: usize,
    ) -> Result<Self, Diagnostic> {
        let values = [max_artifacts, max_parent_bonds, max_references_per_record];
        if values.contains(&0) || values.iter().any(|value| *value > ABSOLUTE_ENTITY_LIMIT) {
            return Err(Diagnostic::new(
                AdmissionStage::Limits,
                AdmissionCode::StructuralLimitExceeded,
                None,
            ));
        }
        Ok(Self {
            max_artifacts,
            max_parent_bonds,
            max_references_per_record,
        })
    }
    #[must_use]
    pub const fn max_artifacts(self) -> usize {
        self.max_artifacts
    }
    #[must_use]
    pub const fn max_parent_bonds(self) -> usize {
        self.max_parent_bonds
    }
    #[must_use]
    pub const fn max_references_per_record(self) -> usize {
        self.max_references_per_record
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ScenarioDraft {
    pub(crate) contract: ContractVersion,
    pub(crate) header: ArtifactHeader,
    pub(crate) purpose: ValidatedText,
    pub(crate) audience: ValidatedText,
    pub(crate) time_domain: TimeDomain,
    pub(crate) limits: StructuralLimits,
    pub(crate) basis_artifacts: Vec<ArtifactHeader>,
    pub(crate) basis: Vec<BasisDeclaration>,
    pub(crate) profiles: Vec<ProfileDeclaration>,
    pub(crate) sources: Vec<SourceRecord>,
    pub(crate) authorizations: Vec<AuthorizationDecision>,
    pub(crate) requests: Vec<NeutralRequest>,
    pub(crate) operations: Vec<NeutralOperation>,
    pub(crate) alternatives: Vec<NeutralAlternative>,
    pub(crate) resources: Vec<NeutralResource>,
    pub(crate) requirements: Vec<OperationRequirement>,
    pub(crate) constraints: Vec<Constraint>,
    pub(crate) policies: Vec<PolicyDeclaration>,
}

impl ScenarioDraft {
    pub fn new(
        contract: ContractVersion,
        header: ArtifactHeader,
        purpose: ValidatedText,
        audience: ValidatedText,
        time_domain: TimeDomain,
        limits: StructuralLimits,
    ) -> Result<Self, Diagnostic> {
        require_kind(&header, ArtifactKind::Scenario)?;
        Ok(Self {
            contract,
            header,
            purpose,
            audience,
            time_domain,
            limits,
            basis_artifacts: Vec::new(),
            basis: Vec::new(),
            profiles: Vec::new(),
            sources: Vec::new(),
            authorizations: Vec::new(),
            requests: Vec::new(),
            operations: Vec::new(),
            alternatives: Vec::new(),
            resources: Vec::new(),
            requirements: Vec::new(),
            constraints: Vec::new(),
            policies: Vec::new(),
        })
    }

    pub fn add_basis_artifact(&mut self, value: ArtifactHeader) {
        self.basis_artifacts.push(value);
    }
    pub fn add_basis_declaration(&mut self, value: BasisDeclaration) {
        self.basis.push(value);
    }
    #[must_use]
    pub fn add_applicable_revision(
        &mut self,
        dimension: BasisDimension,
        reference: ArtifactRef,
    ) -> bool {
        let Some(declaration) = self
            .basis
            .iter_mut()
            .find(|item| item.dimension == dimension)
        else {
            return false;
        };
        let Applicability::Applicable(references) = &mut declaration.applicability else {
            return false;
        };
        references.push(reference);
        true
    }
    pub fn add_profile(&mut self, value: ProfileDeclaration) {
        self.profiles.push(value);
    }
    pub fn add_source(&mut self, value: SourceRecord) {
        self.sources.push(value);
    }
    pub fn add_authorization(&mut self, value: AuthorizationDecision) {
        self.authorizations.push(value);
    }
    pub fn add_request(&mut self, value: NeutralRequest) {
        self.requests.push(value);
    }
    pub fn add_operation(&mut self, value: NeutralOperation) {
        self.operations.push(value);
    }
    pub fn add_alternative(&mut self, value: NeutralAlternative) {
        self.alternatives.push(value);
    }
    pub fn add_resource(&mut self, value: NeutralResource) {
        self.resources.push(value);
    }
    pub fn add_requirement(&mut self, value: OperationRequirement) {
        self.requirements.push(value);
    }
    pub fn add_constraint(&mut self, value: Constraint) {
        self.constraints.push(value);
    }
    pub fn add_policy(&mut self, value: PolicyDeclaration) {
        self.policies.push(value);
    }

    pub(crate) fn normalize(&mut self) {
        self.normalize_headers();
        self.basis.sort_by_key(BasisDeclaration::dimension);
        for declaration in &mut self.basis {
            declaration.normalize();
        }
        self.basis_artifacts
            .sort_by(|a, b| a.reference().cmp(b.reference()));
        self.profiles
            .sort_by(|a, b| a.header().reference().cmp(b.header().reference()));
        self.sources
            .sort_by(|a, b| a.header().reference().cmp(b.header().reference()));
        self.authorizations
            .sort_by(|a, b| a.header().reference().cmp(b.header().reference()));
        self.requests
            .sort_by(|a, b| a.header().reference().cmp(b.header().reference()));
        self.operations
            .sort_by(|a, b| a.header().reference().cmp(b.header().reference()));
        self.alternatives
            .sort_by(|a, b| a.header().reference().cmp(b.header().reference()));
        self.resources
            .sort_by(|a, b| a.header().reference().cmp(b.header().reference()));
        self.requirements
            .sort_by(|a, b| a.header().reference().cmp(b.header().reference()));
        self.constraints
            .sort_by(|a, b| a.header().reference().cmp(b.header().reference()));
        self.policies
            .sort_by(|a, b| a.header().reference().cmp(b.header().reference()));
    }

    fn normalize_headers(&mut self) {
        let horizon = self.time_domain.horizon();
        self.header.normalize();
        self.time_domain.header.normalize();
        for header in &mut self.basis_artifacts {
            header.normalize();
        }
        for item in &mut self.profiles {
            item.header.normalize();
        }
        for item in &mut self.sources {
            item.header.normalize();
        }
        for item in &mut self.authorizations {
            item.header.normalize();
        }
        for item in &mut self.requests {
            item.header.normalize();
        }
        for item in &mut self.operations {
            item.header.normalize();
        }
        for item in &mut self.alternatives {
            item.header.normalize();
        }
        for item in &mut self.resources {
            item.normalize(horizon);
        }
        for item in &mut self.requirements {
            item.header.normalize();
        }
        for item in &mut self.constraints {
            item.header.normalize();
        }
        for item in &mut self.policies {
            item.header.normalize();
        }
    }
}

pub(crate) fn require_kind(
    header: &ArtifactHeader,
    expected: ArtifactKind,
) -> Result<(), Diagnostic> {
    if header.reference.kind == expected {
        return Ok(());
    }
    Err(Diagnostic::new(
        AdmissionStage::LeafValue,
        AdmissionCode::ArtifactKindMismatch,
        Some(header.reference.id.clone()),
    ))
}
