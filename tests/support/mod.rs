use switchyard_core::*;

#[allow(dead_code)]
#[derive(Clone, Copy, Debug)]
pub enum BasisOrder {
    Forward,
    Reverse,
}

#[derive(Clone, Copy, Debug)]
pub struct Options {
    pub contract: ContractVersion,
    pub authorization: Option<AuthorizationAction>,
    pub basis_order: BasisOrder,
    pub missing_dimension: Option<BasisDimension>,
    pub unsupported_constraint: bool,
    pub mismatched_quantity: bool,
    pub impossible_window: bool,
    pub horizon_mismatch: bool,
    pub unresolved_constraint_reference: bool,
    pub duplicate_order: bool,
    pub omit_requirement: bool,
    pub public_source_without_metadata: bool,
    pub conflicting_authorization: bool,
    pub expansion_without_receipt: bool,
    pub duplicate_parent: bool,
    pub category_mismatch: bool,
    pub low_structural_limit: bool,
    pub typed_constraint: bool,
    pub capacity_profile: bool,
    pub narrow_window: bool,
    pub structural_limit: Option<usize>,
    pub large_sweep: bool,
    pub cumulative_constraint: bool,
    pub reference_limit: Option<usize>,
    pub omit_constraint: bool,
    pub capacity_profile_gap: bool,
    pub capacity_profile_dimension_mismatch: bool,
    pub policy_label: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            contract: ContractVersion::WP001,
            authorization: Some(AuthorizationAction::Allow),
            basis_order: BasisOrder::Forward,
            missing_dimension: None,
            unsupported_constraint: false,
            mismatched_quantity: false,
            impossible_window: false,
            horizon_mismatch: false,
            unresolved_constraint_reference: false,
            duplicate_order: false,
            omit_requirement: false,
            public_source_without_metadata: false,
            conflicting_authorization: false,
            expansion_without_receipt: false,
            duplicate_parent: false,
            category_mismatch: false,
            low_structural_limit: false,
            typed_constraint: false,
            capacity_profile: false,
            narrow_window: false,
            structural_limit: None,
            large_sweep: false,
            cumulative_constraint: false,
            reference_limit: None,
            omit_constraint: false,
            capacity_profile_gap: false,
            capacity_profile_dimension_mismatch: false,
            policy_label: false,
        }
    }
}

// CR-001 rationale: keeping the complete 64-line scenario assembly contiguous
// makes omitted revisions and cross-record fixture bonds directly auditable.
pub fn synthetic_scenario(options: Options) -> ScenarioDraft {
    let owner = OwnerId::new("synthetic-owner").unwrap();
    let source = reference(&owner, ArtifactKind::Source, "synthetic-source");
    let transform = reference(
        &owner,
        ArtifactKind::TransformationReceipt,
        "tick-transform",
    );
    let time = reference(&owner, ArtifactKind::TimeDomain, "time-domain");
    let scenario = reference(&owner, ArtifactKind::Scenario, "scenario");
    let request = reference(&owner, ArtifactKind::Request, "request-a");
    let operation = reference(&owner, ArtifactKind::Operation, "operation-a");
    let alternative = reference(&owner, ArtifactKind::Alternative, "alternative-a");
    let resource = reference(&owner, ArtifactKind::Resource, "resource-a");
    let requirement = reference(&owner, ArtifactKind::Requirement, "requirement-a");
    let constraint = reference(&owner, ArtifactKind::Constraint, "constraint-a");
    let policy = reference(
        &owner,
        ArtifactKind::Policy,
        "caller-label-fifo-no-engine-behavior",
    );
    let authorization = reference(&owner, ArtifactKind::Authorization, "authorization-a");

    let horizon_end = if options.large_sweep { 1_024 } else { 100 };
    let horizon = HalfOpenInterval::new(Tick::new(0), Tick::new(horizon_end)).unwrap();
    let mut time_parents = vec![source.clone(), transform.clone()];
    if options.duplicate_parent {
        time_parents.push(source.clone());
    }
    let time_domain = TimeDomain::new(
        header(time, time_parents),
        source.clone(),
        transform.clone(),
        ValidatedText::try_from("synthetic-origin").unwrap(),
        Scale::new(1).unwrap(),
        horizon,
        FiniteExpansion::new(options.expansion_without_receipt, None),
    )
    .unwrap();
    let mut draft = ScenarioDraft::new(
        options.contract,
        header(
            scenario.clone(),
            vec![time_domain.header().reference().clone()],
        ),
        ValidatedText::try_from("research").unwrap(),
        ValidatedText::try_from("developer").unwrap(),
        time_domain,
        StructuralLimits::new(
            options
                .structural_limit
                .unwrap_or(if options.low_structural_limit { 1 } else { 64 }),
            options.reference_limit.unwrap_or(8),
            options.reference_limit.unwrap_or(8),
        )
        .unwrap(),
    )
    .unwrap();

    draft.add_basis_artifact(header(transform, vec![source.clone()]));
    add_source_and_authorization(&mut draft, source.clone(), authorization.clone(), options);
    add_neutral_entities(
        &mut draft,
        &scenario,
        &request,
        &operation,
        &alternative,
        &resource,
        &requirement,
        &constraint,
        options,
    );
    if options.policy_label {
        draft.add_policy(
            PolicyDeclaration::new(header(policy.clone(), vec![scenario]), owner.clone()).unwrap(),
        );
    }
    add_basis(
        &mut draft,
        &owner,
        request,
        resource,
        constraint,
        policy,
        source,
        authorization,
        options,
    );
    draft
}

