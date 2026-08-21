use std::collections::{BTreeMap, BTreeSet};

use crate::{
    AcceptedBasis, ArtifactKind, ArtifactRef, CancellationProbe, Candidate, CheckedRule,
    CheckerContractVersion, Checkpoint, ConstraintSemantics, EvaluationCode, EvaluationDiagnostic,
    EvaluationLimits, EvaluationResult, ExactQuantity, HalfOpenInterval, NoCancellation,
    PrimaryOutcome, Qualification, Tick, Violation, ViolationFamily,
};

#[derive(Clone)]
struct PreparedCandidate {
    intervals: BTreeMap<ArtifactRef, HalfOpenInterval>,
    assignments: BTreeMap<ArtifactRef, ArtifactRef>,
    checked_items: usize,
}

enum PrepareFailure {
    Invalid(Vec<EvaluationDiagnostic>),
    Incomplete(EvaluationCode),
}

enum CheckFailure {
    Incomplete(EvaluationCode),
    Internal,
}

struct CheckState<'a, P> {
    basis: &'a AcceptedBasis,
    candidate: &'a Candidate,
    limits: EvaluationLimits,
    probe: &'a P,
    prepared: PreparedCandidate,
    checked_items: usize,
    sweep_events: usize,
    checked_rules: Vec<CheckedRule>,
    checked_constraints: Vec<ArtifactRef>,
    violations: Vec<Violation>,
}

#[must_use]
pub fn check_candidate(
    basis: &AcceptedBasis,
    candidate: &Candidate,
    limits: EvaluationLimits,
) -> EvaluationResult {
    check_candidate_with_probe(basis, candidate, limits, &NoCancellation)
}

#[must_use]
pub fn check_candidate_with_probe<P: CancellationProbe>(
    basis: &AcceptedBasis,
    candidate: &Candidate,
    limits: EvaluationLimits,
    probe: &P,
) -> EvaluationResult {
    let preflight = preflight_diagnostics(basis, candidate);
    if !preflight.is_empty() {
        return result(
            basis,
            candidate,
            limits,
            PrimaryOutcome::InvalidInputOrModel,
            None,
            Vec::new(),
            preflight,
        );
    }
    if candidate.basis() != basis.scenario_reference()
        || candidate.basis_artifacts() != basis.artifact_order()
        || candidate.checker_contract() != CheckerContractVersion::WP002
    {
        return result(
            basis,
            candidate,
            limits,
            PrimaryOutcome::StaleResult,
            None,
            Vec::new(),
            Vec::new(),
        );
    }
    if exceeds_static_limits(basis, candidate, limits) {
        return incomplete_result(basis, candidate, limits, EvaluationCode::LimitReached);
    }
    let prepared = match prepare_candidate(basis, candidate, limits, probe) {
        Ok(value) => value,
        Err(PrepareFailure::Invalid(diagnostics)) => {
            return result(
                basis,
                candidate,
                limits,
                PrimaryOutcome::InvalidInputOrModel,
                None,
                Vec::new(),
                diagnostics,
            );
        }
        Err(PrepareFailure::Incomplete(code)) => {
            return incomplete_result(basis, candidate, limits, code);
        }
    };
    if probe.is_cancelled(Checkpoint::AfterStructure, 0) {
        return incomplete_result(basis, candidate, limits, EvaluationCode::Cancelled);
    }
    let checked_items = prepared.checked_items;
    let mut state = CheckState {
        basis,
        candidate,
        limits,
        probe,
        prepared,
        checked_items,
        sweep_events: 0,
        checked_rules: vec![CheckedRule::CandidateStructure],
        checked_constraints: Vec::new(),
        violations: Vec::new(),
    };
    if let Err(failure) = check_all_families(&mut state) {
        return failure_result(&state, failure);
    }
    if probe.is_cancelled(Checkpoint::BeforeResultBond, state.checked_items) {
        return incomplete_result(basis, candidate, limits, EvaluationCode::Cancelled);
    }
    let primary = if state.violations.is_empty() {
        PrimaryOutcome::FeasibleCandidate
    } else {
        PrimaryOutcome::CandidateViolatesConstraints
    };
    let qualification = Qualification::new(state.checked_rules, state.checked_constraints);
    let completed = result(
        basis,
        candidate,
        limits,
        primary,
        Some(qualification),
        state.violations,
        Vec::new(),
    );
    let _ignored_after_bond = probe.is_cancelled(Checkpoint::AfterResultBond, 0);
    completed
}

