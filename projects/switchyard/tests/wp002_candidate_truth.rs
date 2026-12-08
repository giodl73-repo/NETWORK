mod support;

use support::{Options, header, owner, reference, synthetic_scenario};
use switchyard_core::*;

fn accepted(options: Options) -> Box<AcceptedBasis> {
    match admit(synthetic_scenario(options)) {
        AdmissionOutcome::Accepted(value) => value,
        AdmissionOutcome::Rejected(value) => panic!("unexpected rejection: {value:?}"),
    }
}

fn candidate(start: i64, options: Options) -> (Box<AcceptedBasis>, Candidate) {
    let fixture_owner = owner();
    let basis = accepted(Options {
        typed_constraint: true,
        ..options
    });
    let value = Candidate::new(
        reference(&fixture_owner, ArtifactKind::Candidate, "candidate-a"),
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
    (basis, value)
}

#[test]
fn complete_candidate_is_feasible_and_fully_qualified() {
    let (basis, value) = candidate(10, Options::default());
    let result = check_candidate(&basis, &value, EvaluationLimits::default());
    assert_eq!(result.primary(), PrimaryOutcome::FeasibleCandidate);
    assert!(result.violations().is_empty());
    assert_eq!(result.candidate(), value.reference());
    assert_eq!(result.basis(), basis.scenario_reference());
    assert_eq!(result.basis_artifacts(), basis.artifact_order());
    assert_eq!(
        result.authority_posture(),
        AuthorityPosture::AnalyticalOnlyNoOperationalAuthority
    );
    assert_eq!(result.objective_posture(), ObjectivePosture::NotEvaluated);
    let qualification = result.qualification().expect("complete qualification");
    assert!(
        qualification
            .checked_rules()
            .contains(&CheckedRule::TimeWindow)
    );
}

#[test]
fn time_window_failure_is_candidate_local_not_model_infeasibility() {
    let (basis, value) = candidate(
        0,
        Options {
            narrow_window: true,
            ..Options::default()
        },
    );
    let result = check_candidate(&basis, &value, EvaluationLimits::default());
    assert_eq!(
        result.primary(),
        PrimaryOutcome::CandidateViolatesConstraints
    );
    assert_eq!(result.violations()[0].family(), ViolationFamily::TimeWindow);
}

#[test]
fn legacy_constraint_and_incomplete_candidate_are_invalid() {
    let fixture_owner = owner();
    let legacy = accepted(Options::default());
    let malformed = Candidate::new(
        reference(&fixture_owner, ArtifactKind::Candidate, "candidate-a"),
        legacy.scenario_reference().clone(),
        legacy.artifact_order().to_vec(),
        CheckerContractVersion::WP002,
        Vec::new(),
        Vec::new(),
        Vec::new(),
    );
    let legacy_result = check_candidate(&legacy, &malformed, EvaluationLimits::default());
    assert_eq!(legacy_result.primary(), PrimaryOutcome::InvalidInputOrModel);
    assert!(
        legacy_result
            .diagnostics()
            .iter()
            .any(|item| item.code() == EvaluationCode::UnsupportedConstraintSemantics)
    );

    let typed = accepted(Options {
        typed_constraint: true,
        ..Options::default()
    });
    let malformed_typed = Candidate::new(
        malformed.reference().clone(),
        typed.scenario_reference().clone(),
        typed.artifact_order().to_vec(),
        CheckerContractVersion::WP002,
        Vec::new(),
        Vec::new(),
        Vec::new(),
    );
    let invalid_result = check_candidate(&typed, &malformed_typed, EvaluationLimits::default());
    assert_eq!(
        invalid_result.primary(),
        PrimaryOutcome::InvalidInputOrModel
    );
}

#[test]
fn stale_basis_or_checker_revision_precedes_candidate_truth() {
    let (basis, value) = candidate(10, Options::default());
    let stale = Candidate::new(
        value.reference().clone(),
        ArtifactRef::new(
            value.basis().id().clone(),
            RevisionId::new("r2").unwrap(),
            ArtifactKind::Scenario,
        ),
        value.basis_artifacts().to_vec(),
        CheckerContractVersion::new(99),
        value.selections().to_vec(),
        value.placements().to_vec(),
        value.assignments().to_vec(),
    );
    assert_eq!(
        check_candidate(&basis, &stale, EvaluationLimits::default()).primary(),
        PrimaryOutcome::StaleResult
    );
}

#[test]
fn exact_artifact_inventory_substitution_is_stale() {
    let (basis, value) = candidate(10, Options::default());
    let mut substituted = value.basis_artifacts().to_vec();
    substituted.pop();
    let stale = Candidate::new(
        value.reference().clone(),
        value.basis().clone(),
        substituted,
        value.checker_contract(),
        value.selections().to_vec(),
        value.placements().to_vec(),
        value.assignments().to_vec(),
    );
    assert_eq!(
        check_candidate(&basis, &stale, EvaluationLimits::default()).primary(),
        PrimaryOutcome::StaleResult
    );
}

#[derive(Clone, Copy)]
struct CancelBeforeTimeWindow;

impl CancellationProbe for CancelBeforeTimeWindow {
    fn is_cancelled(&self, checkpoint: Checkpoint, _ordinal: usize) -> bool {
        checkpoint == Checkpoint::BeforeFamily(CheckedRule::TimeWindow)
    }
}

#[derive(Clone, Copy)]
struct CancelAfterBond;

impl CancellationProbe for CancelAfterBond {
    fn is_cancelled(&self, checkpoint: Checkpoint, _ordinal: usize) -> bool {
        checkpoint == Checkpoint::AfterResultBond
    }
}

#[derive(Clone, Copy)]
struct CancelAt(Checkpoint);

impl CancellationProbe for CancelAt {
    fn is_cancelled(&self, checkpoint: Checkpoint, _ordinal: usize) -> bool {
        checkpoint == self.0
    }
}

#[test]
fn cancellation_before_qualification_is_incomplete() {
    let (basis, value) = candidate(10, Options::default());
    let result = check_candidate_with_probe(
        &basis,
        &value,
        EvaluationLimits::default(),
        &CancelBeforeTimeWindow,
    );
    assert_eq!(result.primary(), PrimaryOutcome::IncompleteEvaluation);
    assert!(result.qualification().is_none());
    assert_eq!(result.diagnostics()[0].code(), EvaluationCode::Cancelled);
}

#[test]
fn cancellation_after_result_bond_cannot_downgrade_complete_truth() {
    let (basis, value) = candidate(10, Options::default());
    let result = check_candidate_with_probe(
        &basis,
        &value,
        EvaluationLimits::default(),
        &CancelAfterBond,
    );
    assert_eq!(result.primary(), PrimaryOutcome::FeasibleCandidate);
    assert!(result.qualification().is_some());
}

#[test]
fn every_family_and_result_cancellation_checkpoint_is_atomic() {
    let (basis, value) = candidate(10, Options::default());
    let families = [
        CheckedRule::DomainRange,
        CheckedRule::Selection,
        CheckedRule::Precedence,
        CheckedRule::TimeWindow,
        CheckedRule::ExclusiveResource,
        CheckedRule::CumulativeResource,
    ];
    let mut checkpoints = vec![Checkpoint::AfterStructure, Checkpoint::BeforeResultBond];
    for family in families {
        checkpoints.push(Checkpoint::BeforeFamily(family));
        checkpoints.push(Checkpoint::AfterFamily(family));
    }
    for checkpoint in checkpoints {
        let result = check_candidate_with_probe(
            &basis,
            &value,
            EvaluationLimits::default(),
            &CancelAt(checkpoint),
        );
        assert_eq!(result.primary(), PrimaryOutcome::IncompleteEvaluation);
        assert!(result.qualification().is_none());
        assert_eq!(result.diagnostics()[0].code(), EvaluationCode::Cancelled);
    }
}

#[test]
fn domain_and_selection_payloads_are_checked_and_bonded() {
    let fixture_owner = owner();
    let mut draft = synthetic_scenario(Options {
        typed_constraint: true,
        ..Options::default()
    });
    let operation = reference(&fixture_owner, ArtifactKind::Operation, "operation-a");
    let request = reference(&fixture_owner, ArtifactKind::Request, "request-a");
    let additions = [
        (
            reference(&fixture_owner, ArtifactKind::Constraint, "domain-a"),
            ConstraintSemantics::DomainRange { operation },
        ),
        (
            reference(&fixture_owner, ArtifactKind::Constraint, "selection-a"),
            ConstraintSemantics::Selection { request },
        ),
    ];
    for (reference, semantics) in additions {
        draft.add_constraint(
            Constraint::typed(
                header(reference.clone(), semantics.references()),
                ConstraintCategory::Hard,
                semantics,
            )
            .unwrap(),
        );
        assert!(draft.add_applicable_revision(BasisDimension::Rule, reference));
    }
    let basis = match admit(draft) {
        AdmissionOutcome::Accepted(value) => value,
        AdmissionOutcome::Rejected(value) => panic!("unexpected rejection: {value:?}"),
    };
    let (_, seed) = candidate(10, Options::default());
    let value = Candidate::new(
        seed.reference().clone(),
        basis.scenario_reference().clone(),
        basis.artifact_order().to_vec(),
        seed.checker_contract(),
        seed.selections().to_vec(),
        seed.placements().to_vec(),
        seed.assignments().to_vec(),
    );
    let result = check_candidate(&basis, &value, EvaluationLimits::default());
    assert_eq!(result.primary(), PrimaryOutcome::FeasibleCandidate);
    let qualification = result.qualification().unwrap();
    assert!(
        qualification
            .checked_rules()
            .contains(&CheckedRule::DomainRange)
    );
    assert!(
        qualification
            .checked_rules()
            .contains(&CheckedRule::Selection)
    );
}

#[test]
fn low_checked_item_limit_is_incomplete_not_partial_truth() {
    let fixture_owner = owner();
    let mut draft = synthetic_scenario(Options {
        typed_constraint: true,
        ..Options::default()
    });
    let operation = reference(&fixture_owner, ArtifactKind::Operation, "operation-a");
    let domain = reference(&fixture_owner, ArtifactKind::Constraint, "domain-a");
    draft.add_constraint(
        Constraint::typed(
            header(domain.clone(), vec![operation.clone()]),
            ConstraintCategory::Hard,
            ConstraintSemantics::DomainRange { operation },
        )
        .unwrap(),
    );
    assert!(draft.add_applicable_revision(BasisDimension::Rule, domain));
    let basis = match admit(draft) {
        AdmissionOutcome::Accepted(value) => value,
        AdmissionOutcome::Rejected(value) => panic!("unexpected rejection: {value:?}"),
    };
    let (_, seed) = candidate(10, Options::default());
    let value = Candidate::new(
        seed.reference().clone(),
        basis.scenario_reference().clone(),
        basis.artifact_order().to_vec(),
        seed.checker_contract(),
        seed.selections().to_vec(),
        seed.placements().to_vec(),
        seed.assignments().to_vec(),
    );
    let limits = EvaluationLimits::new(10, 10, 10, 10, 1, 10, 10).unwrap();
    let result = check_candidate(&basis, &value, limits);
    assert_eq!(result.primary(), PrimaryOutcome::IncompleteEvaluation);
    assert!(result.violations().is_empty());
}

#[derive(Clone, Copy)]
enum AddedFamily {
    Precedence,
    PrecedenceOverflow,
    Exclusive,
    Cumulative,
}

fn two_operation_case(family: AddedFamily) -> (Box<AcceptedBasis>, Candidate) {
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
    let alternative = reference(&fixture_owner, ArtifactKind::Alternative, "alternative-b");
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
    let semantics = match family {
        AddedFamily::Precedence | AddedFamily::PrecedenceOverflow => {
            ConstraintSemantics::Precedence {
                before: first.clone(),
                after: second.clone(),
                minimum_lag: if matches!(family, AddedFamily::PrecedenceOverflow) {
                    i64::MAX as u64
                } else {
                    0
                },
            }
        }
        AddedFamily::Exclusive => ConstraintSemantics::ExclusiveResource {
            resource: resource.clone(),
            separation: 0,
        },
        AddedFamily::Cumulative => ConstraintSemantics::CumulativeResource {
            resource: resource.clone(),
        },
    };
    let added_rule = reference(&fixture_owner, ArtifactKind::Constraint, "added-rule");
    draft.add_constraint(
        Constraint::typed(
            header(added_rule.clone(), semantics.references()),
            ConstraintCategory::Hard,
            semantics,
        )
        .unwrap(),
    );
    assert!(draft.add_applicable_revision(BasisDimension::Rule, added_rule));
    let basis = match admit(draft) {
        AdmissionOutcome::Accepted(value) => value,
        AdmissionOutcome::Rejected(value) => panic!("unexpected rejection: {value:?}"),
    };
    let value = Candidate::new(
        reference(&fixture_owner, ArtifactKind::Candidate, "candidate-two"),
        basis.scenario_reference().clone(),
        basis.artifact_order().to_vec(),
        CheckerContractVersion::WP002,
        vec![AlternativeSelection::new(request, alternative)],
        vec![
            OperationPlacement::new(first, Tick::new(10)),
            OperationPlacement::new(second, Tick::new(15)),
        ],
        vec![
            RequirementAssignment::new(
                reference(&fixture_owner, ArtifactKind::Requirement, "requirement-a"),
                resource.clone(),
            ),
            RequirementAssignment::new(second_requirement, resource),
        ],
    );
    (basis, value)
}

#[test]
fn derived_arithmetic_overflow_is_internal_failure() {
    let (basis, value) = two_operation_case(AddedFamily::PrecedenceOverflow);
    let result = check_candidate(&basis, &value, EvaluationLimits::default());
    assert_eq!(result.primary(), PrimaryOutcome::InternalFailure);
    assert!(result.qualification().is_none());
    assert_eq!(result.evaluation_posture(), EvaluationPosture::Unqualified);
}

#[test]
fn out_of_horizon_content_is_invalid_and_sweep_limit_is_incomplete() {
    let (basis, outside) = candidate(95, Options::default());
    assert_eq!(
        check_candidate(&basis, &outside, EvaluationLimits::default()).primary(),
        PrimaryOutcome::InvalidInputOrModel
    );

    let (cumulative_basis, cumulative) = two_operation_case(AddedFamily::Cumulative);
    let limits = EvaluationLimits::new(100, 100, 100, 100, 100, 1, 100).unwrap();
    assert_eq!(
        check_candidate(&cumulative_basis, &cumulative, limits).primary(),
        PrimaryOutcome::IncompleteEvaluation
    );
}

#[test]
fn precedence_exclusive_and_cumulative_violations_are_typed() {
    let cases = [
        (AddedFamily::Precedence, ViolationFamily::Precedence),
        (AddedFamily::Exclusive, ViolationFamily::ExclusiveResource),
        (AddedFamily::Cumulative, ViolationFamily::CumulativeResource),
    ];
    for (family, expected) in cases {
        let (basis, value) = two_operation_case(family);
        let result = check_candidate(&basis, &value, EvaluationLimits::default());
        assert_eq!(
            result.primary(),
            PrimaryOutcome::CandidateViolatesConstraints
        );
        assert!(
            result
                .violations()
                .iter()
                .any(|item| item.family() == expected)
        );
    }
}

#[test]
fn capacity_profile_boundary_is_checked_exactly() {
    let fixture_owner = owner();
    let mut draft = synthetic_scenario(Options {
        typed_constraint: true,
        capacity_profile: true,
        ..Options::default()
    });
    let resource = reference(&fixture_owner, ArtifactKind::Resource, "resource-a");
    let capacity_rule = reference(&fixture_owner, ArtifactKind::Constraint, "capacity-a");
    draft.add_constraint(
        Constraint::typed(
            header(capacity_rule.clone(), vec![resource.clone()]),
            ConstraintCategory::Hard,
            ConstraintSemantics::CumulativeResource { resource },
        )
        .unwrap(),
    );
    assert!(draft.add_applicable_revision(BasisDimension::Rule, capacity_rule));
    let basis = match admit(draft) {
        AdmissionOutcome::Accepted(value) => value,
        AdmissionOutcome::Rejected(value) => panic!("unexpected rejection: {value:?}"),
    };
    let (_, mut value) = candidate(50, Options::default());
    value = Candidate::new(
        value.reference().clone(),
        basis.scenario_reference().clone(),
        basis.artifact_order().to_vec(),
        CheckerContractVersion::WP002,
        value.selections().to_vec(),
        value.placements().to_vec(),
        value.assignments().to_vec(),
    );
    let result = check_candidate(&basis, &value, EvaluationLimits::default());
    assert!(result.violations().iter().any(|item| {
        item.family() == ViolationFamily::CumulativeResource
            && item
                .region()
                .is_some_and(|region| region.start() == Tick::new(50))
    }));
}

#[test]
fn input_permutation_and_replay_identity_are_deterministic() {
    let (basis, value) = two_operation_case(AddedFamily::Cumulative);
    let forward = check_candidate(&basis, &value, EvaluationLimits::default());
    let mut placements = value.placements().to_vec();
    placements.reverse();
    let mut assignments = value.assignments().to_vec();
    assignments.reverse();
    let permuted = Candidate::new(
        value.reference().clone(),
        value.basis().clone(),
        value.basis_artifacts().to_vec(),
        value.checker_contract(),
        value.selections().to_vec(),
        placements,
        assignments,
    );
    let reverse = check_candidate(&basis, &permuted, EvaluationLimits::default());
    assert_eq!(forward, reverse);
    assert_eq!(
        classify_replay(&forward, &basis, &permuted),
        ReplayRelation::Identical
    );
    assert_eq!(
        classify_optional_replay(None, &basis, &permuted),
        ReplayRelation::Unavailable
    );

    let mut changed_placements = permuted.placements().to_vec();
    changed_placements[0] =
        OperationPlacement::new(changed_placements[0].operation().clone(), Tick::new(30));
    let changed = Candidate::new(
        permuted.reference().clone(),
        permuted.basis().clone(),
        permuted.basis_artifacts().to_vec(),
        permuted.checker_contract(),
        permuted.selections().to_vec(),
        changed_placements,
        permuted.assignments().to_vec(),
    );
    assert_eq!(
        classify_replay(&forward, &basis, &changed),
        ReplayRelation::ChangedCandidate
    );
}

fn with_candidate_parts(
    value: &Candidate,
    selections: Vec<AlternativeSelection>,
    placements: Vec<OperationPlacement>,
    assignments: Vec<RequirementAssignment>,
) -> Candidate {
    Candidate::new(
        value.reference().clone(),
        value.basis().clone(),
        value.basis_artifacts().to_vec(),
        value.checker_contract(),
        selections,
        placements,
        assignments,
    )
}

#[test]
fn exact_limit_boundaries_and_evidence_getters_are_observable() {
    let (basis, value) = candidate(10, Options::default());
    let exact = EvaluationLimits::new(1, 1, 1, 1, 7, 1, 1).unwrap();
    assert_eq!(exact.selections(), 1);
    assert_eq!(exact.placements(), 1);
    assert_eq!(exact.assignments(), 1);
    assert_eq!(exact.capacity_segments(), 1);
    assert_eq!(exact.checked_items(), 7);
    assert_eq!(exact.sweep_events(), 1);
    assert_eq!(exact.violations(), 1);
    assert_eq!(CheckerContractVersion::WP002.get(), 2);
    assert_eq!(CheckerContractVersion::new(7).get(), 7);

    let result = check_candidate(&basis, &value, exact);
    assert_eq!(result.primary(), PrimaryOutcome::FeasibleCandidate);
    let qualification = result.qualification().unwrap();
    assert_eq!(qualification.checked_constraints().len(), 1);
    assert_eq!(qualification.assumptions(), result.assumptions());

    let below = EvaluationLimits::new(1, 1, 1, 1, 6, 1, 1).unwrap();
    assert_eq!(
        check_candidate(&basis, &value, below).primary(),
        PrimaryOutcome::IncompleteEvaluation
    );
}

#[test]
fn every_static_candidate_limit_fails_independently() {
    let (basis, value) = candidate(10, Options::default());
    let maximum = EvaluationLimits::default();
    let duplicate_selection = with_candidate_parts(
        &value,
        vec![value.selections()[0].clone(), value.selections()[0].clone()],
        value.placements().to_vec(),
        value.assignments().to_vec(),
    );
    let selection_limit = EvaluationLimits::new(
        1,
        maximum.placements(),
        maximum.assignments(),
        maximum.capacity_segments(),
        maximum.checked_items(),
        maximum.sweep_events(),
        maximum.violations(),
    )
    .unwrap();
    assert_eq!(
        check_candidate(&basis, &duplicate_selection, selection_limit).primary(),
        PrimaryOutcome::IncompleteEvaluation
    );

    let duplicate_placement = with_candidate_parts(
        &value,
        value.selections().to_vec(),
        vec![value.placements()[0].clone(), value.placements()[0].clone()],
        value.assignments().to_vec(),
    );
    let placement_limit = EvaluationLimits::new(
        maximum.selections(),
        1,
        maximum.assignments(),
        maximum.capacity_segments(),
        maximum.checked_items(),
        maximum.sweep_events(),
        maximum.violations(),
    )
    .unwrap();
    assert_eq!(
        check_candidate(&basis, &duplicate_placement, placement_limit).primary(),
        PrimaryOutcome::IncompleteEvaluation
    );

    let duplicate_assignment = with_candidate_parts(
        &value,
        value.selections().to_vec(),
        value.placements().to_vec(),
        vec![
            value.assignments()[0].clone(),
            value.assignments()[0].clone(),
        ],
    );
    let assignment_limit = EvaluationLimits::new(
        maximum.selections(),
        maximum.placements(),
        1,
        maximum.capacity_segments(),
        maximum.checked_items(),
        maximum.sweep_events(),
        maximum.violations(),
    )
    .unwrap();
    assert_eq!(
        check_candidate(&basis, &duplicate_assignment, assignment_limit).primary(),
        PrimaryOutcome::IncompleteEvaluation
    );

    let (profile_basis, profile_candidate) = candidate(
        10,
        Options {
            capacity_profile: true,
            ..Options::default()
        },
    );
    let segment_limit = EvaluationLimits::new(
        maximum.selections(),
        maximum.placements(),
        maximum.assignments(),
        1,
        maximum.checked_items(),
        maximum.sweep_events(),
        maximum.violations(),
    )
    .unwrap();
    assert_eq!(
        check_candidate(&profile_basis, &profile_candidate, segment_limit).primary(),
        PrimaryOutcome::IncompleteEvaluation
    );
}

#[test]
fn structural_vector_limits_and_diagnostic_retention_are_enforced() {
    let (basis, value) = candidate(
        10,
        Options {
            structural_limit: Some(16),
            ..Options::default()
        },
    );
    let many_selections = with_candidate_parts(
        &value,
        vec![value.selections()[0].clone(); 17],
        value.placements().to_vec(),
        value.assignments().to_vec(),
    );
    assert_eq!(
        check_candidate(&basis, &many_selections, EvaluationLimits::default()).primary(),
        PrimaryOutcome::IncompleteEvaluation
    );
    let many_placements = with_candidate_parts(
        &value,
        value.selections().to_vec(),
        vec![value.placements()[0].clone(); 17],
        value.assignments().to_vec(),
    );
    assert_eq!(
        check_candidate(&basis, &many_placements, EvaluationLimits::default()).primary(),
        PrimaryOutcome::IncompleteEvaluation
    );
    let many_assignments = with_candidate_parts(
        &value,
        value.selections().to_vec(),
        value.placements().to_vec(),
        vec![value.assignments()[0].clone(); 17],
    );
    assert_eq!(
        check_candidate(&basis, &many_assignments, EvaluationLimits::default()).primary(),
        PrimaryOutcome::IncompleteEvaluation
    );
    let equal_selections = with_candidate_parts(
        &value,
        vec![value.selections()[0].clone(); 16],
        value.placements().to_vec(),
        value.assignments().to_vec(),
    );
    assert_eq!(
        check_candidate(&basis, &equal_selections, EvaluationLimits::default()).primary(),
        PrimaryOutcome::InvalidInputOrModel
    );
    let equal_placements = with_candidate_parts(
        &value,
        value.selections().to_vec(),
        vec![value.placements()[0].clone(); 16],
        value.assignments().to_vec(),
    );
    assert_eq!(
        check_candidate(&basis, &equal_placements, EvaluationLimits::default()).primary(),
        PrimaryOutcome::InvalidInputOrModel
    );
    let equal_assignments = with_candidate_parts(
        &value,
        value.selections().to_vec(),
        value.placements().to_vec(),
        vec![value.assignments()[0].clone(); 16],
    );
    assert_eq!(
        check_candidate(&basis, &equal_assignments, EvaluationLimits::default()).primary(),
        PrimaryOutcome::InvalidInputOrModel
    );

    let duplicate = with_candidate_parts(
        &value,
        vec![value.selections()[0].clone(), value.selections()[0].clone()],
        value.placements().to_vec(),
        value.assignments().to_vec(),
    );
    let one_diagnostic = EvaluationLimits::new(8, 8, 8, 8, 64, 64, 1).unwrap();
    let invalid = check_candidate(&basis, &duplicate, one_diagnostic);
    assert_eq!(invalid.primary(), PrimaryOutcome::InvalidInputOrModel);
    assert!(invalid.diagnostics()[0].subject().is_some());
    let duplicate_placement = with_candidate_parts(
        &value,
        value.selections().to_vec(),
        vec![value.placements()[0].clone(), value.placements()[0].clone()],
        value.assignments().to_vec(),
    );
    assert_eq!(
        check_candidate(&basis, &duplicate_placement, one_diagnostic).primary(),
        PrimaryOutcome::InvalidInputOrModel
    );

    let fixture_owner = owner();
    let unknown_operation = reference(&fixture_owner, ArtifactKind::Operation, "unknown-operation");
    let two_diagnostics = with_candidate_parts(
        &value,
        value.selections().to_vec(),
        vec![
            value.placements()[0].clone(),
            value.placements()[0].clone(),
            OperationPlacement::new(unknown_operation, Tick::new(10)),
        ],
        value.assignments().to_vec(),
    );
    assert_eq!(
        check_candidate(&basis, &two_diagnostics, one_diagnostic).primary(),
        PrimaryOutcome::IncompleteEvaluation
    );
    let unknown_selection = AlternativeSelection::new(
        value.selections()[0].request().clone(),
        reference(
            &fixture_owner,
            ArtifactKind::Alternative,
            "unknown-alternative",
        ),
    );
    let one_selection_diagnostic = with_candidate_parts(
        &value,
        vec![unknown_selection],
        value.placements().to_vec(),
        value.assignments().to_vec(),
    );
    assert_eq!(
        check_candidate(&basis, &one_selection_diagnostic, one_diagnostic).primary(),
        PrimaryOutcome::InvalidInputOrModel
    );
}

#[derive(Clone, Copy)]
struct CancelRecord1024;

impl CancellationProbe for CancelRecord1024 {
    fn is_cancelled(&self, checkpoint: Checkpoint, ordinal: usize) -> bool {
        checkpoint == Checkpoint::PeriodicCandidateRecord && ordinal == 1_024
    }
}

#[derive(Clone, Copy)]
struct CancelAfterStructure;

impl CancellationProbe for CancelAfterStructure {
    fn is_cancelled(&self, checkpoint: Checkpoint, _ordinal: usize) -> bool {
        checkpoint == Checkpoint::AfterStructure
    }
}

fn candidate_with_constraint_count(count: usize) -> (Box<AcceptedBasis>, Candidate) {
    let fixture_owner = owner();
    let mut draft = synthetic_scenario(Options {
        typed_constraint: true,
        ..Options::default()
    });
    let operation = reference(&fixture_owner, ArtifactKind::Operation, "operation-a");
    for index in 1..count {
        let constraint = reference(
            &fixture_owner,
            ArtifactKind::Constraint,
            &format!("constraint-{index}"),
        );
        draft.add_constraint(
            Constraint::typed(
                header(constraint.clone(), vec![operation.clone()]),
                ConstraintCategory::Hard,
                ConstraintSemantics::TimeWindow {
                    operation: operation.clone(),
                },
            )
            .unwrap(),
        );
        assert!(draft.add_applicable_revision(BasisDimension::Rule, constraint));
    }
    let basis = match admit(draft) {
        AdmissionOutcome::Accepted(value) => value,
        AdmissionOutcome::Rejected(value) => panic!("constraint-count basis rejected: {value:?}"),
    };
    let (_, seed) = candidate(10, Options::default());
    let value = Candidate::new(
        seed.reference().clone(),
        basis.scenario_reference().clone(),
        basis.artifact_order().to_vec(),
        seed.checker_contract(),
        seed.selections().to_vec(),
        seed.placements().to_vec(),
        seed.assignments().to_vec(),
    );
    (basis, value)
}

#[test]
fn constraint_static_limit_precedes_post_structure_cancellation() {
    let limits = EvaluationLimits::new(8, 8, 8, 8, 6, 64, 8).unwrap();
    let (equal_basis, equal_candidate) = candidate_with_constraint_count(6);
    let equal = check_candidate_with_probe(
        &equal_basis,
        &equal_candidate,
        limits,
        &CancelAfterStructure,
    );
    assert_eq!(equal.primary(), PrimaryOutcome::IncompleteEvaluation);
    assert_eq!(equal.diagnostics()[0].code(), EvaluationCode::Cancelled);

    let (over_basis, over_candidate) = candidate_with_constraint_count(7);
    let over =
        check_candidate_with_probe(&over_basis, &over_candidate, limits, &CancelAfterStructure);
    assert_eq!(over.primary(), PrimaryOutcome::IncompleteEvaluation);
    assert_eq!(over.diagnostics()[0].code(), EvaluationCode::LimitReached);
}

#[test]
fn candidate_record_cancellation_uses_the_exact_1024th_boundary() {
    let (basis, value) = candidate(
        10,
        Options {
            structural_limit: Some(2_048),
            ..Options::default()
        },
    );
    let many = with_candidate_parts(
        &value,
        vec![value.selections()[0].clone(); 1_024],
        value.placements().to_vec(),
        value.assignments().to_vec(),
    );
    let cancelled = check_candidate_with_probe(
        &basis,
        &many,
        EvaluationLimits::default(),
        &CancelRecord1024,
    );
    assert_eq!(cancelled.primary(), PrimaryOutcome::IncompleteEvaluation);
    assert_eq!(cancelled.diagnostics()[0].code(), EvaluationCode::Cancelled);
    assert_eq!(
        check_candidate(&basis, &many, EvaluationLimits::default()).primary(),
        PrimaryOutcome::InvalidInputOrModel
    );
}

#[derive(Clone, Copy)]
struct CancelSweep1024;

impl CancellationProbe for CancelSweep1024 {
    fn is_cancelled(&self, checkpoint: Checkpoint, ordinal: usize) -> bool {
        checkpoint == Checkpoint::PeriodicSweepEvent && ordinal == 1_024
    }
}

#[test]
fn sweep_limit_and_cancellation_boundaries_are_exact() {
    let (basis, value) = candidate(
        10,
        Options {
            large_sweep: true,
            cumulative_constraint: true,
            ..Options::default()
        },
    );
    let exact = EvaluationLimits::new(8, 8, 8, 2_048, 64, 1_026, 8).unwrap();
    assert_eq!(
        check_candidate(&basis, &value, exact).primary(),
        PrimaryOutcome::FeasibleCandidate
    );
    let below = EvaluationLimits::new(8, 8, 8, 2_048, 64, 1_025, 8).unwrap();
    assert_eq!(
        check_candidate(&basis, &value, below).primary(),
        PrimaryOutcome::IncompleteEvaluation
    );
    let cancelled = check_candidate_with_probe(&basis, &value, exact, &CancelSweep1024);
    assert_eq!(cancelled.primary(), PrimaryOutcome::IncompleteEvaluation);
    assert_eq!(cancelled.diagnostics()[0].code(), EvaluationCode::Cancelled);
}

#[test]
fn precedence_touching_boundary_is_satisfied() {
    let (basis, value) = two_operation_case(AddedFamily::Precedence);
    let placements = value
        .placements()
        .iter()
        .map(|placement| {
            let start = if placement.operation().id().local() == "operation-b" {
                Tick::new(20)
            } else {
                placement.start()
            };
            OperationPlacement::new(placement.operation().clone(), start)
        })
        .collect();
    let touching = with_candidate_parts(
        &value,
        value.selections().to_vec(),
        placements,
        value.assignments().to_vec(),
    );
    assert_eq!(
        check_candidate(&basis, &touching, EvaluationLimits::default()).primary(),
        PrimaryOutcome::FeasibleCandidate
    );
}

#[test]
fn exclusive_resource_touching_boundary_is_satisfied() {
    let (basis, value) = two_operation_case(AddedFamily::Exclusive);
    let placements = value
        .placements()
        .iter()
        .map(|placement| {
            let start = if placement.operation().id().local() == "operation-b" {
                Tick::new(20)
            } else {
                placement.start()
            };
            OperationPlacement::new(placement.operation().clone(), start)
        })
        .collect();
    let touching = with_candidate_parts(
        &value,
        value.selections().to_vec(),
        placements,
        value.assignments().to_vec(),
    );
    assert_eq!(
        check_candidate(&basis, &touching, EvaluationLimits::default()).primary(),
        PrimaryOutcome::FeasibleCandidate
    );
}

#[test]
fn typed_payload_and_capacity_profile_malformations_fail_admission() {
    for options in [
        Options {
            typed_constraint: true,
            capacity_profile: true,
            capacity_profile_gap: true,
            ..Options::default()
        },
        Options {
            typed_constraint: true,
            capacity_profile: true,
            capacity_profile_dimension_mismatch: true,
            ..Options::default()
        },
    ] {
        let rejection = match admit(synthetic_scenario(options)) {
            AdmissionOutcome::Accepted(_) => panic!("invalid profile was accepted"),
            AdmissionOutcome::Rejected(value) => value,
        };
        assert!(
            rejection
                .diagnostics()
                .iter()
                .any(|item| item.code() == AdmissionCode::CapacityProfileInvalid)
        );
    }

    let fixture_owner = owner();
    let mut soft = synthetic_scenario(Options {
        typed_constraint: true,
        ..Options::default()
    });
    let operation = reference(&fixture_owner, ArtifactKind::Operation, "operation-a");
    let soft_ref = reference(&fixture_owner, ArtifactKind::Constraint, "soft-typed");
    soft.add_constraint(
        Constraint::typed(
            header(soft_ref.clone(), vec![operation.clone()]),
            ConstraintCategory::Soft,
            ConstraintSemantics::TimeWindow { operation },
        )
        .unwrap(),
    );
    assert!(soft.add_applicable_revision(BasisDimension::Rule, soft_ref));
    let rejection = match admit(soft) {
        AdmissionOutcome::Accepted(_) => panic!("non-hard typed payload was accepted"),
        AdmissionOutcome::Rejected(value) => value,
    };
    assert!(
        rejection
            .diagnostics()
            .iter()
            .any(|item| item.code() == AdmissionCode::ConstraintPayloadMismatch)
    );
}

#[test]
fn prepared_item_limit_allows_exact_work_when_no_constraints_exist() {
    let (basis, value) = candidate(
        10,
        Options {
            omit_constraint: true,
            ..Options::default()
        },
    );
    let exact = EvaluationLimits::new(1, 1, 1, 1, 6, 1, 1).unwrap();
    let result = check_candidate(&basis, &value, exact);
    assert_eq!(result.primary(), PrimaryOutcome::FeasibleCandidate);
    assert!(
        result
            .qualification()
            .unwrap()
            .checked_constraints()
            .is_empty()
    );
}

#[test]
fn replay_causes_are_classified_independently() {
    let (basis, value) = candidate(10, Options::default());
    let prior = check_candidate(&basis, &value, EvaluationLimits::default());
    let incompatible = Candidate::new(
        value.reference().clone(),
        value.basis().clone(),
        value.basis_artifacts().to_vec(),
        CheckerContractVersion::new(99),
        value.selections().to_vec(),
        value.placements().to_vec(),
        value.assignments().to_vec(),
    );
    assert_eq!(
        classify_replay(&prior, &basis, &incompatible),
        ReplayRelation::IncompatibleChecker
    );

    let stale_scenario = Candidate::new(
        value.reference().clone(),
        ArtifactRef::new(
            value.basis().id().clone(),
            RevisionId::new("r2").unwrap(),
            ArtifactKind::Scenario,
        ),
        value.basis_artifacts().to_vec(),
        value.checker_contract(),
        value.selections().to_vec(),
        value.placements().to_vec(),
        value.assignments().to_vec(),
    );
    assert_eq!(
        classify_replay(&prior, &basis, &stale_scenario),
        ReplayRelation::StaleBasis
    );

    let mut artifacts = value.basis_artifacts().to_vec();
    artifacts.pop();
    let stale_artifacts = Candidate::new(
        value.reference().clone(),
        value.basis().clone(),
        artifacts,
        value.checker_contract(),
        value.selections().to_vec(),
        value.placements().to_vec(),
        value.assignments().to_vec(),
    );
    assert_eq!(
        classify_replay(&prior, &basis, &stale_artifacts),
        ReplayRelation::StaleBasis
    );

    let (other_basis, other_candidate) = two_operation_case(AddedFamily::Precedence);
    let other_prior = check_candidate(&other_basis, &other_candidate, EvaluationLimits::default());
    assert_eq!(
        classify_replay(&other_prior, &basis, &value),
        ReplayRelation::StaleBasis
    );
}

fn many_operation_cumulative_case(operation_count: usize) -> (Box<AcceptedBasis>, Candidate) {
    let fixture_owner = owner();
    let mut draft = synthetic_scenario(Options {
        typed_constraint: true,
        structural_limit: Some(256),
        reference_limit: Some(64),
        ..Options::default()
    });
    let request = reference(&fixture_owner, ArtifactKind::Request, "request-a");
    let resource = reference(&fixture_owner, ArtifactKind::Resource, "resource-a");
    let mut operations = vec![reference(
        &fixture_owner,
        ArtifactKind::Operation,
        "operation-a",
    )];
    let mut requirements = vec![reference(
        &fixture_owner,
        ArtifactKind::Requirement,
        "requirement-a",
    )];
    for index in 1..operation_count {
        let operation = reference(
            &fixture_owner,
            ArtifactKind::Operation,
            &format!("operation-{index}"),
        );
        let requirement = reference(
            &fixture_owner,
            ArtifactKind::Requirement,
            &format!("requirement-{index}"),
        );
        draft.add_operation(
            NeutralOperation::new(
                header(operation.clone(), vec![request.clone()]),
                request.clone(),
                u32::try_from(index).unwrap(),
                Duration::new(10).unwrap(),
                HalfOpenInterval::new(Tick::new(0), Tick::new(100)).unwrap(),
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
        operations.push(operation);
        requirements.push(requirement);
    }
    let alternative = reference(
        &fixture_owner,
        ArtifactKind::Alternative,
        "alternative-many",
    );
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
    let cumulative = reference(&fixture_owner, ArtifactKind::Constraint, "cumulative-many");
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
    let basis = match admit(draft) {
        AdmissionOutcome::Accepted(value) => value,
        AdmissionOutcome::Rejected(value) => panic!("many-operation basis rejected: {value:?}"),
    };
    let placements = operations
        .iter()
        .cloned()
        .map(|operation| OperationPlacement::new(operation, Tick::new(10)))
        .collect();
    let assignments = requirements
        .iter()
        .cloned()
        .map(|requirement| RequirementAssignment::new(requirement, resource.clone()))
        .collect();
    let candidate = Candidate::new(
        reference(&fixture_owner, ArtifactKind::Candidate, "candidate-many"),
        basis.scenario_reference().clone(),
        basis.artifact_order().to_vec(),
        CheckerContractVersion::WP002,
        vec![AlternativeSelection::new(request, alternative)],
        placements,
        assignments,
    );
    (basis, candidate)
}

#[test]
fn violation_reference_overflow_downgrades_before_truth() {
    let (basis, value) = many_operation_cumulative_case(33);
    let result = check_candidate(&basis, &value, EvaluationLimits::default());
    assert_eq!(result.primary(), PrimaryOutcome::IncompleteEvaluation);
    assert!(result.violations().is_empty());
    assert_eq!(result.diagnostics()[0].code(), EvaluationCode::LimitReached);
}
