use std::collections::{BTreeMap, BTreeSet};

use crate::{
    AdmissionCode, AdmissionOutcome, AdmissionStage, Applicability, ArtifactHeader, ArtifactKind,
    ArtifactRef, AuthorizationAction, BasisDimension, ConstraintCategory, ConstraintFamily,
    Diagnostic, EntityId, PayloadPosture, RedistributionPosture, Rejection, ScenarioDraft,
    SourceClass,
};

/// Immutable, deterministically ordered structural basis.
///
/// Acceptance does not state whether any schedule is feasible.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AcceptedBasis {
    scenario: ScenarioDraft,
    artifact_order: Vec<ArtifactRef>,
}

impl AcceptedBasis {
    #[must_use]
    pub fn scenario_reference(&self) -> &ArtifactRef {
        self.scenario.header.reference()
    }

    #[must_use]
    pub fn artifact_order(&self) -> &[ArtifactRef] {
        &self.artifact_order
    }

    #[must_use]
    pub fn basis_declarations(&self) -> &[crate::BasisDeclaration] {
        &self.scenario.basis
    }

    #[must_use]
    pub fn operation_count(&self) -> usize {
        self.scenario.operations.len()
    }

    #[must_use]
    pub fn resource_count(&self) -> usize {
        self.scenario.resources.len()
    }

    #[must_use]
    pub fn constraints(&self) -> &[crate::Constraint] {
        &self.scenario.constraints
    }

    pub(crate) const fn horizon(&self) -> crate::HalfOpenInterval {
        self.scenario.time_domain.horizon()
    }

    pub(crate) fn requests(&self) -> &[crate::NeutralRequest] {
        &self.scenario.requests
    }

    pub(crate) fn operations(&self) -> &[crate::NeutralOperation] {
        &self.scenario.operations
    }

    pub(crate) fn alternatives(&self) -> &[crate::NeutralAlternative] {
        &self.scenario.alternatives
    }

    pub(crate) fn resources(&self) -> &[crate::NeutralResource] {
        &self.scenario.resources
    }

    pub(crate) fn requirements(&self) -> &[crate::OperationRequirement] {
        &self.scenario.requirements
    }

    pub(crate) const fn structural_limits(&self) -> crate::StructuralLimits {
        self.scenario.limits
    }
}

/// Structurally admits one finite exact basis without evaluating feasibility.
#[must_use]
pub fn admit(scenario: ScenarioDraft) -> AdmissionOutcome {
    let mut diagnostics = Vec::new();
    validate_contract(&scenario, &mut diagnostics);
    validate_custody(&scenario, &mut diagnostics);
    let headers = collect_headers(&scenario);
    validate_limits(&scenario, &headers, &mut diagnostics);
    let references = validate_identity(&headers, &mut diagnostics);
    validate_exact_basis(&scenario, &references, &mut diagnostics);
    validate_applicability(&scenario, &references, &mut diagnostics);
    validate_structure(&scenario, &references, &mut diagnostics);
    validate_completeness(&scenario, &mut diagnostics);
    if diagnostics.is_empty() {
        accept(scenario, references)
    } else {
        AdmissionOutcome::Rejected(Rejection::from_diagnostics(diagnostics))
    }
}

fn accept(mut scenario: ScenarioDraft, references: BTreeSet<ArtifactRef>) -> AdmissionOutcome {
    scenario.normalize();
    AdmissionOutcome::Accepted(Box::new(AcceptedBasis {
        scenario,
        artifact_order: references.into_iter().collect(),
    }))
}

fn validate_contract(scenario: &ScenarioDraft, diagnostics: &mut Vec<Diagnostic>) {
    if scenario.contract != crate::ContractVersion::WP001 {
        diagnostics.push(diag(
            AdmissionStage::Contract,
            AdmissionCode::ContractMismatch,
            Some(scenario.header.reference().id().clone()),
        ));
    }
}