fn preflight_diagnostics(
    basis: &AcceptedBasis,
    candidate: &Candidate,
) -> Vec<EvaluationDiagnostic> {
    let mut diagnostics = Vec::new();
    if candidate.reference().kind() != ArtifactKind::Candidate {
        diagnostics.push(diag(
            EvaluationCode::WrongArtifactKind,
            candidate.reference(),
        ));
    }
    if candidate.basis().kind() != ArtifactKind::Scenario {
        diagnostics.push(diag(EvaluationCode::WrongArtifactKind, candidate.basis()));
    }
    for constraint in basis.constraints() {
        if constraint.semantics().is_none() {
            diagnostics.push(diag(
                EvaluationCode::UnsupportedConstraintSemantics,
                constraint.header().reference(),
            ));
        }
    }
    diagnostics.sort();
    diagnostics.dedup();
    diagnostics
}

fn exceeds_static_limits(
    basis: &AcceptedBasis,
    candidate: &Candidate,
    limits: EvaluationLimits,
) -> bool {
    let segments = basis
        .resources()
        .iter()
        .map(|resource| resource.capacity_segments().len())
        .try_fold(0_usize, usize::checked_add);
    let structural = basis.structural_limits().max_artifacts();
    candidate.selections().len() > limits.selections()
        || candidate.placements().len() > limits.placements()
        || candidate.assignments().len() > limits.assignments()
        || segments.is_none_or(|total| total > limits.capacity_segments())
        || basis.constraints().len() > limits.checked_items()
        || candidate.selections().len() > structural
        || candidate.placements().len() > structural
        || candidate.assignments().len() > structural
}

fn prepare_candidate<P: CancellationProbe>(
    basis: &AcceptedBasis,
    candidate: &Candidate,
    limits: EvaluationLimits,
    probe: &P,
) -> Result<PreparedCandidate, PrepareFailure> {
    let mut diagnostics = Vec::new();
    let mut checked_items = 0;
    let selections = prepare_selections(basis, candidate, limits, &mut checked_items, probe)?;
    let selected_operations = selected_operation_set(basis, &selections, &mut diagnostics);
    let intervals = prepare_intervals(
        basis,
        candidate,
        &selected_operations,
        limits,
        &mut checked_items,
        probe,
        &mut diagnostics,
    )?;
    let assignments = prepare_assignments(
        basis,
        candidate,
        &selected_operations,
        limits,
        &mut checked_items,
        probe,
        &mut diagnostics,
    )?;
    if diagnostics.is_empty() {
        Ok(PreparedCandidate {
            intervals,
            assignments,
            checked_items,
        })
    } else {
        diagnostics.sort();
        diagnostics.dedup();
        if diagnostics.len() > limits.violations() {
            Err(PrepareFailure::Incomplete(EvaluationCode::LimitReached))
        } else {
            Err(PrepareFailure::Invalid(diagnostics))
        }
    }
}

fn prepare_selections<P: CancellationProbe>(
    basis: &AcceptedBasis,
    candidate: &Candidate,
    limits: EvaluationLimits,
    checked_items: &mut usize,
    probe: &P,
) -> Result<BTreeMap<ArtifactRef, ArtifactRef>, PrepareFailure> {
    let requests: BTreeSet<_> = basis
        .requests()
        .iter()
        .map(|item| item.header().reference().clone())
        .collect();
    let alternatives: BTreeMap<_, _> = basis
        .alternatives()
        .iter()
        .map(|item| (item.header().reference().clone(), item))
        .collect();
    let mut selected = BTreeMap::new();
    let mut diagnostics = Vec::new();
    for (index, selection) in candidate.selections().iter().enumerate() {
        periodic_cancel(probe, Checkpoint::PeriodicCandidateRecord, index)?;
        count_prepared(checked_items, limits)?;
        if !requests.contains(selection.request()) {
            diagnostics.push(diag(EvaluationCode::UnknownSelection, selection.request()));
            continue;
        }
        let valid_alternative = alternatives
            .get(selection.alternative())
            .is_some_and(|item| item.request() == selection.request());
        if !valid_alternative {
            diagnostics.push(diag(
                EvaluationCode::UnknownSelection,
                selection.alternative(),
            ));
        }
        if selected
            .insert(selection.request().clone(), selection.alternative().clone())
            .is_some()
        {
            diagnostics.push(diag(
                EvaluationCode::DuplicateSelection,
                selection.request(),
            ));
        }
    }
    for request in requests {
        count_prepared(checked_items, limits)?;
        if !selected.contains_key(&request) {
            diagnostics.push(diag(EvaluationCode::MissingSelection, &request));
        }
    }
    if diagnostics.is_empty() {
        Ok(selected)
    } else {
        Err(PrepareFailure::Invalid(diagnostics))
    }
}