fn add_source_and_authorization(
    draft: &mut ScenarioDraft,
    source: ArtifactRef,
    authorization: ArtifactRef,
    options: Options,
) {
    let source_class = if options.public_source_without_metadata {
        SourceClass::Public
    } else {
        SourceClass::Synthetic
    };
    draft.add_source(
        SourceRecord::new(
            header(source.clone(), Vec::new()),
            source_class,
            None,
            None,
            None,
            RedistributionPosture::NotApplicable,
            PayloadPosture::RepositoryFixture,
        )
        .unwrap(),
    );
    if let Some(action) = options.authorization {
        draft.add_authorization(
            AuthorizationDecision::new(
                header(authorization, vec![source.clone()]),
                source.clone(),
                ValidatedText::try_from("research").unwrap(),
                ValidatedText::try_from("developer").unwrap(),
                action,
            )
            .unwrap(),
        );
        if options.conflicting_authorization {
            let second = reference(&owner(), ArtifactKind::Authorization, "authorization-b");
            draft.add_authorization(
                AuthorizationDecision::new(
                    header(second, vec![source.clone()]),
                    source,
                    ValidatedText::try_from("research").unwrap(),
                    ValidatedText::try_from("developer").unwrap(),
                    AuthorizationAction::Deny,
                )
                .unwrap(),
            );
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn add_neutral_entities(
    draft: &mut ScenarioDraft,
    scenario: &ArtifactRef,
    request: &ArtifactRef,
    operation: &ArtifactRef,
    alternative: &ArtifactRef,
    resource: &ArtifactRef,
    requirement: &ArtifactRef,
    constraint: &ArtifactRef,
    options: Options,
) {
    add_request_operations(draft, scenario, request, operation, alternative, options);
    add_resource_requirements(
        draft,
        scenario,
        request,
        operation,
        resource,
        requirement,
        options,
    );
    add_constraint(draft, operation, resource, constraint, options);
}

fn add_request_operations(
    draft: &mut ScenarioDraft,
    scenario: &ArtifactRef,
    request: &ArtifactRef,
    operation: &ArtifactRef,
    alternative: &ArtifactRef,
    options: Options,
) {
    draft
        .add_request(NeutralRequest::new(header(request.clone(), vec![scenario.clone()])).unwrap());
    let duration = Duration::new(if options.impossible_window { 101 } else { 10 }).unwrap();
    draft.add_operation(
        NeutralOperation::new(
            header(operation.clone(), vec![request.clone()]),
            request.clone(),
            0,
            duration,
            if options.horizon_mismatch {
                HalfOpenInterval::new(Tick::new(0), Tick::new(101)).unwrap()
            } else if options.narrow_window {
                HalfOpenInterval::new(Tick::new(10), Tick::new(50)).unwrap()
            } else {
                HalfOpenInterval::new(Tick::new(0), Tick::new(100)).unwrap()
            },
        )
        .unwrap(),
    );
    draft.add_alternative(
        NeutralAlternative::new(
            header(
                alternative.clone(),
                vec![request.clone(), operation.clone()],
            ),
            request.clone(),
            vec![operation.clone()],
        )
        .unwrap(),
    );
}

// CR-001 rationale: the 62-line resource fixture keeps capacity, demand,
// duplicate-order, and omission variants together so their shared unit bond is visible.
#[allow(clippy::too_many_arguments)]
fn add_resource_requirements(
    draft: &mut ScenarioDraft,
    scenario: &ArtifactRef,
    request: &ArtifactRef,
    operation: &ArtifactRef,
    resource: &ArtifactRef,
    requirement: &ArtifactRef,
    options: Options,
) {
    let scale = Scale::new(1).unwrap();
    let resource_header = header(resource.clone(), vec![scenario.clone()]);
    let resource_value = if options.large_sweep {
        NeutralResource::with_capacity_profile(
            resource_header,
            (0..1_024)
                .map(|start| {
                    CapacitySegment::new(
                        HalfOpenInterval::new(Tick::new(start), Tick::new(start + 1)).unwrap(),
                        ExactQuantity::new(2, "capacity", scale).unwrap(),
                    )
                })
                .collect(),
        )
        .unwrap()
    } else if options.capacity_profile {
        let first_end = if options.capacity_profile_gap { 40 } else { 50 };
        let second_unit = if options.capacity_profile_dimension_mismatch {
            "other"
        } else {
            "capacity"
        };
        NeutralResource::with_capacity_profile(
            resource_header,
            vec![
                CapacitySegment::new(
                    HalfOpenInterval::new(Tick::new(0), Tick::new(first_end)).unwrap(),
                    ExactQuantity::new(2, "capacity", scale).unwrap(),
                ),
                CapacitySegment::new(
                    HalfOpenInterval::new(Tick::new(50), Tick::new(100)).unwrap(),
                    ExactQuantity::new(0, second_unit, scale).unwrap(),
                ),
            ],
        )
        .unwrap()
    } else {
        NeutralResource::new(
            resource_header,
            ExactQuantity::new(2, "capacity", scale).unwrap(),
        )
        .unwrap()
    };
    draft.add_resource(resource_value);
    if options.duplicate_order {
        let second = reference(&owner(), ArtifactKind::Operation, "operation-b");
        draft.add_operation(
            NeutralOperation::new(
                header(second.clone(), vec![request.clone()]),
                request.clone(),
                0,
                Duration::new(5).unwrap(),
                HalfOpenInterval::new(Tick::new(0), Tick::new(100)).unwrap(),
            )
            .unwrap(),
        );
        draft.add_requirement(
            OperationRequirement::new(
                header(
                    reference(&owner(), ArtifactKind::Requirement, "requirement-b"),
                    vec![second.clone(), resource.clone()],
                ),
                second,
                vec![resource.clone()],
                ExactQuantity::new(1, "capacity", Scale::new(1).unwrap()).unwrap(),
            )
            .unwrap(),
        );
    }
    let demand_unit = if options.mismatched_quantity {
        "other"
    } else {
        "capacity"
    };
    if !options.omit_requirement {
        draft.add_requirement(
            OperationRequirement::new(
                header(
                    requirement.clone(),
                    vec![operation.clone(), resource.clone()],
                ),
                operation.clone(),
                vec![resource.clone()],
                ExactQuantity::new(1, demand_unit, scale).unwrap(),
            )
            .unwrap(),
        );
    }
}

fn add_constraint(
    draft: &mut ScenarioDraft,
    operation: &ArtifactRef,
    resource: &ArtifactRef,
    constraint: &ArtifactRef,
    options: Options,
) {
    if options.omit_constraint {
        return;
    }
    if options.typed_constraint && !options.category_mismatch {
        let semantics = if options.cumulative_constraint {
            ConstraintSemantics::CumulativeResource {
                resource: resource.clone(),
            }
        } else {
            ConstraintSemantics::TimeWindow {
                operation: operation.clone(),
            }
        };
        draft.add_constraint(
            Constraint::typed(
                header(constraint.clone(), semantics.references()),
                ConstraintCategory::Hard,
                semantics,
            )
            .unwrap(),
        );
        return;
    }
    let family = if options.unsupported_constraint {
        ConstraintFamily::Unsupported(ValidatedText::try_from("opaque-rule").unwrap())
    } else {
        ConstraintFamily::TimeWindow
    };
    let constraint_reference = if options.unresolved_constraint_reference {
        reference(&owner(), ArtifactKind::Operation, "missing-operation")
    } else {
        operation.clone()
    };
    draft.add_constraint(
        Constraint::new(
            header(constraint.clone(), vec![operation.clone()]),
            if options.category_mismatch {
                ConstraintCategory::Soft
            } else {
                ConstraintCategory::Hard
            },
            if options.category_mismatch {
                ConstraintFamily::ProtectedObligation
            } else {
                family
            },
            vec![constraint_reference],
        )
        .unwrap(),
    );
}

// Keeping each required revision explicit makes the completeness fixture auditable.
#[allow(clippy::too_many_arguments)]
fn add_basis(
    draft: &mut ScenarioDraft,
    owner: &OwnerId,
    request: ArtifactRef,
    resource: ArtifactRef,
    constraint: ArtifactRef,
    policy: ArtifactRef,
    source: ArtifactRef,
    authorization: ArtifactRef,
    options: Options,
) {
    let rule_revisions = if options.omit_constraint {
        Vec::new()
    } else {
        vec![constraint]
    };
    let policy_revisions = if options.policy_label {
        vec![policy]
    } else {
        Vec::new()
    };
    let applicable = [
        (BasisDimension::Request, vec![request]),
        (BasisDimension::ResourceCapacity, vec![resource]),
        (BasisDimension::Rule, rule_revisions),
        (BasisDimension::NetworkPolicy, policy_revisions),
        (BasisDimension::Provenance, vec![source, authorization]),
    ];
    let mut declarations: Vec<_> = BasisDimension::ALL
        .into_iter()
        .filter(|dimension| Some(*dimension) != options.missing_dimension)
        .map(|dimension| {
            let posture = applicable
                .iter()
                .find(|(candidate, _)| *candidate == dimension)
                .filter(|(_, references)| !references.is_empty())
                .map_or_else(
                    || Applicability::NotApplicable {
                        owner: owner.clone(),
                        rationale: ValidatedText::try_from("not-applicable").unwrap(),
                    },
                    |(_, references)| Applicability::Applicable(references.clone()),
                );
            BasisDeclaration::new(dimension, posture)
        })
        .collect();
    if matches!(options.basis_order, BasisOrder::Reverse) {
        declarations.reverse();
    }
    for declaration in declarations {
        draft.add_basis_declaration(declaration);
    }
}

pub fn owner() -> OwnerId {
    OwnerId::new("synthetic-owner").unwrap()
}

pub fn reference(owner: &OwnerId, kind: ArtifactKind, local: &str) -> ArtifactRef {
    ArtifactRef::new(
        EntityId::new(owner.clone(), "synthetic", local).unwrap(),
        RevisionId::new("r1").unwrap(),
        kind,
    )
}

pub fn header(reference: ArtifactRef, parents: Vec<ArtifactRef>) -> ArtifactHeader {
    ArtifactHeader::new(reference, parents)
}