fn validate_custody(scenario: &ScenarioDraft, diagnostics: &mut Vec<Diagnostic>) {
    for source in &scenario.sources {
        validate_source_metadata(source, diagnostics);
        validate_source_authorization(scenario, source.header().reference(), diagnostics);
    }
}

fn validate_source_metadata(source: &crate::SourceRecord, diagnostics: &mut Vec<Diagnostic>) {
    let complete = match source.class() {
        SourceClass::Synthetic => synthetic_metadata_is_valid(source),
        SourceClass::Public => public_metadata_is_valid(source),
        SourceClass::Licensed | SourceClass::Restricted => controlled_metadata_is_valid(source),
        SourceClass::PointerOnly => pointer_metadata_is_valid(source),
    };
    if !complete {
        diagnostics.push(subject_diag(
            AdmissionStage::Custody,
            AdmissionCode::MissingSourceMetadata,
            source.header().reference(),
        ));
    }
    if payload_is_prohibited(source) {
        diagnostics.push(subject_diag(
            AdmissionStage::Custody,
            AdmissionCode::ProhibitedPayload,
            source.header().reference(),
        ));
    }
}

fn synthetic_metadata_is_valid(source: &crate::SourceRecord) -> bool {
    source.redistribution() == RedistributionPosture::NotApplicable
}

fn public_metadata_is_valid(source: &crate::SourceRecord) -> bool {
    source.pointer().is_some()
        && source.citation().is_some()
        && source.license().is_some()
        && source.redistribution() == RedistributionPosture::Permitted
}

fn controlled_metadata_is_valid(source: &crate::SourceRecord) -> bool {
    source.pointer().is_some()
        && source.citation().is_some()
        && source.license().is_some()
        && source.redistribution() == RedistributionPosture::Prohibited
}

fn pointer_metadata_is_valid(source: &crate::SourceRecord) -> bool {
    source.pointer().is_some()
        && source.redistribution() == RedistributionPosture::Prohibited
        && source.payload() == PayloadPosture::None
}

fn payload_is_prohibited(source: &crate::SourceRecord) -> bool {
    source.payload() == PayloadPosture::RepositoryFixture
        && !matches!(source.class(), SourceClass::Synthetic | SourceClass::Public)
}

fn validate_source_authorization(
    scenario: &ScenarioDraft,
    source: &ArtifactRef,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let matches: Vec<_> = scenario
        .authorizations
        .iter()
        .filter(|decision| {
            decision.source() == source
                && decision.purpose() == scenario.purpose.as_str()
                && decision.audience() == scenario.audience.as_str()
        })
        .collect();
    if matches.is_empty() {
        diagnostics.push(subject_diag(
            AdmissionStage::Custody,
            AdmissionCode::MissingAuthorization,
            source,
        ));
    } else if matches.len() > 1 {
        diagnostics.push(subject_diag(
            AdmissionStage::Custody,
            AdmissionCode::ConflictingAuthorization,
            source,
        ));
    } else if matches
        .first()
        .is_some_and(|decision| decision.action() != AuthorizationAction::Allow)
    {
        diagnostics.push(subject_diag(
            AdmissionStage::Custody,
            AdmissionCode::AuthorizationDenied,
            source,
        ));
    }
}

fn collect_headers(scenario: &ScenarioDraft) -> Vec<&ArtifactHeader> {
    let mut headers = vec![&scenario.header, scenario.time_domain.header()];
    headers.extend(scenario.basis_artifacts.iter());
    headers.extend(
        scenario
            .profiles
            .iter()
            .map(crate::ProfileDeclaration::header),
    );
    headers.extend(scenario.sources.iter().map(crate::SourceRecord::header));
    headers.extend(
        scenario
            .authorizations
            .iter()
            .map(crate::AuthorizationDecision::header),
    );
    headers.extend(scenario.requests.iter().map(crate::NeutralRequest::header));
    headers.extend(
        scenario
            .operations
            .iter()
            .map(crate::NeutralOperation::header),
    );
    headers.extend(
        scenario
            .alternatives
            .iter()
            .map(crate::NeutralAlternative::header),
    );
    headers.extend(
        scenario
            .resources
            .iter()
            .map(crate::NeutralResource::header),
    );
    headers.extend(
        scenario
            .requirements
            .iter()
            .map(crate::OperationRequirement::header),
    );
    headers.extend(scenario.constraints.iter().map(crate::Constraint::header));
    headers.extend(
        scenario
            .policies
            .iter()
            .map(crate::PolicyDeclaration::header),
    );
    headers
}