fn selected_operation_set(
    basis: &AcceptedBasis,
    selections: &BTreeMap<ArtifactRef, ArtifactRef>,
    diagnostics: &mut Vec<EvaluationDiagnostic>,
) -> BTreeSet<ArtifactRef> {
    let alternatives: BTreeMap<_, _> = basis
        .alternatives()
        .iter()
        .map(|item| (item.header().reference(), item))
        .collect();
    let mut operations = BTreeSet::new();
    for alternative in selections.values() {
        if let Some(item) = alternatives.get(alternative) {
            operations.extend(item.ordered_operations().iter().cloned());
        } else {
            diagnostics.push(diag(EvaluationCode::UnknownSelection, alternative));
        }
    }
    operations
}

fn prepare_intervals<P: CancellationProbe>(
    basis: &AcceptedBasis,
    candidate: &Candidate,
    selected: &BTreeSet<ArtifactRef>,
    limits: EvaluationLimits,
    checked_items: &mut usize,
    probe: &P,
    diagnostics: &mut Vec<EvaluationDiagnostic>,
) -> Result<BTreeMap<ArtifactRef, HalfOpenInterval>, PrepareFailure> {
    let operations: BTreeMap<_, _> = basis
        .operations()
        .iter()
        .map(|item| (item.header().reference().clone(), item))
        .collect();
    let mut intervals = BTreeMap::new();
    for (index, placement) in candidate.placements().iter().enumerate() {
        periodic_cancel(probe, Checkpoint::PeriodicCandidateRecord, index)?;
        count_prepared(checked_items, limits)?;
        let Some(operation) = operations.get(placement.operation()) else {
            diagnostics.push(diag(
                EvaluationCode::UnknownPlacement,
                placement.operation(),
            ));
            continue;
        };
        if !selected.contains(placement.operation()) {
            diagnostics.push(diag(
                EvaluationCode::UnknownPlacement,
                placement.operation(),
            ));
            continue;
        }
        let interval =
            match HalfOpenInterval::from_duration(placement.start(), operation.duration()) {
                Ok(value) => value,
                Err(_) => {
                    diagnostics.push(diag(EvaluationCode::NumericRange, placement.operation()));
                    continue;
                }
            };
        if !basis.horizon().contains(interval) {
            diagnostics.push(diag(EvaluationCode::NumericRange, placement.operation()));
        }
        if intervals
            .insert(placement.operation().clone(), interval)
            .is_some()
        {
            diagnostics.push(diag(
                EvaluationCode::DuplicatePlacement,
                placement.operation(),
            ));
        }
    }
    for operation in selected {
        count_prepared(checked_items, limits)?;
        if !intervals.contains_key(operation) {
            diagnostics.push(diag(EvaluationCode::MissingPlacement, operation));
        }
    }
    Ok(intervals)
}

