mod support;

use support::{BasisOrder, Options, owner, reference, synthetic_scenario};
use switchyard_core::*;

const ADMISSION_SEED: u64 = 0x5a17_c0de_0000_0001;
const CANDIDATE_SEED: u64 = 0x5a17_c0de_0000_0002;

#[derive(Clone, Copy)]
struct Prng(u64);

impl Prng {
    const fn new(seed: u64) -> Self {
        Self(seed)
    }

    fn next(&mut self) -> u64 {
        let mut value = self.0;
        value ^= value << 13;
        value ^= value >> 7;
        value ^= value << 17;
        self.0 = value;
        value
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
struct AdmissionReceipt {
    cases: u64,
    accepted: u64,
    invalid: u64,
    unsupported: u64,
    denied: u64,
    digest: u64,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
struct CandidateReceipt {
    cases: u64,
    feasible: u64,
    violates: u64,
    invalid: u64,
    incomplete: u64,
    internal: u64,
    stale: u64,
    digest: u64,
}

fn digest(previous: u64, bytes: &[u8]) -> u64 {
    let mut hash = if previous == 0 {
        0xcbf_29ce_4842_2325
    } else {
        previous
    };
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

fn generated_options(bits: u64, order: BasisOrder) -> Options {
    let authorization = match (bits >> 1) & 3 {
        0 => None,
        1 => Some(AuthorizationAction::Deny),
        _ => Some(AuthorizationAction::Allow),
    };
    let missing_dimension = if bits & 0x20 != 0 {
        Some(BasisDimension::Rule)
    } else {
        None
    };
    Options {
        authorization,
        basis_order: order,
        missing_dimension,
        unsupported_constraint: bits & 0x40 != 0,
        mismatched_quantity: bits & 0x80 != 0,
        impossible_window: bits & 0x100 != 0,
        horizon_mismatch: bits & 0x200 != 0,
        unresolved_constraint_reference: bits & 0x400 != 0,
        duplicate_order: bits & 0x800 != 0,
        omit_requirement: bits & 0x1_000 != 0,
        public_source_without_metadata: bits & 0x2_000 != 0,
        conflicting_authorization: bits & 0x4_000 != 0,
        expansion_without_receipt: bits & 0x8_000 != 0,
        duplicate_parent: bits & 0x10_000 != 0,
        category_mismatch: bits & 0x20_000 != 0,
        low_structural_limit: bits & 0x40_000 != 0,
        typed_constraint: bits & 0x80_000 != 0,
        capacity_profile: bits & 0x100_000 != 0,
        narrow_window: bits & 0x200_000 != 0,
        ..Options::default()
    }
}

fn run_admission_campaign(cases: u64) -> AdmissionReceipt {
    let mut random = Prng::new(ADMISSION_SEED);
    let mut receipt = AdmissionReceipt::default();
    for _ in 0..cases {
        let bits = random.next();
        let forward = admit(synthetic_scenario(generated_options(
            bits,
            BasisOrder::Forward,
        )));
        let reverse = admit(synthetic_scenario(generated_options(
            bits,
            BasisOrder::Reverse,
        )));
        assert_eq!(
            forward, reverse,
            "admission permutation mismatch for {bits:#x}"
        );
        match &forward {
            AdmissionOutcome::Accepted(_) => receipt.accepted += 1,
            AdmissionOutcome::Rejected(rejection) => match rejection.kind() {
                RejectionKind::Invalid => receipt.invalid += 1,
                RejectionKind::Unsupported => receipt.unsupported += 1,
                RejectionKind::Denied => receipt.denied += 1,
            },
        }
        receipt.cases += 1;
        receipt.digest = digest(receipt.digest, format!("{bits:#x}{forward:?}").as_bytes());
    }
    receipt
}

fn accepted(options: Options) -> Box<AcceptedBasis> {
    match admit(synthetic_scenario(Options {
        typed_constraint: true,
        ..options
    })) {
        AdmissionOutcome::Accepted(value) => value,
        AdmissionOutcome::Rejected(value) => panic!("campaign basis rejected: {value:?}"),
    }
}

fn candidate_for(basis: &AcceptedBasis, start: i64, mode: u64) -> Candidate {
    let fixture_owner = owner();
    let request = reference(&fixture_owner, ArtifactKind::Request, "request-a");
    let alternative = reference(&fixture_owner, ArtifactKind::Alternative, "alternative-a");
    let operation = reference(&fixture_owner, ArtifactKind::Operation, "operation-a");
    let requirement = reference(&fixture_owner, ArtifactKind::Requirement, "requirement-a");
    let resource = reference(&fixture_owner, ArtifactKind::Resource, "resource-a");
    let mut basis_artifacts = basis.artifact_order().to_vec();
    let mut checker = CheckerContractVersion::WP002;
    let mut selections = vec![AlternativeSelection::new(request, alternative)];
    let mut placements = vec![OperationPlacement::new(operation, Tick::new(start))];
    let mut assignments = vec![RequirementAssignment::new(requirement, resource)];
    match mode {
        1 => selections.clear(),
        2 => placements.clear(),
        3 => assignments.clear(),
        4 => {
            basis_artifacts.pop();
        }
        5 => checker = CheckerContractVersion::new(99),
        6 => selections.push(selections[0].clone()),
        7 => placements.push(placements[0].clone()),
        8 => assignments.push(assignments[0].clone()),
        _ => {}
    }
    Candidate::new(
        reference(
            &fixture_owner,
            ArtifactKind::Candidate,
            "campaign-candidate",
        ),
        basis.scenario_reference().clone(),
        basis_artifacts,
        checker,
        selections,
        placements,
        assignments,
    )
}

fn run_candidate_campaign(cases: u64) -> CandidateReceipt {
    let standard = accepted(Options::default());
    let narrow = accepted(Options {
        narrow_window: true,
        ..Options::default()
    });
    let profile = accepted(Options {
        capacity_profile: true,
        ..Options::default()
    });
    let bases = [&standard, &narrow, &profile];
    let mut random = Prng::new(CANDIDATE_SEED);
    let mut receipt = CandidateReceipt::default();
    for _ in 0..cases {
        let bits = random.next();
        let basis = bases[(bits as usize) % bases.len()];
        let start = ((bits >> 8) % 111) as i64 - 5;
        let candidate = candidate_for(basis, start, (bits >> 20) % 10);
        let checked_limit = 1 + ((bits >> 32) % 16) as usize;
        let limits = EvaluationLimits::new(8, 8, 8, 8, checked_limit, 32, 8).unwrap();
        let first = check_candidate(basis, &candidate, limits);
        let second = check_candidate(basis, &candidate, limits);
        assert_eq!(first, second, "candidate nondeterminism for {bits:#x}");
        match first.primary() {
            PrimaryOutcome::FeasibleCandidate => receipt.feasible += 1,
            PrimaryOutcome::CandidateViolatesConstraints => receipt.violates += 1,
            PrimaryOutcome::InvalidInputOrModel => receipt.invalid += 1,
            PrimaryOutcome::IncompleteEvaluation => receipt.incomplete += 1,
            PrimaryOutcome::InternalFailure => receipt.internal += 1,
            PrimaryOutcome::StaleResult => receipt.stale += 1,
        }
        assert_eq!(
            first.assumptions(),
            [
                EvaluationAssumption::ExactArithmetic,
                EvaluationAssumption::HalfOpenIntervals,
                EvaluationAssumption::NonPreemptiveOperations,
                EvaluationAssumption::AuthorizedHardFamiliesOnly,
            ]
        );
        assert_eq!(
            first.authority_posture(),
            AuthorityPosture::AnalyticalOnlyNoOperationalAuthority
        );
        receipt.cases += 1;
        receipt.digest = digest(receipt.digest, format!("{bits:#x}{first:?}").as_bytes());
    }
    receipt
}

#[test]
fn deterministic_property_campaigns_are_stable() {
    let admission = run_admission_campaign(2_048);
    let candidate = run_candidate_campaign(4_096);
    assert_eq!(admission.cases, 2_048);
    assert_eq!(candidate.cases, 4_096);
    assert_eq!(
        candidate.feasible
            + candidate.violates
            + candidate.invalid
            + candidate.incomplete
            + candidate.internal
            + candidate.stale,
        candidate.cases
    );
}

#[test]
#[ignore = "retained dependency-free admission fuzz-style campaign"]
fn admission_fuzz_style_100k() {
    let receipt = run_admission_campaign(100_000);
    assert_eq!(receipt.cases, 100_000);
    assert!(receipt.accepted > 0);
    assert!(receipt.invalid > 0);
    assert!(receipt.unsupported > 0);
    assert!(receipt.denied > 0);
    eprintln!("admission seed={ADMISSION_SEED:#x} receipt={receipt:?}");
}

#[test]
#[ignore = "retained dependency-free candidate fuzz-style campaign"]
fn candidate_fuzz_style_100k() {
    let receipt = run_candidate_campaign(100_000);
    assert_eq!(receipt.cases, 100_000);
    assert!(receipt.feasible > 0);
    assert!(receipt.violates > 0);
    assert!(receipt.invalid > 0);
    assert!(receipt.incomplete > 0);
    assert!(receipt.stale > 0);
    assert_eq!(receipt.internal, 0);
    eprintln!("candidate seed={CANDIDATE_SEED:#x} receipt={receipt:?}");
}