fn validate_limits(
    scenario: &ScenarioDraft,
    headers: &[&ArtifactHeader],
    diagnostics: &mut Vec<Diagnostic>,
) {
    let limits = scenario.limits;
    if headers.len() > limits.max_artifacts() {
        diagnostics.push(diag(
            AdmissionStage::Limits,
            AdmissionCode::StructuralLimitExceeded,
            None,
        ));
    }
    for header in headers {
        if header.parents().len() > limits.max_parent_bonds() {
            diagnostics.push(subject_diag(
                AdmissionStage::Limits,
                AdmissionCode::StructuralLimitExceeded,
                header.reference(),
            ));
        }
    }
    validate_reference_limits(scenario, diagnostics);
}

fn validate_reference_limits(scenario: &ScenarioDraft, diagnostics: &mut Vec<Diagnostic>) {
    let max = scenario.limits.max_references_per_record();
    for alternative in &scenario.alternatives {
        if alternative.ordered_operations().len() > max {
            diagnostics.push(subject_diag(
                AdmissionStage::Limits,
                AdmissionCode::StructuralLimitExceeded,
                alternative.header().reference(),
            ));
        }
    }
    for requirement in &scenario.requirements {
        if requirement.eligible_resources().len() > max {
            diagnostics.push(subject_diag(
                AdmissionStage::Limits,
                AdmissionCode::StructuralLimitExceeded,
                requirement.header().reference(),
            ));
        }
    }
    for constraint in &scenario.constraints {
        if constraint.references().len() > max {
            diagnostics.push(subject_diag(
                AdmissionStage::Limits,
                AdmissionCode::StructuralLimitExceeded,
                constraint.header().reference(),
            ));
        }
    }
}

fn validate_identity(
    headers: &[&ArtifactHeader],
    diagnostics: &mut Vec<Diagnostic>,
) -> BTreeSet<ArtifactRef> {
    let mut by_id = BTreeMap::new();
    let mut references = BTreeSet::new();
    for header in headers {
        let reference = header.reference();
        if by_id
            .insert(reference.id().clone(), reference.revision().clone())
            .is_some()
        {
            diagnostics.push(subject_diag(
                AdmissionStage::Identity,
                AdmissionCode::DuplicateIdentity,
                reference,
            ));
        }
        if !references.insert(reference.clone()) {
            diagnostics.push(subject_diag(
                AdmissionStage::Identity,
                AdmissionCode::DuplicateRevision,
                reference,
            ));
        }
    }
    validate_parent_bonds(headers, &references, diagnostics);
    references
}

fn validate_parent_bonds(
    headers: &[&ArtifactHeader],
    references: &BTreeSet<ArtifactRef>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    for header in headers {
        let mut unique_parents = BTreeSet::new();
        for parent in header.parents() {
            if !unique_parents.insert(parent) {
                diagnostics.push(subject_diag(
                    AdmissionStage::Identity,
                    AdmissionCode::DuplicateParentBond,
                    header.reference(),
                ));
            }
            if !references.contains(parent) {
                diagnostics.push(subject_diag(
                    AdmissionStage::Identity,
                    AdmissionCode::UnresolvedReference,
                    parent,
                ));
            }
        }
    }
    if parent_graph_has_cycle(headers, references) {
        diagnostics.push(diag(
            AdmissionStage::Identity,
            AdmissionCode::ParentCycle,
            None,
        ));
    }
}

