//! WP-003 invented job-shop control over the unchanged WP-002 boundary.

mod support;

use support::{Options, header, owner, reference, synthetic_scenario};
use switchyard_core::*;

fn accepted(draft: ScenarioDraft) -> Box<AcceptedBasis> {
    match admit(draft) {
        AdmissionOutcome::Accepted(value) => value,
        AdmissionOutcome::Rejected(value) => panic!("unexpected rejection: {value:?}"),
    }
}

fn single_operation_case(options: Options, start: i64) -> (Box<AcceptedBasis>, Candidate) {
    let fixture_owner = owner();
    let basis = accepted(synthetic_scenario(Options {
        typed_constraint: true,
        ..options
    }));
    let candidate = Candidate::new(
        reference(&fixture_owner, ArtifactKind::Candidate, "jobshop-candidate"),
        basis.scenario_reference().clone(),
        basis.artifact_order().to_vec(),
        CheckerContractVersion::WP002,
        vec![AlternativeSelection::new(
            reference(&fixture_owner, ArtifactKind::Request, "request-a"),
            reference(&fixture_owner, ArtifactKind::Alternative, "alternative-a"),
        )],
        vec![OperationPlacement::new(
            reference(&fixture_owner, ArtifactKind::Operation, "operation-a"),
            Tick::new(start),
        )],
        vec![RequirementAssignment::new(
            reference(&fixture_owner, ArtifactKind::Requirement, "requirement-a"),
            reference(&fixture_owner, ArtifactKind::Resource, "resource-a"),
        )],
    );
    (basis, candidate)
}

fn with_parts(
    candidate: &Candidate,
    placements: Vec<OperationPlacement>,
    assignments: Vec<RequirementAssignment>,
) -> Candidate {
    Candidate::new(
        candidate.reference().clone(),
        candidate.basis().clone(),
        candidate.basis_artifacts().to_vec(),
        candidate.checker_contract(),
        candidate.selections().to_vec(),
        placements,
        assignments,
    )
}

fn saturation_case() -> (Box<AcceptedBasis>, Candidate) {
    let fixture_owner = owner();
    let mut draft = synthetic_scenario(Options {
        typed_constraint: true,
        ..Options::default()
    });
    let request = reference(&fixture_owner, ArtifactKind::Request, "request-a");
    let first = reference(&fixture_owner, ArtifactKind::Operation, "operation-a");
    let second = reference(&fixture_owner, ArtifactKind::Operation, "operation-b");
    let resource = reference(&fixture_owner, ArtifactKind::Resource, "resource-a");
    let second_requirement = reference(&fixture_owner, ArtifactKind::Requirement, "requirement-b");
    draft.add_operation(
        NeutralOperation::new(
            header(second.clone(), vec![request.clone()]),
            request.clone(),
            1,
            Duration::new(10).unwrap(),
            HalfOpenInterval::new(Tick::new(0), Tick::new(100)).unwrap(),
        )
        .unwrap(),
    );
    let alternative = reference(
        &fixture_owner,
        ArtifactKind::Alternative,
        "jobshop-alternative",
    );
    draft.add_alternative(
        NeutralAlternative::new(
            header(
                alternative.clone(),
                vec![request.clone(), first.clone(), second.clone()],
            ),
            request.clone(),
            vec![first.clone(), second.clone()],
        )
        .unwrap(),
    );
    draft.add_requirement(
        OperationRequirement::new(
            header(
                second_requirement.clone(),
                vec![second.clone(), resource.clone()],
            ),
            second.clone(),
            vec![resource.clone()],
            ExactQuantity::new(2, "capacity", Scale::new(1).unwrap()).unwrap(),
        )
        .unwrap(),
    );
    let cumulative = reference(
        &fixture_owner,
        ArtifactKind::Constraint,
        "workcell-capacity",
    );
    draft.add_constraint(
        Constraint::typed(
            header(cumulative.clone(), vec![resource.clone()]),
            ConstraintCategory::Hard,
            ConstraintSemantics::CumulativeResource {
                resource: resource.clone(),
            },
        )
        .unwrap(),
    );
    assert!(draft.add_applicable_revision(BasisDimension::Rule, cumulative));
    let basis = accepted(draft);
    let candidate = Candidate::new(
        reference(&fixture_owner, ArtifactKind::Candidate, "saturated-jobshop"),
        basis.scenario_reference().clone(),
        basis.artifact_order().to_vec(),
        CheckerContractVersion::WP002,
        vec![AlternativeSelection::new(request, alternative)],
        vec![
            OperationPlacement::new(first, Tick::new(10)),
            OperationPlacement::new(second, Tick::new(10)),
        ],
        vec![
            RequirementAssignment::new(
                reference(&fixture_owner, ArtifactKind::Requirement, "requirement-a"),
                resource.clone(),
            ),
            RequirementAssignment::new(second_requirement, resource),
        ],
    );
    (basis, candidate)
}

