mod support;

use support::{BasisOrder, Options, header, owner, reference, synthetic_scenario};
use switchyard_core::*;

fn rejection(options: Options) -> Rejection {
    match admit(synthetic_scenario(options)) {
        AdmissionOutcome::Rejected(value) => value,
        AdmissionOutcome::Accepted(_) => panic!("synthetic negative fixture was accepted"),
    }
}

#[test]
fn admits_complete_synthetic_basis_without_feasibility_claim() {
    let accepted = match admit(synthetic_scenario(Options::default())) {
        AdmissionOutcome::Accepted(value) => value,
        AdmissionOutcome::Rejected(value) => panic!("unexpected rejection: {value:?}"),
    };
    assert_eq!(accepted.operation_count(), 1);
    assert_eq!(accepted.resource_count(), 1);
    assert_eq!(
        accepted.basis_declarations().len(),
        BasisDimension::ALL.len()
    );
}

#[test]
fn normalization_is_independent_of_declaration_order() {
    let forward = admit(synthetic_scenario(Options::default()));
    let reverse = admit(synthetic_scenario(Options {
        basis_order: BasisOrder::Reverse,
        ..Options::default()
    }));
    assert_eq!(forward, reverse);
}

#[test]
fn impossible_but_well_formed_window_is_not_called_invalid() {
    let outcome = admit(synthetic_scenario(Options {
        impossible_window: true,
        ..Options::default()
    }));
    assert!(matches!(outcome, AdmissionOutcome::Accepted(_)));
}

#[test]
fn missing_or_denied_authorization_fails_as_denied() {
    let missing = rejection(Options {
        authorization: None,
        ..Options::default()
    });
    let denied = rejection(Options {
        authorization: Some(AuthorizationAction::Deny),
        ..Options::default()
    });
    assert_eq!(missing.kind(), RejectionKind::Denied);
    assert_eq!(denied.kind(), RejectionKind::Denied);
    assert!(
        missing
            .diagnostics()
            .iter()
            .any(|item| item.code() == AdmissionCode::MissingAuthorization)
    );
    assert!(
        denied
            .diagnostics()
            .iter()
            .any(|item| item.code() == AdmissionCode::AuthorizationDenied)
    );
}

#[test]
fn unsupported_constraint_never_becomes_invalid_or_feasibility() {
    let value = rejection(Options {
        unsupported_constraint: true,
        ..Options::default()
    });
    assert_eq!(value.kind(), RejectionKind::Unsupported);
    assert!(
        value
            .diagnostics()
            .iter()
            .any(|item| item.code() == AdmissionCode::UnsupportedConstraint)
    );
}

#[test]
fn missing_applicability_dimension_is_invalid() {
    let value = rejection(Options {
        missing_dimension: Some(BasisDimension::Accessibility),
        ..Options::default()
    });
    assert_eq!(value.kind(), RejectionKind::Invalid);
    assert!(
        value
            .diagnostics()
            .iter()
            .any(|item| item.code() == AdmissionCode::MissingBasisDimension)
    );
}

#[test]
fn incompatible_exact_quantity_dimensions_are_invalid() {
    let value = rejection(Options {
        mismatched_quantity: true,
        ..Options::default()
    });
    assert!(
        value
            .diagnostics()
            .iter()
            .any(|item| item.code() == AdmissionCode::QuantityDimensionMismatch)
    );
}

#[test]
fn duplicate_identity_and_parent_cycle_are_rejected() {
    let fixture_owner = owner();
    let mut duplicate = synthetic_scenario(Options::default());
    let request = reference(&fixture_owner, ArtifactKind::Request, "request-a");
    duplicate.add_basis_artifact(header(
        ArtifactRef::new(
            request.id().clone(),
            RevisionId::new("r2").unwrap(),
            ArtifactKind::Objective,
        ),
        Vec::new(),
    ));
    let duplicate_rejection = match admit(duplicate) {
        AdmissionOutcome::Rejected(value) => value,
        AdmissionOutcome::Accepted(_) => panic!("duplicate identity accepted"),
    };
    assert!(
        duplicate_rejection
            .diagnostics()
            .iter()
            .any(|item| item.code() == AdmissionCode::DuplicateIdentity)
    );

    let mut cyclic = synthetic_scenario(Options::default());
    let left = reference(&fixture_owner, ArtifactKind::Objective, "cycle-left");
    let right = reference(&fixture_owner, ArtifactKind::Objective, "cycle-right");
    cyclic.add_basis_artifact(header(left.clone(), vec![right.clone()]));
    cyclic.add_basis_artifact(header(right, vec![left]));
    let cycle_rejection = match admit(cyclic) {
        AdmissionOutcome::Rejected(value) => value,
        AdmissionOutcome::Accepted(_) => panic!("parent cycle accepted"),
    };
    assert!(
        cycle_rejection
            .diagnostics()
            .iter()
            .any(|item| item.code() == AdmissionCode::ParentCycle)
    );
}