fn prepare_assignments<P: CancellationProbe>(
    basis: &AcceptedBasis,
    candidate: &Candidate,
    selected: &BTreeSet<ArtifactRef>,
    limits: EvaluationLimits,
    checked_items: &mut usize,
    probe: &P,
    diagnostics: &mut Vec<EvaluationDiagnostic>,
) -> Result<BTreeMap<ArtifactRef, ArtifactRef>, PrepareFailure> {
    let requirements: BTreeMap<_, _> = basis
        .requirements()
        .iter()
        .map(|item| (item.header().reference().clone(), item))
        .collect();
    let required: BTreeSet<_> = basis
        .requirements()
        .iter()
        .filter(|item| selected.contains(item.operation()))
        .map(|item| item.header().reference().clone())
        .collect();
    let mut assignments = BTreeMap::new();
    for (index, assignment) in candidate.assignments().iter().enumerate() {
        periodic_cancel(probe, Checkpoint::PeriodicCandidateRecord, index)?;
        count_prepared(checked_items, limits)?;
        let Some(requirement) = requirements.get(assignment.requirement()) else {
            diagnostics.push(diag(
                EvaluationCode::UnknownAssignment,
                assignment.requirement(),
            ));
            continue;
        };
        if !required.contains(assignment.requirement()) {
            diagnostics.push(diag(
                EvaluationCode::UnknownAssignment,
                assignment.requirement(),
            ));
        }
        if !requirement
            .eligible_resources()
            .contains(&assignment.resource().clone())
        {
            diagnostics.push(diag(
                EvaluationCode::IneligibleResource,
                assignment.requirement(),
            ));
        }
        if assignments
            .insert(
                assignment.requirement().clone(),
                assignment.resource().clone(),
            )
            .is_some()
        {
            diagnostics.push(diag(
                EvaluationCode::DuplicateAssignment,
                assignment.requirement(),
            ));
        }
    }
    for requirement in required {
        count_prepared(checked_items, limits)?;
        if !assignments.contains_key(&requirement) {
            diagnostics.push(diag(EvaluationCode::MissingAssignment, &requirement));
        }
    }
    Ok(assignments)
}

fn check_all_families<P: CancellationProbe>(
    state: &mut CheckState<'_, P>,
) -> Result<(), CheckFailure> {
    let families = [
        CheckedRule::DomainRange,
        CheckedRule::Selection,
        CheckedRule::Precedence,
        CheckedRule::TimeWindow,
        CheckedRule::ExclusiveResource,
        CheckedRule::CumulativeResource,
    ];
    for family in families {
        if state
            .probe
            .is_cancelled(Checkpoint::BeforeFamily(family), state.checked_items)
        {
            return Err(CheckFailure::Incomplete(EvaluationCode::Cancelled));
        }
        check_family(state, family)?;
        state.checked_rules.push(family);
        if state
            .probe
            .is_cancelled(Checkpoint::AfterFamily(family), state.checked_items)
        {
            return Err(CheckFailure::Incomplete(EvaluationCode::Cancelled));
        }
    }
    Ok(())
}

fn check_family<P: CancellationProbe>(
    state: &mut CheckState<'_, P>,
    family: CheckedRule,
) -> Result<(), CheckFailure> {
    for constraint in state.basis.constraints() {
        if rule_for(constraint.semantics()) != Some(family) {
            continue;
        }
        count_checked(state)?;
        state
            .checked_constraints
            .push(constraint.header().reference().clone());
        let semantics = constraint.semantics().ok_or(CheckFailure::Internal)?;
        match semantics {
            ConstraintSemantics::DomainRange { operation } => {
                check_domain(state, constraint, operation)?
            }
            ConstraintSemantics::Selection { .. } => {}
            ConstraintSemantics::Precedence {
                before,
                after,
                minimum_lag,
            } => check_precedence(state, constraint, before, after, *minimum_lag)?,
            ConstraintSemantics::TimeWindow { operation } => {
                check_window(state, constraint, operation)?
            }
            ConstraintSemantics::ExclusiveResource {
                resource,
                separation,
            } => check_exclusive(state, constraint, resource, *separation)?,
            ConstraintSemantics::CumulativeResource { resource } => {
                check_cumulative(state, constraint, resource)?
            }
        }
    }
    Ok(())
}

fn check_domain<P: CancellationProbe>(
    state: &mut CheckState<'_, P>,
    constraint: &crate::Constraint,
    operation: &ArtifactRef,
) -> Result<(), CheckFailure> {
    let interval = interval(state, operation)?;
    if !state.basis.horizon().contains(interval) {
        push_violation(
            state,
            Violation::new(
                ViolationFamily::DomainRange,
                constraint.header().reference().clone(),
                vec![operation.clone()],
                Some(interval),
                None,
                None,
            ),
        )?;
    }
    Ok(())
}