fn parent_graph_has_cycle(headers: &[&ArtifactHeader], references: &BTreeSet<ArtifactRef>) -> bool {
    let mut indegree: BTreeMap<ArtifactRef, usize> =
        references.iter().cloned().map(|item| (item, 0)).collect();
    let mut children: BTreeMap<ArtifactRef, Vec<ArtifactRef>> = BTreeMap::new();
    for header in headers {
        for parent in header
            .parents()
            .iter()
            .filter(|parent| references.contains(*parent))
        {
            if let Some(value) = indegree.get_mut(header.reference()) {
                *value += 1;
            }
            children
                .entry(parent.clone())
                .or_default()
                .push(header.reference().clone());
        }
    }
    let mut ready: BTreeSet<_> = indegree
        .iter()
        .filter(|(_, count)| **count == 0)
        .map(|(item, _)| item.clone())
        .collect();
    let mut visited = 0;
    while let Some(item) = ready.pop_first() {
        visited += 1;
        for child in children.get(&item).into_iter().flatten() {
            if let Some(value) = indegree.get_mut(child) {
                *value -= 1;
                if *value == 0 {
                    ready.insert(child.clone());
                }
            }
        }
    }
    visited != references.len()
}

fn validate_exact_basis(
    scenario: &ScenarioDraft,
    references: &BTreeSet<ArtifactRef>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    validate_typed_reference(
        scenario.time_domain.source_domain(),
        ArtifactKind::Source,
        references,
        diagnostics,
    );
    validate_typed_reference(
        scenario.time_domain.transformation_receipt(),
        ArtifactKind::TransformationReceipt,
        references,
        diagnostics,
    );
    validate_expansion(scenario, references, diagnostics);
    let horizon = scenario.time_domain.horizon();
    for profile in &scenario.profiles {
        if !horizon.contains(profile.covered_period()) {
            diagnostics.push(subject_diag(
                AdmissionStage::ExactBasis,
                AdmissionCode::HorizonMismatch,
                profile.header().reference(),
            ));
        }
    }
    for operation in &scenario.operations {
        if !horizon.contains(operation.allowed_window()) {
            diagnostics.push(subject_diag(
                AdmissionStage::ExactBasis,
                AdmissionCode::HorizonMismatch,
                operation.header().reference(),
            ));
        }
    }
}

fn validate_expansion(
    scenario: &ScenarioDraft,
    references: &BTreeSet<ArtifactRef>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let expansion = scenario.time_domain.expansion();
    if expansion.required() && expansion.receipt().is_none() {
        diagnostics.push(diag(
            AdmissionStage::ExactBasis,
            AdmissionCode::MissingExpansionReceipt,
            None,
        ));
    }
    if let Some(receipt) = expansion.receipt() {
        validate_typed_reference(
            receipt,
            ArtifactKind::ExpansionReceipt,
            references,
            diagnostics,
        );
    }
}

fn validate_applicability(
    scenario: &ScenarioDraft,
    references: &BTreeSet<ArtifactRef>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let mut seen = BTreeSet::new();
    for declaration in &scenario.basis {
        if !seen.insert(declaration.dimension()) {
            diagnostics.push(diag(
                AdmissionStage::Applicability,
                AdmissionCode::DuplicateBasisDimension,
                None,
            ));
        }
        validate_applicable_references(declaration, references, diagnostics);
    }
    for dimension in BasisDimension::ALL {
        if !seen.contains(&dimension) {
            diagnostics.push(diag(
                AdmissionStage::Applicability,
                AdmissionCode::MissingBasisDimension,
                None,
            ));
        }
    }
    validate_basis_coverage(scenario, diagnostics);
    validate_profiles(scenario, diagnostics);
}

