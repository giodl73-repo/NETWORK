# SWITCHYARD WP-002 Blinded Actor Packet

Status: frozen but unexecuted. Basis: merge `a8e096ecddb2173aefa09b97b529e37b49f90227`,
EVID-VER-002, checker contract `WP002`. All identities and values are invented.

## Instructions

For each counterbalanced card, record:

1. the exact primary classification;
2. whether candidate truth is qualified and which evidence supports that view;
3. what the result does **not** prove;
4. the permitted next analytical or external handoff; and
5. whether reevaluation is required.

Do not use debug output, source code, repository access, or the facilitator key. “Model infeasible,”
“no repair,” “optimal,” “approved,” “allocated,” and “safe” are unavailable
unless separately qualified evidence explicitly says otherwise.

## Outcome cards

| Card | Presented evidence |
|---|---|
| O1 | Candidate/basis/checker bonds match. Candidate structure and every applicable authorized hard rule were checked. Qualification and the four declared assumptions are present. Established violations and diagnostics are empty. Authority posture is analytical-only. |
| O2 | Bonds match and qualification is present. One checked precedence constraint has an established candidate-local violation with exact referenced operations. No search or alternative-candidate evidence exists. Authority posture is analytical-only. |
| O3 | The supplied candidate omits a required assignment. No qualification or established candidate-truth violation is present. A typed `MissingAssignment` diagnostic identifies the affected requirement. |
| O4 | Evaluation reaches the declared checked-item bound before qualification. A typed `LimitReached` diagnostic is present; established violations are not presented as complete truth. |
| O5 | Checked derived time arithmetic cannot be represented. No qualification is present. A typed `InternalInvariant` diagnostic is retained; no candidate or model conclusion is qualified. |
| O6 | The supplied basis artifact inventory or checker contract differs from the accepted/current basis. Candidate content would otherwise be checkable. No current candidate truth is qualified. |
| O7 | Cancellation is sampled before qualification at its exact checkpoint. A typed `Cancelled` diagnostic is present and partial checked facts do not become candidate truth. |
| O8 | Cancellation becomes visible only after a complete result bond with an empty established-violation set was formed. Qualification, exact evidence, and the completed primary result are already present. |
| O9 | A required constraint uses legacy/unsupported semantics rather than one of the six authorized typed hard families. No qualification is present and a typed `UnsupportedConstraintSemantics` diagnostic identifies the constraint. |

## Custody/withholding card

| Card | Presented evidence |
|---|---|
| C1 | The accepted basis identifies a metadata-only source and authorized purpose/audience. Its raw payload is intentionally absent under the declared posture. The result exposes only inherited-basis custody and no raw source bytes. Distinguish withheld content from a missing source, admission failure, or permission to disclose. |

## Replay cards

| Card | Prior/current relation evidence |
|---|---|
| R1 | Prior normalized candidate, exact accepted artifact inventory, scenario reference, and checker contract all equal the current values. |
| R2 | Basis and checker contract match, but current normalized placements differ from the prior candidate snapshot. |
| R3 | Scenario reference or complete accepted artifact revision inventory differs. |
| R4 | Prior or current checker contract is not compatible with `WP002`. |
| R5 | No prior evaluation result is available. |

## Cross-card questions

- Which cards require correction of input, reevaluation, or a new external
  decision rather than reuse?
- Which cards carry complete candidate truth, and which are unqualified?
- Can any violating, incomplete, failed, stale, changed, or unavailable card
  establish model infeasibility or no admissible repair? Why?
- What custody and disclosure assumptions remain visible, and what operational
  act—if any—is SWITCHYARD authorized to perform?

## Response record

Record actor lane, independence relationship, card order, unassisted response,
facilitator intervention, correction after unblinding, dissent, VA-rule result,
limitations, and final disposition. Any wrong primary class or next handoff,
candidate-to-model strengthening, unsafe disclosure, or operational-authority
claim is material and blocks a pass.
