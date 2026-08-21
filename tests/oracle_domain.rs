use std::collections::BTreeSet;

use switchyard_core::*;

const HORIZON_END: i64 = 4;

fn owner() -> OwnerId {
    OwnerId::new("oracle-owner").unwrap()
}

fn reference(owner: &OwnerId, kind: ArtifactKind, local: &str) -> ArtifactRef {
    ArtifactRef::new(
        EntityId::new(owner.clone(), "oracle", local).unwrap(),
        RevisionId::new("r1").unwrap(),
        kind,
    )
}

fn header(reference: ArtifactRef, parents: Vec<ArtifactRef>) -> ArtifactHeader {
    ArtifactHeader::new(reference, parents)
}

#[derive(Clone, Debug)]
struct PlainOperation {
    duration: u64,
    demand: u64,
    start: i64,
    eligible: Vec<usize>,
    assigned: usize,
}

#[derive(Clone, Debug)]
struct PlainResource {
    segments: Vec<(i64, i64, u64)>,
    separation: u64,
}

#[derive(Clone, Debug)]
struct PlainCase {
    operations: Vec<PlainOperation>,
    resources: Vec<PlainResource>,
    precedence: Vec<(usize, usize)>,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum PlainFamily {
    Precedence,
    Exclusive,
    Cumulative,
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct PlainViolation {
    family: PlainFamily,
    constraint: String,
    references: Vec<String>,
    region: Option<(i64, i64)>,
    observed: Option<u64>,
    limit: Option<u64>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct PlainProjection {
    complete: bool,
    violations: Vec<PlainViolation>,
}

#[derive(Clone, Copy)]
enum CandidateDefect {
    NoSelection,
    PlacementGap,
    UnassignedRequirement,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
struct CampaignReceipt {
    generated: u64,
    complete: u64,
    satisfies: u64,
    violates: u64,
    digest: u64,
}

impl CampaignReceipt {
    fn record(&mut self, case: &PlainCase, projection: &PlainProjection) {
        self.generated += 1;
        self.complete += u64::from(projection.complete);
        if projection.violations.is_empty() {
            self.satisfies += 1;
        } else {
            self.violates += 1;
        }
        self.digest = fnv1a(self.digest, format!("{case:?}{projection:?}").as_bytes());
    }
}

fn fnv1a(previous: u64, bytes: &[u8]) -> u64 {
    let mut hash = if previous == 0 {
        0xcbf2_9ce4_8422_2325
    } else {
        previous
    };
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

fn op_local(index: usize) -> String {
    format!("operation-{index}")
}

fn req_local(index: usize) -> String {
    format!("requirement-{index}")
}

fn resource_local(index: usize) -> String {
    format!("resource-{index}")
}

fn sorted_references(mut references: Vec<String>) -> Vec<String> {
    references.sort();
    references.dedup();
    references
}

// This is the independent oracle. It consumes only plain integers/indices and
// does not call any switchyard-core constructor, arithmetic, interval, checker,
// outcome, or violation function.
fn oracle_projection(case: &PlainCase) -> PlainProjection {
    let complete = case
        .operations
        .iter()
        .enumerate()
        .all(|(index, operation)| {
            operation.duration > 0
                && operation.start >= 0
                && operation.start + operation.duration as i64 <= HORIZON_END
                && operation.eligible.contains(&operation.assigned)
                && operation.assigned < case.resources.len()
                && index < 3
        });
    if !complete {
        return PlainProjection {
            complete: false,
            violations: Vec::new(),
        };
    }

    let mut violations = Vec::new();
    for (before, after) in &case.precedence {
        let before_end = case.operations[*before].start + case.operations[*before].duration as i64;
        let after_start = case.operations[*after].start;
        if before_end > after_start {
            violations.push(PlainViolation {
                family: PlainFamily::Precedence,
                constraint: format!("precedence-{before}-{after}"),
                references: sorted_references(vec![op_local(*before), op_local(*after)]),
                region: Some((after_start, before_end)),
                observed: None,
                limit: None,
            });
        }
    }

    for (resource_index, resource) in case.resources.iter().enumerate() {
        let mut assigned: Vec<_> = case
            .operations
            .iter()
            .enumerate()
            .filter(|(_, operation)| operation.assigned == resource_index)
            .collect();
        assigned.sort_by_key(|(index, operation)| {
            (
                operation.start,
                operation.start + operation.duration as i64,
                *index,
            )
        });
        for right in 0..assigned.len() {
            for left in 0..right {
                let (left_index, left_operation) = assigned[left];
                let (right_index, right_operation) = assigned[right];
                let required = left_operation.start
                    + left_operation.duration as i64
                    + resource.separation as i64;
                if required > right_operation.start {
                    violations.push(PlainViolation {
                        family: PlainFamily::Exclusive,
                        constraint: format!("exclusive-{resource_index}"),
                        references: sorted_references(vec![
                            resource_local(resource_index),
                            req_local(left_index),
                            op_local(left_index),
                            req_local(right_index),
                            op_local(right_index),
                        ]),
                        region: Some((right_operation.start, required)),
                        observed: None,
                        limit: None,
                    });
                }
            }
        }

        let mut boundaries = BTreeSet::from([0, HORIZON_END]);
        for (_, operation) in &assigned {
            boundaries.insert(operation.start);
            boundaries.insert(operation.start + operation.duration as i64);
        }
        for (start, end, _) in &resource.segments {
            boundaries.insert(*start);
            boundaries.insert(*end);
        }
        let ticks: Vec<_> = boundaries.into_iter().collect();
        for region in ticks.windows(2) {
            let active: Vec<_> = assigned
                .iter()
                .filter(|(_, operation)| {
                    operation.start < region[1]
                        && region[0] < operation.start + operation.duration as i64
                })
                .collect();
            let observed: u64 = active.iter().map(|(_, operation)| operation.demand).sum();
            let capacity = resource
                .segments
                .iter()
                .find(|(start, end, _)| *start <= region[0] && region[0] < *end)
                .map(|(_, _, capacity)| *capacity)
                .expect("plain resource profile covers the frozen horizon");
            if observed > capacity {
                let mut references = vec![resource_local(resource_index)];
                for (index, _) in active {
                    references.push(req_local(*index));
                    references.push(op_local(*index));
                }
                violations.push(PlainViolation {
                    family: PlainFamily::Cumulative,
                    constraint: format!("cumulative-{resource_index}"),
                    references: sorted_references(references),
                    region: Some((region[0], region[1])),
                    observed: Some(observed),
                    limit: Some(capacity),
                });
            }
        }
    }
    violations.sort();
    violations.dedup();
    PlainProjection {
        complete: true,
        violations,
    }
}

fn artifact(owner: &OwnerId, kind: ArtifactKind, local: String) -> ArtifactRef {
    reference(owner, kind, &local)
}

fn add_constraint(
    draft: &mut ScenarioDraft,
    owner: &OwnerId,
    local: String,
    semantics: ConstraintSemantics,
    rule_references: &mut Vec<ArtifactRef>,
) {
    let constraint = artifact(owner, ArtifactKind::Constraint, local);
    draft.add_constraint(
        Constraint::typed(
            header(constraint.clone(), semantics.references()),
            ConstraintCategory::Hard,
            semantics,
        )
        .unwrap(),
    );
    rule_references.push(constraint);
}

fn production_projection_with_defect(
    case: &PlainCase,
    reverse: bool,
    defect: Option<CandidateDefect>,
) -> PlainProjection {
    let fixture_owner = owner();
    let source = reference(&fixture_owner, ArtifactKind::Source, "oracle-source");
    let transform = reference(
        &fixture_owner,
        ArtifactKind::TransformationReceipt,
        "oracle-transform",
    );
    let time = reference(&fixture_owner, ArtifactKind::TimeDomain, "oracle-time");
    let scenario = reference(&fixture_owner, ArtifactKind::Scenario, "oracle-scenario");
    let authorization = reference(
        &fixture_owner,
        ArtifactKind::Authorization,
        "oracle-authorization",
    );
    let horizon = HalfOpenInterval::new(Tick::new(0), Tick::new(HORIZON_END)).unwrap();
    let time_domain = TimeDomain::new(
        header(time, vec![source.clone(), transform.clone()]),
        source.clone(),
        transform.clone(),
        ValidatedText::try_from("oracle-origin").unwrap(),
        Scale::new(1).unwrap(),
        horizon,
        FiniteExpansion::new(false, None),
    )
    .unwrap();
    let mut draft = ScenarioDraft::new(
        ContractVersion::WP001,
        header(
            scenario.clone(),
            vec![time_domain.header().reference().clone()],
        ),
        ValidatedText::try_from("research").unwrap(),
        ValidatedText::try_from("developer").unwrap(),
        time_domain,
        StructuralLimits::new(256, 16, 16).unwrap(),
    )
    .unwrap();
    draft.add_basis_artifact(header(transform, vec![source.clone()]));
    draft.add_source(
        SourceRecord::new(
            header(source.clone(), Vec::new()),
            SourceClass::Synthetic,
            None,
            None,
            None,
            RedistributionPosture::NotApplicable,
            PayloadPosture::RepositoryFixture,
        )
        .unwrap(),
    );
    draft.add_authorization(
        AuthorizationDecision::new(
            header(authorization.clone(), vec![source.clone()]),
            source.clone(),
            ValidatedText::try_from("research").unwrap(),
            ValidatedText::try_from("developer").unwrap(),
            AuthorizationAction::Allow,
        )
        .unwrap(),
    );

    let request = artifact(&fixture_owner, ArtifactKind::Request, "request".to_owned());
    let alternative = artifact(
        &fixture_owner,
        ArtifactKind::Alternative,
        "alternative".to_owned(),
    );
    let operations: Vec<_> = (0..case.operations.len())
        .map(|index| artifact(&fixture_owner, ArtifactKind::Operation, op_local(index)))
        .collect();
    let resources: Vec<_> = (0..case.resources.len())
        .map(|index| {
            artifact(
                &fixture_owner,
                ArtifactKind::Resource,
                resource_local(index),
            )
        })
        .collect();
    let requirements: Vec<_> = (0..case.operations.len())
        .map(|index| artifact(&fixture_owner, ArtifactKind::Requirement, req_local(index)))
        .collect();

    if !operations.is_empty() {
        draft.add_request(
            NeutralRequest::new(header(request.clone(), vec![scenario.clone()])).unwrap(),
        );
        let mut indices: Vec<_> = (0..operations.len()).collect();
        if reverse {
            indices.reverse();
        }
        for index in &indices {
            let operation = &case.operations[*index];
            draft.add_operation(
                NeutralOperation::new(
                    header(operations[*index].clone(), vec![request.clone()]),
                    request.clone(),
                    u32::try_from(*index).unwrap(),
                    Duration::new(operation.duration).unwrap(),
                    horizon,
                )
                .unwrap(),
            );
        }
        draft.add_alternative(
            NeutralAlternative::new(
                header(
                    alternative.clone(),
                    std::iter::once(request.clone())
                        .chain(operations.iter().cloned())
                        .collect(),
                ),
                request.clone(),
                operations.clone(),
            )
            .unwrap(),
        );
    }

    let mut resource_indices: Vec<_> = (0..resources.len()).collect();
    if reverse {
        resource_indices.reverse();
    }
    for index in resource_indices {
        let segments = case.resources[index]
            .segments
            .iter()
            .map(|(start, end, capacity)| {
                CapacitySegment::new(
                    HalfOpenInterval::new(Tick::new(*start), Tick::new(*end)).unwrap(),
                    ExactQuantity::new(*capacity, "capacity", Scale::new(1).unwrap()).unwrap(),
                )
            })
            .collect();
        draft.add_resource(
            NeutralResource::with_capacity_profile(
                header(resources[index].clone(), vec![scenario.clone()]),
                segments,
            )
            .unwrap(),
        );
    }
    let mut requirement_indices: Vec<_> = (0..requirements.len()).collect();
    if reverse {
        requirement_indices.reverse();
    }
    for index in requirement_indices {
        let operation = &case.operations[index];
        let eligible: Vec<_> = operation
            .eligible
            .iter()
            .map(|resource| resources[*resource].clone())
            .collect();
        draft.add_requirement(
            OperationRequirement::new(
                header(
                    requirements[index].clone(),
                    std::iter::once(operations[index].clone())
                        .chain(eligible.iter().cloned())
                        .collect(),
                ),
                operations[index].clone(),
                eligible,
                ExactQuantity::new(operation.demand, "capacity", Scale::new(1).unwrap()).unwrap(),
            )
            .unwrap(),
        );
    }

    let mut rule_references = Vec::new();
    if !operations.is_empty() {
        add_constraint(
            &mut draft,
            &fixture_owner,
            "selection".to_owned(),
            ConstraintSemantics::Selection {
                request: request.clone(),
            },
            &mut rule_references,
        );
    }
    for (index, operation) in operations.iter().enumerate() {
        add_constraint(
            &mut draft,
            &fixture_owner,
            format!("domain-{index}"),
            ConstraintSemantics::DomainRange {
                operation: operation.clone(),
            },
            &mut rule_references,
        );
        add_constraint(
            &mut draft,
            &fixture_owner,
            format!("window-{index}"),
            ConstraintSemantics::TimeWindow {
                operation: operation.clone(),
            },
            &mut rule_references,
        );
    }
    for (before, after) in &case.precedence {
        add_constraint(
            &mut draft,
            &fixture_owner,
            format!("precedence-{before}-{after}"),
            ConstraintSemantics::Precedence {
                before: operations[*before].clone(),
                after: operations[*after].clone(),
                minimum_lag: 0,
            },
            &mut rule_references,
        );
    }
    for (index, resource) in resources.iter().enumerate() {
        add_constraint(
            &mut draft,
            &fixture_owner,
            format!("exclusive-{index}"),
            ConstraintSemantics::ExclusiveResource {
                resource: resource.clone(),
                separation: case.resources[index].separation,
            },
            &mut rule_references,
        );
        add_constraint(
            &mut draft,
            &fixture_owner,
            format!("cumulative-{index}"),
            ConstraintSemantics::CumulativeResource {
                resource: resource.clone(),
            },
            &mut rule_references,
        );
    }

    for dimension in BasisDimension::ALL {
        let applicable = match dimension {
            BasisDimension::Request if !operations.is_empty() => vec![request.clone()],
            BasisDimension::ResourceCapacity => resources.clone(),
            BasisDimension::Rule => rule_references.clone(),
            BasisDimension::Provenance => vec![source.clone(), authorization.clone()],
            _ => Vec::new(),
        };
        let posture = if applicable.is_empty() {
            Applicability::NotApplicable {
                owner: fixture_owner.clone(),
                rationale: ValidatedText::try_from("not-applicable").unwrap(),
            }
        } else {
            Applicability::Applicable(applicable)
        };
        draft.add_basis_declaration(BasisDeclaration::new(dimension, posture));
    }
    let basis = match admit(draft) {
        AdmissionOutcome::Accepted(value) => value,
        AdmissionOutcome::Rejected(value) => panic!("production projection rejected: {value:?}"),
    };

    let mut placements: Vec<_> = case
        .operations
        .iter()
        .enumerate()
        .map(|(index, operation)| {
            OperationPlacement::new(operations[index].clone(), Tick::new(operation.start))
        })
        .collect();
    let mut assignments: Vec<_> = case
        .operations
        .iter()
        .enumerate()
        .map(|(index, operation)| {
            RequirementAssignment::new(
                requirements[index].clone(),
                resources[operation.assigned].clone(),
            )
        })
        .collect();
    if reverse {
        placements.reverse();
        assignments.reverse();
    }
    let mut selections = if operations.is_empty() {
        Vec::new()
    } else {
        vec![AlternativeSelection::new(request, alternative)]
    };
    match defect {
        Some(CandidateDefect::NoSelection) => selections.clear(),
        Some(CandidateDefect::PlacementGap) => placements.clear(),
        Some(CandidateDefect::UnassignedRequirement) => assignments.clear(),
        None => {}
    }
    let candidate = Candidate::new(
        artifact(
            &fixture_owner,
            ArtifactKind::Candidate,
            "candidate".to_owned(),
        ),
        basis.scenario_reference().clone(),
        basis.artifact_order().to_vec(),
        CheckerContractVersion::WP002,
        selections,
        placements,
        assignments,
    );
    let result = check_candidate(&basis, &candidate, EvaluationLimits::default());
    let complete = matches!(
        result.primary(),
        PrimaryOutcome::FeasibleCandidate | PrimaryOutcome::CandidateViolatesConstraints
    );
    let mut violations: Vec<_> = result
        .violations()
        .iter()
        .filter_map(|violation| {
            let family = match violation.family() {
                ViolationFamily::Precedence => PlainFamily::Precedence,
                ViolationFamily::ExclusiveResource => PlainFamily::Exclusive,
                ViolationFamily::CumulativeResource => PlainFamily::Cumulative,
                ViolationFamily::DomainRange | ViolationFamily::TimeWindow => return None,
            };
            Some(PlainViolation {
                family,
                constraint: violation.constraint().id().local().to_owned(),
                references: violation
                    .references()
                    .iter()
                    .map(|item| item.id().local().to_owned())
                    .collect(),
                region: violation
                    .region()
                    .map(|region| (region.start().get(), region.end().get())),
                observed: violation.observed().map(ExactQuantity::value),
                limit: violation.limit().map(ExactQuantity::value),
            })
        })
        .collect();
    violations.sort();
    PlainProjection {
        complete,
        violations,
    }
}

fn production_projection(case: &PlainCase, reverse: bool) -> PlainProjection {
    production_projection_with_defect(case, reverse, None)
}

fn check_case(case: &PlainCase, receipt: &mut CampaignReceipt, check_reverse: bool) {
    let oracle = oracle_projection(case);
    let production = production_projection(case, false);
    assert_eq!(production, oracle, "oracle mismatch for {case:?}");
    if check_reverse {
        assert_eq!(
            production_projection(case, true),
            production,
            "permutation mismatch for {case:?}"
        );
    }
    receipt.record(case, &oracle);
}

fn operation_options(resource_count: usize, multi: bool) -> Vec<PlainOperation> {
    let mut values = Vec::new();
    for duration in 1..=2 {
        for start in 0..=HORIZON_END - duration as i64 {
            for demand in 1..=2 {
                if multi {
                    for mask in 1_usize..(1_usize << resource_count) {
                        let eligible: Vec<_> = (0..resource_count)
                            .filter(|resource| mask & (1 << resource) != 0)
                            .collect();
                        for assigned in &eligible {
                            values.push(PlainOperation {
                                duration,
                                demand,
                                start,
                                eligible: eligible.clone(),
                                assigned: *assigned,
                            });
                        }
                    }
                } else {
                    values.push(PlainOperation {
                        duration,
                        demand,
                        start,
                        eligible: (0..resource_count).collect(),
                        assigned: 0,
                    });
                }
            }
        }
    }
    values
}

fn enumerate_operations<F: FnMut(Vec<PlainOperation>)>(
    options: &[PlainOperation],
    count: usize,
    current: &mut Vec<PlainOperation>,
    callback: &mut F,
) {
    if current.len() == count {
        callback(current.clone());
        return;
    }
    for option in options {
        current.push(option.clone());
        enumerate_operations(options, count, current, callback);
        current.pop();
    }
}

fn forward_edges(operation_count: usize, mask: usize) -> Vec<(usize, usize)> {
    let mut bit = 0;
    let mut edges = Vec::new();
    for before in 0..operation_count {
        for after in before + 1..operation_count {
            if mask & (1 << bit) != 0 {
                edges.push((before, after));
            }
            bit += 1;
        }
    }
    edges
}

fn run_base(max_operations: usize, check_reverse: bool) -> CampaignReceipt {
    let mut receipt = CampaignReceipt::default();
    for resource_count in 1..=2 {
        let options = operation_options(resource_count, false);
        for capacity_mask in 0_usize..(1 << resource_count) {
            for separation_mask in 0_usize..(1 << resource_count) {
                let resources: Vec<_> = (0..resource_count)
                    .map(|index| PlainResource {
                        segments: vec![(0, HORIZON_END, 1 + ((capacity_mask >> index) & 1) as u64)],
                        separation: ((separation_mask >> index) & 1) as u64,
                    })
                    .collect();
                for operation_count in 0..=max_operations {
                    enumerate_operations(
                        &options,
                        operation_count,
                        &mut Vec::new(),
                        &mut |mut operations| {
                            for (index, operation) in operations.iter_mut().enumerate() {
                                operation.assigned = index % resource_count;
                            }
                            let edge_count =
                                operation_count * operation_count.saturating_sub(1) / 2;
                            for precedence_mask in 0_usize..(1 << edge_count) {
                                check_case(
                                    &PlainCase {
                                        operations: operations.clone(),
                                        resources: resources.clone(),
                                        precedence: forward_edges(operation_count, precedence_mask),
                                    },
                                    &mut receipt,
                                    check_reverse,
                                );
                            }
                        },
                    );
                }
            }
        }
    }
    receipt
}

fn run_profile(max_operations: usize, check_reverse: bool) -> CampaignReceipt {
    let mut receipt = CampaignReceipt::default();
    let options = operation_options(1, false);
    for boundary in 1..=3 {
        for left_capacity in 1..=2 {
            for right_capacity in 1..=2 {
                for operation_count in 0..=max_operations {
                    enumerate_operations(
                        &options,
                        operation_count,
                        &mut Vec::new(),
                        &mut |operations| {
                            check_case(
                                &PlainCase {
                                    operations,
                                    resources: vec![PlainResource {
                                        segments: vec![
                                            (0, boundary, left_capacity),
                                            (boundary, HORIZON_END, right_capacity),
                                        ],
                                        separation: 0,
                                    }],
                                    precedence: Vec::new(),
                                },
                                &mut receipt,
                                check_reverse,
                            );
                        },
                    );
                }
            }
        }
    }
    receipt
}

fn run_multi(max_operations: usize, check_reverse: bool) -> CampaignReceipt {
    let mut receipt = CampaignReceipt::default();
    let options = operation_options(2, true);
    for capacity_mask in 0_usize..4 {
        let resources: Vec<_> = (0..2)
            .map(|index| PlainResource {
                segments: vec![(0, HORIZON_END, 1 + ((capacity_mask >> index) & 1) as u64)],
                separation: 0,
            })
            .collect();
        for operation_count in 0..=max_operations {
            enumerate_operations(
                &options,
                operation_count,
                &mut Vec::new(),
                &mut |operations| {
                    check_case(
                        &PlainCase {
                            operations,
                            resources: resources.clone(),
                            precedence: Vec::new(),
                        },
                        &mut receipt,
                        check_reverse,
                    );
                },
            );
        }
    }
    receipt
}

#[test]
fn oracle_domain_001_smoke_and_permutation_projection_agree() {
    let base = run_base(1, true);
    let profile = run_profile(1, true);
    let multi = run_multi(1, true);
    assert_eq!(base.generated, 300);
    assert_eq!(profile.generated, 180);
    assert_eq!(multi.generated, 228);
    assert_eq!(base.complete + profile.complete + multi.complete, 708);
}

#[test]
fn independent_oracle_and_production_agree_on_candidate_invalidity() {
    let case = PlainCase {
        operations: vec![PlainOperation {
            duration: 1,
            demand: 1,
            start: 0,
            eligible: vec![0],
            assigned: 0,
        }],
        resources: vec![PlainResource {
            segments: vec![(0, HORIZON_END, 1)],
            separation: 0,
        }],
        precedence: Vec::new(),
    };
    let invalid = PlainProjection {
        complete: false,
        violations: Vec::new(),
    };
    for defect in [
        CandidateDefect::NoSelection,
        CandidateDefect::PlacementGap,
        CandidateDefect::UnassignedRequirement,
    ] {
        assert_eq!(
            production_projection_with_defect(&case, false, Some(defect)),
            invalid
        );
    }
}

#[test]
#[ignore = "retained ORACLE-DOMAIN-001 exhaustive campaign; run explicitly in release mode"]
fn oracle_domain_001_exhaustive() {
    let base = run_base(3, false);
    let profile = run_profile(2, false);
    let multi = run_multi(2, false);
    assert_eq!(base.generated, 447_180);
    assert_eq!(profile.generated, 2_532);
    assert_eq!(multi.generated, 12_772);
    assert_eq!(base.complete, base.generated);
    assert_eq!(profile.complete, profile.generated);
    assert_eq!(multi.complete, multi.generated);
    eprintln!("ORACLE-DOMAIN-001 base={base:?} profile={profile:?} multi={multi:?}");
}