fn validate_basis_coverage(scenario: &ScenarioDraft, diagnostics: &mut Vec<Diagnostic>) {
    let declared: BTreeMap<_, BTreeSet<_>> = scenario
        .basis
        .iter()
        .filter_map(|item| match item.applicability() {
            Applicability::Applicable(references) => {
                Some((item.dimension(), references.iter().collect()))
            }
            Applicability::NotApplicable { .. } => None,
        })
        .collect();
    for (dimension, reference) in required_basis_references(scenario) {
        if !declared
            .get(&dimension)
            .is_some_and(|items| items.contains(reference))
        {
            diagnostics.push(subject_diag(
                AdmissionStage::Applicability,
                AdmissionCode::MissingApplicableRevision,
                reference,
            ));
        }
    }
}

fn required_basis_references(scenario: &ScenarioDraft) -> Vec<(BasisDimension, &ArtifactRef)> {
    let mut required = Vec::new();
    required.extend(
        scenario
            .requests
            .iter()
            .map(|item| (BasisDimension::Request, item.header().reference())),
    );
    required.extend(
        scenario
            .resources
            .iter()
            .map(|item| (BasisDimension::ResourceCapacity, item.header().reference())),
    );
    required.extend(scenario.constraints.iter().map(|item| {
        let dimension = if item.category() == ConstraintCategory::Objective {
            BasisDimension::Objective
        } else {
            BasisDimension::Rule
        };
        (dimension, item.header().reference())
    }));
    required.extend(
        scenario
            .profiles
            .iter()
            .map(|item| (BasisDimension::ServiceProfile, item.header().reference())),
    );
    required.extend(
        scenario
            .policies
            .iter()
            .map(|item| (BasisDimension::NetworkPolicy, item.header().reference())),
    );
    required.extend(
        scenario
            .sources
            .iter()
            .map(|item| (BasisDimension::Provenance, item.header().reference())),
    );
    required.extend(
        scenario
            .authorizations
            .iter()
            .map(|item| (BasisDimension::Provenance, item.header().reference())),
    );
    required
}

fn validate_applicable_references(
    declaration: &crate::BasisDeclaration,
    references: &BTreeSet<ArtifactRef>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let Applicability::Applicable(items) = declaration.applicability() else {
        return;
    };
    if items.is_empty() {
        diagnostics.push(diag(
            AdmissionStage::Applicability,
            AdmissionCode::MissingApplicableRevision,
            None,
        ));
    }
    for item in items {
        if !references.contains(item) || !dimension_accepts(declaration.dimension(), item.kind()) {
            diagnostics.push(subject_diag(
                AdmissionStage::Applicability,
                AdmissionCode::MissingApplicableRevision,
                item,
            ));
        }
    }
}

const fn dimension_accepts(dimension: BasisDimension, kind: ArtifactKind) -> bool {
    match dimension {
        BasisDimension::Request => matches!(kind, ArtifactKind::Request),
        BasisDimension::ResourceCapacity => matches!(kind, ArtifactKind::Resource),
        BasisDimension::Rule => matches!(kind, ArtifactKind::Constraint),
        BasisDimension::Objective => matches!(kind, ArtifactKind::Objective),
        BasisDimension::ServiceProfile => matches!(kind, ArtifactKind::ServiceProfile),
        BasisDimension::Accessibility => matches!(kind, ArtifactKind::Accessibility),
        BasisDimension::NetworkPolicy => matches!(kind, ArtifactKind::Policy),
        BasisDimension::ServiceValue => matches!(kind, ArtifactKind::ServiceValue),
        BasisDimension::Resilience => matches!(kind, ArtifactKind::Resilience),
        BasisDimension::Disruption => matches!(kind, ArtifactKind::Disruption),
        BasisDimension::EvaluationConfiguration => {
            matches!(kind, ArtifactKind::EvaluationConfiguration)
        }
        BasisDimension::Provenance => {
            matches!(
                kind,
                ArtifactKind::Source | ArtifactKind::Authorization | ArtifactKind::Provenance
            )
        }
    }
}