#[test]
fn simultaneous_workcell_saturation_is_candidate_local() {
    let (basis, candidate) = saturation_case();
    let result = check_candidate(&basis, &candidate, EvaluationLimits::default());
    assert_eq!(
        result.primary(),
        PrimaryOutcome::CandidateViolatesConstraints
    );
    let violation = result
        .violations()
        .iter()
        .find(|item| item.family() == ViolationFamily::CumulativeResource)
        .expect("exact capacity violation");
    assert_eq!(
        violation.region(),
        Some(HalfOpenInterval::new(Tick::new(10), Tick::new(20)).unwrap())
    );
    assert_eq!(violation.observed().unwrap().value(), 3);
    assert_eq!(violation.limit().unwrap().value(), 2);
    assert!(violation.references().len() >= 5);
    assert_eq!(result.objective_posture(), ObjectivePosture::NotEvaluated);
    assert_eq!(
        result.authority_posture(),
        AuthorityPosture::AnalyticalOnlyNoOperationalAuthority
    );
}

#[test]
fn omitted_required_operation_is_invalid_not_success_or_infeasibility() {
    let (basis, candidate) = single_operation_case(Options::default(), 10);
    let omitted = with_parts(&candidate, Vec::new(), candidate.assignments().to_vec());
    let result = check_candidate(&basis, &omitted, EvaluationLimits::default());
    assert_eq!(result.primary(), PrimaryOutcome::InvalidInputOrModel);
    assert!(result.violations().is_empty());
    assert_eq!(result.evaluation_posture(), EvaluationPosture::Unqualified);
}

#[test]
fn hard_latest_finish_checks_only_the_supplied_candidate() {
    let (basis, candidate) = single_operation_case(
        Options {
            narrow_window: true,
            ..Options::default()
        },
        45,
    );
    let result = check_candidate(&basis, &candidate, EvaluationLimits::default());
    assert_eq!(
        result.primary(),
        PrimaryOutcome::CandidateViolatesConstraints
    );
    assert_eq!(result.violations().len(), 1);
    assert_eq!(result.violations()[0].family(), ViolationFamily::TimeWindow);
    assert_eq!(result.objective_posture(), ObjectivePosture::NotEvaluated);
}

#[test]
fn equal_time_input_permutation_preserves_truth_and_evidence_order() {
    let (basis, candidate) = saturation_case();
    let mut placements = candidate.placements().to_vec();
    let mut assignments = candidate.assignments().to_vec();
    placements.reverse();
    assignments.reverse();
    let permuted = with_parts(&candidate, placements, assignments);
    let forward = check_candidate(&basis, &candidate, EvaluationLimits::default());
    let reverse = check_candidate(&basis, &permuted, EvaluationLimits::default());
    assert_eq!(forward.primary(), reverse.primary());
    assert_eq!(forward.violations(), reverse.violations());
    assert_eq!(forward.qualification(), reverse.qualification());
}

#[test]
fn protected_narrative_without_supported_semantics_fails_closed() {
    let fixture_owner = owner();
    let mut draft = synthetic_scenario(Options {
        typed_constraint: true,
        ..Options::default()
    });
    let operation = reference(&fixture_owner, ArtifactKind::Operation, "operation-a");
    let protected = reference(
        &fixture_owner,
        ArtifactKind::Constraint,
        "protected-operation",
    );
    draft.add_constraint(
        Constraint::new(
            header(protected.clone(), vec![operation.clone()]),
            ConstraintCategory::Protected,
            ConstraintFamily::ProtectedObligation,
            vec![operation],
        )
        .unwrap(),
    );
    assert!(draft.add_applicable_revision(BasisDimension::Rule, protected));
    let basis = accepted(draft);
    let (_, seed) = single_operation_case(Options::default(), 10);
    let candidate = Candidate::new(
        seed.reference().clone(),
        basis.scenario_reference().clone(),
        basis.artifact_order().to_vec(),
        CheckerContractVersion::WP002,
        seed.selections().to_vec(),
        seed.placements().to_vec(),
        seed.assignments().to_vec(),
    );
    let result = check_candidate(&basis, &candidate, EvaluationLimits::default());
    assert_eq!(result.primary(), PrimaryOutcome::InvalidInputOrModel);
    assert!(
        result
            .diagnostics()
            .iter()
            .any(|item| { item.code() == EvaluationCode::UnsupportedConstraintSemantics })
    );
}

#[test]
fn undeclared_preemption_is_rejected_as_duplicate_placement() {
    let (basis, candidate) = single_operation_case(Options::default(), 10);
    let operation = candidate.placements()[0].operation().clone();
    let segmented = with_parts(
        &candidate,
        vec![
            OperationPlacement::new(operation.clone(), Tick::new(10)),
            OperationPlacement::new(operation, Tick::new(16)),
        ],
        candidate.assignments().to_vec(),
    );
    let result = check_candidate(&basis, &segmented, EvaluationLimits::default());
    assert_eq!(result.primary(), PrimaryOutcome::InvalidInputOrModel);
    assert!(
        result
            .assumptions()
            .contains(&EvaluationAssumption::NonPreemptiveOperations)
    );
}