fn check_precedence<P: CancellationProbe>(
    state: &mut CheckState<'_, P>,
    constraint: &crate::Constraint,
    before: &ArtifactRef,
    after: &ArtifactRef,
    lag: u64,
) -> Result<(), CheckFailure> {
    let before_interval = interval(state, before)?;
    let after_interval = interval(state, after)?;
    let required = before_interval
        .end()
        .checked_add_ticks(lag)
        .map_err(|_| CheckFailure::Internal)?;
    if required > after_interval.start() {
        let region = HalfOpenInterval::new(after_interval.start(), required).ok();
        push_violation(
            state,
            Violation::new(
                ViolationFamily::Precedence,
                constraint.header().reference().clone(),
                vec![before.clone(), after.clone()],
                region,
                None,
                None,
            ),
        )?;
    }
    Ok(())
}

fn check_window<P: CancellationProbe>(
    state: &mut CheckState<'_, P>,
    constraint: &crate::Constraint,
    operation: &ArtifactRef,
) -> Result<(), CheckFailure> {
    let interval = interval(state, operation)?;
    let allowed = state
        .basis
        .operations()
        .iter()
        .find(|item| item.header().reference() == operation)
        .map(crate::NeutralOperation::allowed_window)
        .ok_or(CheckFailure::Internal)?;
    if !allowed.contains(interval) {
        push_violation(
            state,
            Violation::new(
                ViolationFamily::TimeWindow,
                constraint.header().reference().clone(),
                vec![operation.clone()],
                Some(interval),
                None,
                None,
            ),
        )?;
    }
    Ok(())
}

#[derive(Clone)]
struct Activity {
    requirement: ArtifactRef,
    operation: ArtifactRef,
    interval: HalfOpenInterval,
    demand: ExactQuantity,
}

fn activities_for_resource<P: CancellationProbe>(
    state: &CheckState<'_, P>,
    resource: &ArtifactRef,
) -> Result<Vec<Activity>, CheckFailure> {
    let mut activities = Vec::new();
    for requirement in state.basis.requirements() {
        if state
            .prepared
            .assignments
            .get(requirement.header().reference())
            != Some(resource)
        {
            continue;
        }
        let interval = interval(state, requirement.operation())?;
        activities.push(Activity {
            requirement: requirement.header().reference().clone(),
            operation: requirement.operation().clone(),
            interval,
            demand: requirement.demand().clone(),
        });
    }
    activities.sort_by(|left, right| {
        left.interval
            .cmp(&right.interval)
            .then_with(|| left.requirement.cmp(&right.requirement))
    });
    Ok(activities)
}

fn check_exclusive<P: CancellationProbe>(
    state: &mut CheckState<'_, P>,
    constraint: &crate::Constraint,
    resource: &ArtifactRef,
    separation: u64,
) -> Result<(), CheckFailure> {
    let activities = activities_for_resource(state, resource)?;
    let mut events: BTreeMap<Tick, (Vec<usize>, Vec<usize>)> = BTreeMap::new();
    for (index, activity) in activities.iter().enumerate() {
        let release = activity
            .interval
            .end()
            .checked_add_ticks(separation)
            .map_err(|_| CheckFailure::Internal)?;
        events
            .entry(activity.interval.start())
            .or_default()
            .1
            .push(index);
        events.entry(release).or_default().0.push(index);
    }
    let mut active: BTreeSet<usize> = BTreeSet::new();
    for (tick, (releases, acquisitions)) in events {
        for index in releases {
            count_sweep(state)?;
            if !active.remove(&index) {
                return Err(CheckFailure::Internal);
            }
        }
        for index in acquisitions {
            count_sweep(state)?;
            for prior in &active {
                count_checked(state)?;
                let required = activities[*prior]
                    .interval
                    .end()
                    .checked_add_ticks(separation)
                    .map_err(|_| CheckFailure::Internal)?;
                let region = HalfOpenInterval::new(tick, required).ok();
                let pair = [&activities[*prior], &activities[index]];
                push_violation(
                    state,
                    Violation::new(
                        ViolationFamily::ExclusiveResource,
                        constraint.header().reference().clone(),
                        vec![
                            resource.clone(),
                            pair[0].requirement.clone(),
                            pair[0].operation.clone(),
                            pair[1].requirement.clone(),
                            pair[1].operation.clone(),
                        ],
                        region,
                        None,
                        None,
                    ),
                )?;
            }
            if !active.insert(index) {
                return Err(CheckFailure::Internal);
            }
        }
    }
    Ok(())
}