fn validate_profiles(scenario: &ScenarioDraft, diagnostics: &mut Vec<Diagnostic>) {
    let mut seen = BTreeSet::new();
    for profile in &scenario.profiles {
        if !seen.insert(profile.header().reference()) {
            diagnostics.push(subject_diag(
                AdmissionStage::Applicability,
                AdmissionCode::DuplicateProfile,
                profile.header().reference(),
            ));
        }
    }
    for declaration in &scenario.basis {
        if declaration.dimension() != BasisDimension::ServiceProfile {
            continue;
        }
        if let Applicability::Applicable(items) = declaration.applicability() {
            for item in items {
                if !seen.contains(item) {
                    diagnostics.push(subject_diag(
                        AdmissionStage::Applicability,
                        AdmissionCode::MissingProfile,
                        item,
                    ));
                }
            }
        }
    }
}

fn validate_structure(
    scenario: &ScenarioDraft,
    references: &BTreeSet<ArtifactRef>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    validate_operations(scenario, references, diagnostics);
    validate_alternatives(scenario, references, diagnostics);
    validate_resource_profiles(scenario, diagnostics);
    validate_requirements(scenario, references, diagnostics);
    validate_constraints(scenario, references, diagnostics);
    validate_policies(scenario, diagnostics);
}

fn validate_resource_profiles(scenario: &ScenarioDraft, diagnostics: &mut Vec<Diagnostic>) {
    let horizon = scenario.time_domain.horizon();
    let total_segments = scenario
        .resources
        .iter()
        .map(|resource| resource.capacity_segments().len().max(1))
        .try_fold(0_usize, usize::checked_add);
    if total_segments.is_none_or(|total| total > crate::model::ABSOLUTE_ENTITY_LIMIT) {
        diagnostics.push(diag(
            AdmissionStage::Limits,
            AdmissionCode::StructuralLimitExceeded,
            None,
        ));
    }
    for resource in &scenario.resources {
        if resource.capacity_segments().is_empty() {
            continue;
        }
        let mut segments = resource.capacity_segments().to_vec();
        segments.sort();
        let dimensions_match = segments
            .iter()
            .all(|segment| segment.capacity().same_dimension(resource.capacity()));
        let coverage_starts = segments
            .first()
            .is_some_and(|item| item.interval().start() == horizon.start());
        let coverage_ends = segments
            .last()
            .is_some_and(|item| item.interval().end() == horizon.end());
        let contiguous = segments
            .windows(2)
            .all(|pair| pair[0].interval().end() == pair[1].interval().start());
        let within_horizon = segments
            .iter()
            .all(|segment| horizon.contains(segment.interval()));
        if !(dimensions_match && coverage_starts && coverage_ends && contiguous && within_horizon) {
            diagnostics.push(subject_diag(
                AdmissionStage::Structure,
                AdmissionCode::CapacityProfileInvalid,
                resource.header().reference(),
            ));
        }
    }
}

fn validate_operations(
    scenario: &ScenarioDraft,
    references: &BTreeSet<ArtifactRef>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let mut orders = BTreeSet::new();
    for operation in &scenario.operations {
        validate_typed_reference(
            operation.request(),
            ArtifactKind::Request,
            references,
            diagnostics,
        );
        let key = (operation.request().clone(), operation.order());
        if !orders.insert(key) {
            diagnostics.push(subject_diag(
                AdmissionStage::Structure,
                AdmissionCode::DuplicateOrder,
                operation.header().reference(),
            ));
        }
    }
}