#[test]
fn declared_queue_label_is_inert_policy_evidence() {
    let draft = synthetic_scenario(Options {
        typed_constraint: true,
        policy_label: true,
        ..Options::default()
    });
    let basis = accepted(draft);
    let (_, seed) = single_operation_case(Options::default(), 10);
    let candidate = Candidate::new(
        seed.reference().clone(),
        basis.scenario_reference().clone(),
        basis.artifact_order().to_vec(),
        CheckerContractVersion::WP002,
        seed.selections().to_vec(),
        seed.placements().to_vec(),
        seed.assignments().to_vec(),
    );
    let result = check_candidate(&basis, &candidate, EvaluationLimits::default());
    assert_eq!(result.primary(), PrimaryOutcome::FeasibleCandidate);
    assert_eq!(result.objective_posture(), ObjectivePosture::NotEvaluated);
    assert!(
        result
            .qualification()
            .unwrap()
            .checked_rules()
            .contains(&CheckedRule::TimeWindow)
    );
}

#[test]
fn independent_valid_branch_remains_in_checked_inventory() {
    let fixture_owner = owner();
    let mut draft = synthetic_scenario(Options {
        typed_constraint: true,
        ..Options::default()
    });
    let scenario = reference(&fixture_owner, ArtifactKind::Scenario, "scenario");
    let request = reference(&fixture_owner, ArtifactKind::Request, "request-b");
    let operation = reference(&fixture_owner, ArtifactKind::Operation, "operation-b");
    let alternative = reference(&fixture_owner, ArtifactKind::Alternative, "alternative-b");
    let resource = reference(&fixture_owner, ArtifactKind::Resource, "resource-b");
    let requirement = reference(&fixture_owner, ArtifactKind::Requirement, "requirement-b");
    let deadline = reference(&fixture_owner, ArtifactKind::Constraint, "deadline-b");
    draft
        .add_request(NeutralRequest::new(header(request.clone(), vec![scenario.clone()])).unwrap());
    draft.add_operation(
        NeutralOperation::new(
            header(operation.clone(), vec![request.clone()]),
            request.clone(),
            0,
            Duration::new(10).unwrap(),
            HalfOpenInterval::new(Tick::new(0), Tick::new(20)).unwrap(),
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
    draft.add_resource(
        NeutralResource::new(
            header(resource.clone(), vec![scenario]),
            ExactQuantity::new(1, "capacity", Scale::new(1).unwrap()).unwrap(),
        )
        .unwrap(),
    );
    draft.add_requirement(
        OperationRequirement::new(
            header(
                requirement.clone(),
                vec![operation.clone(), resource.clone()],
            ),
            operation.clone(),
            vec![resource.clone()],
            ExactQuantity::new(1, "capacity", Scale::new(1).unwrap()).unwrap(),
        )
        .unwrap(),
    );
    draft.add_constraint(
        Constraint::typed(
            header(deadline.clone(), vec![operation.clone()]),
            ConstraintCategory::Hard,
            ConstraintSemantics::TimeWindow {
                operation: operation.clone(),
            },
        )
        .unwrap(),
    );
    assert!(draft.add_applicable_revision(BasisDimension::Request, request.clone()));
    assert!(draft.add_applicable_revision(BasisDimension::ResourceCapacity, resource.clone()));
    assert!(draft.add_applicable_revision(BasisDimension::Rule, deadline.clone()));
    let basis = accepted(draft);
    let candidate = Candidate::new(
        reference(
            &fixture_owner,
            ArtifactKind::Candidate,
            "independent-branches",
        ),
        basis.scenario_reference().clone(),
        basis.artifact_order().to_vec(),
        CheckerContractVersion::WP002,
        vec![
            AlternativeSelection::new(
                reference(&fixture_owner, ArtifactKind::Request, "request-a"),
                reference(&fixture_owner, ArtifactKind::Alternative, "alternative-a"),
            ),
            AlternativeSelection::new(request, alternative),
        ],
        vec![
            OperationPlacement::new(
                reference(&fixture_owner, ArtifactKind::Operation, "operation-a"),
                Tick::new(10),
            ),
            OperationPlacement::new(operation.clone(), Tick::new(15)),
        ],
        vec![
            RequirementAssignment::new(
                reference(&fixture_owner, ArtifactKind::Requirement, "requirement-a"),
                reference(&fixture_owner, ArtifactKind::Resource, "resource-a"),
            ),
            RequirementAssignment::new(requirement, resource),
        ],
    );
    let result = check_candidate(&basis, &candidate, EvaluationLimits::default());
    assert_eq!(
        result.primary(),
        PrimaryOutcome::CandidateViolatesConstraints
    );
    assert_eq!(result.violations().len(), 1);
    assert_eq!(result.violations()[0].constraint(), &deadline);
    assert!(result.violations()[0].references().contains(&operation));
    assert_eq!(
        result.qualification().unwrap().checked_constraints().len(),
        2
    );
}