fn check_cumulative<P: CancellationProbe>(
    state: &mut CheckState<'_, P>,
    constraint: &crate::Constraint,
    resource_ref: &ArtifactRef,
) -> Result<(), CheckFailure> {
    let resource = state
        .basis
        .resources()
        .iter()
        .find(|item| item.header().reference() == resource_ref)
        .cloned()
        .ok_or(CheckFailure::Internal)?;
    let activities = activities_for_resource(state, resource_ref)?;
    let mut events: BTreeMap<Tick, (Vec<usize>, Vec<usize>)> = BTreeMap::new();
    events.entry(state.basis.horizon().start()).or_default();
    events.entry(state.basis.horizon().end()).or_default();
    for (index, activity) in activities.iter().enumerate() {
        events
            .entry(activity.interval.start())
            .or_default()
            .1
            .push(index);
        events
            .entry(activity.interval.end())
            .or_default()
            .0
            .push(index);
    }
    for segment in resource.capacity_segments() {
        events.entry(segment.interval().start()).or_default();
        events.entry(segment.interval().end()).or_default();
    }
    let ticks: Vec<_> = events.keys().copied().collect();
    let zero = ExactQuantity::new(0, resource.capacity().unit(), resource.capacity().scale())
        .map_err(|_| CheckFailure::Internal)?;
    let mut observed = zero;
    let mut active = BTreeSet::new();
    for pair in ticks.windows(2) {
        let (releases, acquisitions) = events.get(&pair[0]).ok_or(CheckFailure::Internal)?;
        for index in releases {
            count_sweep(state)?;
            if !active.remove(index) {
                return Err(CheckFailure::Internal);
            }
            observed = observed
                .checked_sub(&activities[*index].demand)
                .map_err(|_| CheckFailure::Internal)?;
        }
        for index in acquisitions {
            count_sweep(state)?;
            if !active.insert(*index) {
                return Err(CheckFailure::Internal);
            }
            observed = observed
                .checked_add(&activities[*index].demand)
                .map_err(|_| CheckFailure::Internal)?;
        }
        count_sweep(state)?;
        let region = HalfOpenInterval::new(pair[0], pair[1]).map_err(|_| CheckFailure::Internal)?;
        let capacity = capacity_at(&resource, region.start())
            .ok_or(CheckFailure::Internal)?
            .clone();
        if observed.scaled_value() > capacity.scaled_value() {
            let mut references = vec![resource_ref.clone()];
            for index in &active {
                let item = &activities[*index];
                references.push(item.requirement.clone());
                references.push(item.operation.clone());
            }
            if references.len() > crate::outcome::MAX_VIOLATION_REFERENCES {
                return Err(CheckFailure::Incomplete(EvaluationCode::LimitReached));
            }
            push_violation(
                state,
                Violation::new(
                    ViolationFamily::CumulativeResource,
                    constraint.header().reference().clone(),
                    references,
                    Some(region),
                    Some(observed.clone()),
                    Some(capacity),
                ),
            )?;
        }
    }
    Ok(())
}

fn capacity_at(resource: &crate::NeutralResource, tick: Tick) -> Option<&ExactQuantity> {
    if resource.capacity_segments().is_empty() {
        return Some(resource.capacity());
    }
    resource
        .capacity_segments()
        .iter()
        .find(|segment| segment.interval().start() <= tick && tick < segment.interval().end())
        .map(crate::CapacitySegment::capacity)
}

fn interval<P>(
    state: &CheckState<'_, P>,
    operation: &ArtifactRef,
) -> Result<HalfOpenInterval, CheckFailure> {
    state
        .prepared
        .intervals
        .get(operation)
        .copied()
        .ok_or(CheckFailure::Internal)
}

fn rule_for(semantics: Option<&ConstraintSemantics>) -> Option<CheckedRule> {
    match semantics? {
        ConstraintSemantics::DomainRange { .. } => Some(CheckedRule::DomainRange),
        ConstraintSemantics::Selection { .. } => Some(CheckedRule::Selection),
        ConstraintSemantics::Precedence { .. } => Some(CheckedRule::Precedence),
        ConstraintSemantics::TimeWindow { .. } => Some(CheckedRule::TimeWindow),
        ConstraintSemantics::ExclusiveResource { .. } => Some(CheckedRule::ExclusiveResource),
        ConstraintSemantics::CumulativeResource { .. } => Some(CheckedRule::CumulativeResource),
    }
}

