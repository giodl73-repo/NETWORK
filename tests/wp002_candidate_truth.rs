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