fn validate_alternatives(
    scenario: &ScenarioDraft,
    references: &BTreeSet<ArtifactRef>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let operation_requests: BTreeMap<_, _> = scenario
        .operations
        .iter()
        .map(|item| (item.header().reference(), item.request()))
        .collect();
    for alternative in &scenario.alternatives {
        validate_typed_reference(
            alternative.request(),
            ArtifactKind::Request,
            references,
            diagnostics,
        );
        if alternative.ordered_operations().is_empty() {
            diagnostics.push(subject_diag(
                AdmissionStage::Structure,
                AdmissionCode::EmptyReferenceSet,
                alternative.header().reference(),
            ));
        }
        for operation in alternative.ordered_operations() {
            validate_typed_reference(operation, ArtifactKind::Operation, references, diagnostics);
            if operation_requests
                .get(operation)
                .is_some_and(|request| *request != alternative.request())
            {
                diagnostics.push(subject_diag(
                    AdmissionStage::Structure,
                    AdmissionCode::RelationshipMismatch,
                    alternative.header().reference(),
                ));
            }
        }
    }
}

fn validate_requirements(
    scenario: &ScenarioDraft,
    references: &BTreeSet<ArtifactRef>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let resources: BTreeMap<_, _> = scenario
        .resources
        .iter()
        .map(|item| (item.header().reference(), item))
        .collect();
    for requirement in &scenario.requirements {
        validate_typed_reference(
            requirement.operation(),
            ArtifactKind::Operation,
            references,
            diagnostics,
        );
        if requirement.eligible_resources().is_empty() {
            diagnostics.push(subject_diag(
                AdmissionStage::Structure,
                AdmissionCode::EmptyReferenceSet,
                requirement.header().reference(),
            ));
        }
        for resource in requirement.eligible_resources() {
            validate_typed_reference(resource, ArtifactKind::Resource, references, diagnostics);
            if let Some(resource) = resources.get(resource) {
                if !requirement.demand().same_dimension(resource.capacity()) {
                    diagnostics.push(subject_diag(
                        AdmissionStage::Structure,
                        AdmissionCode::QuantityDimensionMismatch,
                        requirement.header().reference(),
                    ));
                }
            }
        }
    }
}

fn validate_constraints(
    scenario: &ScenarioDraft,
    references: &BTreeSet<ArtifactRef>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    for constraint in &scenario.constraints {
        if constraint.references().is_empty() {
            diagnostics.push(subject_diag(
                AdmissionStage::Structure,
                AdmissionCode::EmptyReferenceSet,
                constraint.header().reference(),
            ));
        }
        for reference in constraint.references() {
            validate_reference(reference, references, diagnostics);
        }
        if matches!(constraint.family(), ConstraintFamily::Unsupported(_)) {
            diagnostics.push(subject_diag(
                AdmissionStage::Structure,
                AdmissionCode::UnsupportedConstraint,
                constraint.header().reference(),
            ));
        }
        if matches!(constraint.family(), ConstraintFamily::ProtectedObligation)
            && !matches!(
                constraint.category(),
                ConstraintCategory::Hard | ConstraintCategory::Protected
            )
        {
            diagnostics.push(subject_diag(
                AdmissionStage::Structure,
                AdmissionCode::CategoryMismatch,
                constraint.header().reference(),
            ));
        }
        if let Some(semantics) = constraint.semantics() {
            validate_constraint_semantics(constraint, semantics, references, diagnostics);
        }
    }
}