#[test]
fn exact_time_and_half_open_boundaries_fail_closed() {
    let duration = Duration::new(1).unwrap();
    let overflow = Tick::new(i64::MAX).checked_add(duration).unwrap_err();
    let underflow = Tick::new(i64::MIN).checked_sub(duration).unwrap_err();
    let difference_overflow = Tick::new(i64::MAX)
        .checked_difference(Tick::new(i64::MIN))
        .unwrap_err();
    assert_eq!(overflow.code(), AdmissionCode::NumericOverflow);
    assert_eq!(underflow.code(), AdmissionCode::NumericOverflow);
    assert_eq!(difference_overflow.code(), AdmissionCode::NumericOverflow);
    assert_eq!(
        Duration::new(0).unwrap_err().code(),
        AdmissionCode::ZeroDuration
    );
    assert_eq!(Scale::new(0).unwrap_err().code(), AdmissionCode::ZeroScale);

    let left = HalfOpenInterval::new(Tick::new(0), Tick::new(10)).unwrap();
    let right = HalfOpenInterval::new(Tick::new(10), Tick::new(20)).unwrap();
    assert!(!left.overlaps(right));
}

#[test]
fn exact_quantity_arithmetic_checks_dimensions_and_bounds() {
    let scale = Scale::new(10).unwrap();
    let one = ExactQuantity::new(1, "capacity", scale).unwrap();
    let two = ExactQuantity::new(2, "capacity", scale).unwrap();
    assert_eq!(one.checked_add(&two).unwrap().scaled_value(), 30);
    assert_eq!(
        one.checked_sub(&two).unwrap_err().code(),
        AdmissionCode::NumericOverflow
    );

    let maximum = ExactQuantity::new(u64::MAX, "capacity", scale).unwrap();
    assert_eq!(
        maximum.checked_add(&one).unwrap_err().code(),
        AdmissionCode::NumericOverflow
    );
    let other = ExactQuantity::new(1, "other", scale).unwrap();
    assert_eq!(
        one.checked_add(&other).unwrap_err().code(),
        AdmissionCode::QuantityDimensionMismatch
    );
}

#[test]
fn horizon_order_reference_and_completeness_fail_structurally() {
    let cases = [
        (
            Options {
                horizon_mismatch: true,
                ..Options::default()
            },
            AdmissionCode::HorizonMismatch,
        ),
        (
            Options {
                duplicate_order: true,
                ..Options::default()
            },
            AdmissionCode::DuplicateOrder,
        ),
        (
            Options {
                unresolved_constraint_reference: true,
                ..Options::default()
            },
            AdmissionCode::UnresolvedReference,
        ),
        (
            Options {
                omit_requirement: true,
                ..Options::default()
            },
            AdmissionCode::MissingResource,
        ),
    ];
    for (options, expected) in cases {
        let value = rejection(options);
        assert!(
            value
                .diagnostics()
                .iter()
                .any(|item| item.code() == expected)
        );
    }
}

#[test]
fn custody_metadata_and_conflicting_authorization_fail_closed() {
    let metadata = rejection(Options {
        public_source_without_metadata: true,
        ..Options::default()
    });
    assert_eq!(metadata.kind(), RejectionKind::Invalid);
    assert!(
        metadata
            .diagnostics()
            .iter()
            .any(|item| item.code() == AdmissionCode::MissingSourceMetadata)
    );

    let conflict = rejection(Options {
        conflicting_authorization: true,
        ..Options::default()
    });
    assert_eq!(conflict.kind(), RejectionKind::Denied);
    assert!(
        conflict
            .diagnostics()
            .iter()
            .any(|item| item.code() == AdmissionCode::ConflictingAuthorization)
    );
}

#[test]
fn contract_expansion_limits_parent_bonds_and_categories_fail_closed() {
    let cases = [
        (
            Options {
                contract: ContractVersion::new(2),
                ..Options::default()
            },
            AdmissionCode::ContractMismatch,
        ),
        (
            Options {
                expansion_without_receipt: true,
                ..Options::default()
            },
            AdmissionCode::MissingExpansionReceipt,
        ),
        (
            Options {
                low_structural_limit: true,
                ..Options::default()
            },
            AdmissionCode::StructuralLimitExceeded,
        ),
        (
            Options {
                duplicate_parent: true,
                ..Options::default()
            },
            AdmissionCode::DuplicateParentBond,
        ),
        (
            Options {
                category_mismatch: true,
                ..Options::default()
            },
            AdmissionCode::CategoryMismatch,
        ),
    ];
    for (options, expected) in cases {
        let value = rejection(options);
        assert!(
            value
                .diagnostics()
                .iter()
                .any(|item| item.code() == expected)
        );
    }
}

#[test]
fn constraint_categories_remain_distinct() {
    let accepted = match admit(synthetic_scenario(Options::default())) {
        AdmissionOutcome::Accepted(value) => value,
        AdmissionOutcome::Rejected(value) => panic!("unexpected rejection: {value:?}"),
    };
    assert_eq!(
        accepted.constraints()[0].category(),
        ConstraintCategory::Hard
    );
}