fn count_checked<P: CancellationProbe>(state: &mut CheckState<'_, P>) -> Result<(), CheckFailure> {
    state.checked_items = state
        .checked_items
        .checked_add(1)
        .ok_or(CheckFailure::Internal)?;
    if state.checked_items > state.limits.checked_items() {
        Err(CheckFailure::Incomplete(EvaluationCode::LimitReached))
    } else {
        Ok(())
    }
}

fn count_sweep<P: CancellationProbe>(state: &mut CheckState<'_, P>) -> Result<(), CheckFailure> {
    state.sweep_events = state
        .sweep_events
        .checked_add(1)
        .ok_or(CheckFailure::Internal)?;
    if state.sweep_events > state.limits.sweep_events() {
        return Err(CheckFailure::Incomplete(EvaluationCode::LimitReached));
    }
    if state.sweep_events % 1_024 == 0
        && state
            .probe
            .is_cancelled(Checkpoint::PeriodicSweepEvent, state.sweep_events)
    {
        return Err(CheckFailure::Incomplete(EvaluationCode::Cancelled));
    }
    Ok(())
}

fn push_violation<P: CancellationProbe>(
    state: &mut CheckState<'_, P>,
    violation: Violation,
) -> Result<(), CheckFailure> {
    if state.violations.len() >= state.limits.violations() {
        return Err(CheckFailure::Incomplete(EvaluationCode::LimitReached));
    }
    state.violations.push(violation);
    Ok(())
}

fn periodic_cancel<P: CancellationProbe>(
    probe: &P,
    checkpoint: Checkpoint,
    index: usize,
) -> Result<(), PrepareFailure> {
    let ordinal = index
        .checked_add(1)
        .ok_or(PrepareFailure::Incomplete(EvaluationCode::LimitReached))?;
    if ordinal % 1_024 == 0 && probe.is_cancelled(checkpoint, ordinal) {
        Err(PrepareFailure::Incomplete(EvaluationCode::Cancelled))
    } else {
        Ok(())
    }
}

fn count_prepared(
    checked_items: &mut usize,
    limits: EvaluationLimits,
) -> Result<(), PrepareFailure> {
    *checked_items = checked_items
        .checked_add(1)
        .ok_or(PrepareFailure::Incomplete(EvaluationCode::LimitReached))?;
    if *checked_items > limits.checked_items() {
        Err(PrepareFailure::Incomplete(EvaluationCode::LimitReached))
    } else {
        Ok(())
    }
}

fn failure_result<P: CancellationProbe>(
    state: &CheckState<'_, P>,
    failure: CheckFailure,
) -> EvaluationResult {
    match failure {
        CheckFailure::Incomplete(code) => {
            incomplete_result(state.basis, state.candidate, state.limits, code)
        }
        CheckFailure::Internal => result(
            state.basis,
            state.candidate,
            state.limits,
            PrimaryOutcome::InternalFailure,
            None,
            Vec::new(),
            vec![EvaluationDiagnostic::new(
                EvaluationCode::InternalInvariant,
                None,
            )],
        ),
    }
}

fn incomplete_result(
    basis: &AcceptedBasis,
    candidate: &Candidate,
    limits: EvaluationLimits,
    code: EvaluationCode,
) -> EvaluationResult {
    result(
        basis,
        candidate,
        limits,
        PrimaryOutcome::IncompleteEvaluation,
        None,
        Vec::new(),
        vec![EvaluationDiagnostic::new(code, None)],
    )
}

fn result(
    basis: &AcceptedBasis,
    candidate: &Candidate,
    limits: EvaluationLimits,
    primary: PrimaryOutcome,
    qualification: Option<Qualification>,
    violations: Vec<Violation>,
    diagnostics: Vec<EvaluationDiagnostic>,
) -> EvaluationResult {
    EvaluationResult::new(
        primary,
        candidate.normalized(),
        basis.scenario_reference().clone(),
        basis.artifact_order().to_vec(),
        CheckerContractVersion::WP002,
        limits,
        qualification,
        violations,
        diagnostics,
    )
}

fn diag(code: EvaluationCode, subject: &ArtifactRef) -> EvaluationDiagnostic {
    EvaluationDiagnostic::new(code, Some(subject.clone()))
}