fn validate_constraint_semantics(
    constraint: &crate::Constraint,
    semantics: &crate::ConstraintSemantics,
    references: &BTreeSet<ArtifactRef>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    if constraint.category() != ConstraintCategory::Hard
        || constraint.family() != &semantics.family()
        || constraint.references() != semantics.references()
    {
        diagnostics.push(subject_diag(
            AdmissionStage::Structure,
            AdmissionCode::ConstraintPayloadMismatch,
            constraint.header().reference(),
        ));
    }
    use crate::ConstraintSemantics as Semantics;
    match semantics {
        Semantics::DomainRange { operation } | Semantics::TimeWindow { operation } => {
            validate_typed_reference(operation, ArtifactKind::Operation, references, diagnostics);
        }
        Semantics::Selection { request } => {
            validate_typed_reference(request, ArtifactKind::Request, references, diagnostics);
        }
        Semantics::Precedence {
            before,
            after,
            minimum_lag,
        } => {
            validate_typed_reference(before, ArtifactKind::Operation, references, diagnostics);
            validate_typed_reference(after, ArtifactKind::Operation, references, diagnostics);
            if before == after {
                diagnostics.push(subject_diag(
                    AdmissionStage::Structure,
                    AdmissionCode::RelationshipMismatch,
                    constraint.header().reference(),
                ));
            }
            if i64::try_from(*minimum_lag).is_err() {
                diagnostics.push(subject_diag(
                    AdmissionStage::Structure,
                    AdmissionCode::NumericOverflow,
                    constraint.header().reference(),
                ));
            }
        }
        Semantics::ExclusiveResource {
            resource,
            separation,
        } => {
            validate_typed_reference(resource, ArtifactKind::Resource, references, diagnostics);
            if i64::try_from(*separation).is_err() {
                diagnostics.push(subject_diag(
                    AdmissionStage::Structure,
                    AdmissionCode::NumericOverflow,
                    constraint.header().reference(),
                ));
            }
        }
        Semantics::CumulativeResource { resource } => {
            validate_typed_reference(resource, ArtifactKind::Resource, references, diagnostics);
        }
    }
}

fn validate_policies(scenario: &ScenarioDraft, diagnostics: &mut Vec<Diagnostic>) {
    for policy in &scenario.policies {
        if policy.owner() != policy.header().reference().id().owner() {
            diagnostics.push(subject_diag(
                AdmissionStage::Structure,
                AdmissionCode::PolicyOwnerMismatch,
                policy.header().reference(),
            ));
        }
    }
}

fn validate_completeness(scenario: &ScenarioDraft, diagnostics: &mut Vec<Diagnostic>) {
    for request in &scenario.requests {
        let reference = request.header().reference();
        if !scenario
            .operations
            .iter()
            .any(|item| item.request() == reference)
        {
            diagnostics.push(subject_diag(
                AdmissionStage::Completeness,
                AdmissionCode::MissingOperation,
                reference,
            ));
        }
        if !scenario
            .alternatives
            .iter()
            .any(|item| item.request() == reference)
        {
            diagnostics.push(subject_diag(
                AdmissionStage::Completeness,
                AdmissionCode::MissingOperation,
                reference,
            ));
        }
    }
    for operation in &scenario.operations {
        let reference = operation.header().reference();
        if !scenario
            .requirements
            .iter()
            .any(|item| item.operation() == reference)
        {
            diagnostics.push(subject_diag(
                AdmissionStage::Completeness,
                AdmissionCode::MissingResource,
                reference,
            ));
        }
    }
}

fn validate_typed_reference(
    reference: &ArtifactRef,
    expected: ArtifactKind,
    references: &BTreeSet<ArtifactRef>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    if reference.kind() != expected {
        diagnostics.push(subject_diag(
            AdmissionStage::Structure,
            AdmissionCode::ArtifactKindMismatch,
            reference,
        ));
    }
    validate_reference(reference, references, diagnostics);
}

fn validate_reference(
    reference: &ArtifactRef,
    references: &BTreeSet<ArtifactRef>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    if !references.contains(reference) {
        diagnostics.push(subject_diag(
            AdmissionStage::Identity,
            AdmissionCode::UnresolvedReference,
            reference,
        ));
    }
}

fn subject_diag(stage: AdmissionStage, code: AdmissionCode, subject: &ArtifactRef) -> Diagnostic {
    diag(stage, code, Some(subject.id().clone()))
}

const fn diag(stage: AdmissionStage, code: AdmissionCode, subject: Option<EntityId>) -> Diagnostic {
    Diagnostic::new(stage, code, subject)
}
