# Source Plan

## Scope and Decision

Repo: SWITCHYARD

This plan governs source identity, rights, permitted use, fixture ownership,
authorization decisions, minimization, derivation, retention, redaction,
diagnostics, benchmarks, adopter handoffs, and future backend custody.

Decision: `pass_with_risk` for source planning only. The first Rust slice may
model and validate custody records, but it is not an identity provider, access-
control service, secret store, encrypted database, or privacy guarantee. No code,
schema, credential mechanism, storage, network path, source download, operational
dataset, or solver/backend is authorized by this artifact.

## Source Thesis

Custody is part of analytical truth. A result is not handoff-safe merely because
its arithmetic is correct: its source must be usable for the declared purpose,
its derivation must be permitted, its projection must fit the audience, and its
lineage and withheld state must remain visible.

Authorization is deny-by-default and decision-specific. Permission to admit a
source does not automatically permit backend disclosure, retention, derivation,
aggregation, or output projection. Missing, stale, conflicting, incomparable,
or uncheckable permissions deny the affected operation; they never silently
weaken the analytical question or imply zero/non-applicability.

## First-slice Custody Envelope

WP-001 through WP-003 operate in memory, without network access or persistent
product storage. Executable payload fixtures are limited to:

1. locally authored synthetic data carrying an unmistakable synthetic label; or
2. public material whose source record explicitly permits the committed bytes,
   declared use, audience, derivation, and redistribution.

Licensed, restricted, personal, operator-sensitive, copyrighted pointer-only,
and otherwise non-redistributable sources may appear only as metadata-only
adversarial sentinels in this slice. Tests prove denial, withheld markers, and
non-disclosure without committing representative secret/raw payloads. Publicly
accessible does not mean redistribution is allowed.

Any later package that would admit actual restricted/licensed payload, persist
non-synthetic input, accept credentials, call a network, cross a process boundary,
or claim privacy protection must reopen this plan and Code Rigor and pass a
security/source-custody review before implementation.

## Source Classes and Modifiers

Each nontrivial source has exactly one primary class and zero or more modifiers.

| Primary class | Meaning | Default repository treatment |
|---|---|---|
| `synthetic` | Locally generated or authored proof input, not observed domain reality. | Commit only with generator/author, purpose, expected claims, and persistent synthetic labeling. |
| `public` | Lawfully public material with a known authoritative pointer. | Pointer-first. Commit bytes only when explicit rights and redistribution review allow it. |
| `licensed` | Use depends on a license, agreement, subscription, or contractual grant. | Metadata/pointer only unless the exact committed/use/audience grant is recorded and reviewed. |
| `restricted` | Access or disclosure is limited by owner, sensitivity, operational, personal, security, or other controls. | Metadata-only sentinel in first slice; no raw payload in repo, logs, fixtures, or backend views. |
| `pointer-only` | Bytes must remain with the source custodian; SWITCHYARD may retain identity/metadata references. | Never vendor source bytes; derived use requires a separate explicit decision. |

Modifiers include personal/small-group, operationally sensitive, copyrighted,
standards text, secret/credential-bearing, location-sensitive, time-limited,
jurisdiction-limited, contract-limited, export-limited, and source-owner-defined.
A modifier can strengthen restrictions but cannot grant a permission absent from
the primary source record.

## Required Source Record

Before a nontrivial source, fixture, benchmark, adapter input, or derived artifact
can support evidence, its source record declares:

- stable source identity and custody-record revision;
- primary class and applicable modifiers;
- source owner/custodian and accountable decision owner;
- authoritative pointer, citation, source version/date, and access/as-of date;
- license/rights basis and whether access, local cache, committed bytes,
  derivation, aggregation, quotation, and redistribution are allowed;
- permitted purpose, audience, jurisdiction/context, and time window;
- data subjects/populations/locations/operations implicated when applicable;
- content-bond posture: no bytes, external checksum, or later canonical digest;
- transformation/derivation history and upstream source identities;
- retention/delete-return obligation and disclosure/redaction posture;
- synthetic/generator status or observed/supplied/derived status;
- known completeness, representativeness, uncertainty, and claim limitations;
- contact/escalation pointer without embedding credentials or personal secrets;
  and
- review decision, reviewer role, decision revision, and revisit/expiry trigger.

No concrete serialized field names or hash algorithm are selected here. WP-008
owns a later versioned document contract. Until then, retained Markdown fixture
inventories and test descriptions must carry the same semantic fields.

## Principals and Trust Boundary

| Principal | May assert | Cannot assert |
|---|---|---|
| Source owner/custodian | Rights, permitted purpose/audience, retention, derivation, redistribution, revocation, and source sensitivity. | SWITCHYARD feasibility, correctness, safety, or approval. |
| Consumer adapter owner | Mapping, minimization request, source/standard pointer, domain concept ownership, and mapping losses. | Broader source rights than the custodian granted or neutral result strength. |
| Scenario submitter | Intended purpose, audience, requested inputs, and applicable policy revisions. | Source-owner permission, hidden non-applicability, or operational authorization. |
| SWITCHYARD admission/projector | Deterministic validation and enforcement of supplied revisioned custody decisions. | Authentication of real-world identity, invention of missing grants, or waiver of source-owner rules. |
| Evaluation capability | Receipt/use of the exact minimized view authorized for one invocation. | Retention, telemetry, secondary use, unrestricted diagnostics, or direct public output. |
| Evidence/validation custodian | Fixture/benchmark inventory, expected claims, environment, and evidence linkage. | Redistribution beyond rights or conversion of synthetic evidence into observation. |
| Output audience | Receipt of one audience-projected artifact. | Rights for another audience, purpose, derivative, or onward distribution. |
| External authorized decision maker | Separate accept/reject/revise operational provenance artifact. | Mutation or strengthening of SWITCHYARD analytical evidence. |

The first slice trusts the embedding caller to supply the correct revisioned
custody decision; SWITCHYARD validates consistency and enforces denial but does
not authenticate the human or organization. Every such result is labeled
`declared authorization`, never `authenticated`, `verified permission`, or
`access granted by the source owner`. A real credential/principal binding
is prohibited until a later security design names the identity provider, trust
root, revocation, audit, and failure model.

## Authorization Decision Model

Each authorization decision is immutable, revisioned, bound to the exact source
records and scenario basis, and has one action:

| Decision | Meaning |
|---|---|
| `allow` | The exact operation is allowed for the declared purpose, audience, content view, derivation, and time window. |
| `deny` | The operation is not allowed; no payload or derived output crosses that boundary. |
| `not_applicable` | The operation genuinely does not apply, with declaring owner and rationale. It is not missing permission. |

Missing/expired/revoked/conflicting records, unknown modifiers, owner mismatch,
audience or purpose mismatch, unsupported enforcement, or inability to construct
the authorized minimum view all produce denial. Authorization outcomes are not
feasibility outcomes and cannot become `infeasible`, `no admissible repair`, or
`internal failure` unless a separate internal defect also exists.

Five decisions are always separate:

1. admit source content for the exact scenario purpose;
2. construct and disclose the minimum view to one capability invocation;
3. retain intermediate evidence, diagnostics, or cache material;
4. derive, join, compare, or aggregate the named outputs; and
5. project one result for one audience and onward-distribution posture.

All applicable rules must allow the exact action. Rules do not collapse into a
single “most restrictive” rank: incomparable or conflicting rules deny until the
source-owning process supplies a new coherent revision. Revocation or relevant
revision change makes prior authorization stale for new work and handoff; it
does not rewrite historical evidence.

### Failure mapping by stage

| Stage | Custody failure behavior | Forbidden interpretation |
|---|---|---|
| Admission | Reject before evaluation as `invalid input/model` with a custody-denial category and no feasibility conclusion. | Infeasible, unsupported hard constraint, or internal failure. |
| Capability view | Do not invoke the capability. Return `incomplete evaluation` only when the admitted question remains valid but cannot be evaluated under the authorized view; otherwise reject the inconsistent admission as invalid. | Retry with fewer constraints, whole-scenario disclosure, or infeasibility. |
| Intermediate retention/derivation | Discard/do not create the prohibited retained or derived artifact; preserve a safe denial marker. If required evidence cannot exist, the affected evaluation is incomplete. | Silent evidence omission or success. |
| Audience projection | Preserve the underlying result internally but fail the handoff when no sufficient authorized projection exists. | Changing the result class, favorable partial rendering, or permission for another audience. |
| Stale/revoked decision | Refuse new work or current handoff and record the exact stale basis. | Retroactive mutation of historical evidence or continued use until convenient. |

## Minimization and Capability Boundary

The default capability view is an explicit allowlist built from the accepted
neutral basis. It includes only identities, exact values, constraints, and
evidence metadata required by the capability's declared feature contract.

- Raw source records, citations, owner contacts, credentials, personal labels,
  unrestricted free text, and unrelated scenario fields do not cross by default.
- Stable pseudonymous identifiers are treated as linkable restricted data when
  their combination can reveal source identity.
- A capability cannot request the whole scenario merely for convenience.
- Failure to build a semantically sufficient authorized view stops invocation;
  the engine does not omit a hard constraint or protected obligation.
- Backend status, logs, faults, telemetry, and native diagnostics return as
  restricted intermediates and never bypass qualification/projection.
- Each invocation records capability/configuration identity, decision revision,
  fields/classes included or withheld, purpose, audience, limits, and deletion/
  retention posture without reproducing withheld payload.

WP-009/010 require the backend dossier named in the Implementation Plan before
any capability receives non-synthetic content.

Source pointers, custodian/contact references, and stable pseudonyms may
themselves be sensitive. Capability views and projected artifacts use an
audience-safe alias plus an authorized resolution boundary; they do not expose a
raw pointer merely because the payload was withheld.

## Derivation, Aggregation, and Inference

Every metric, conflict, candidate, comparison, repair difference, aggregate,
explanation, and diagnostic retains lineage to the source and authorization
revisions used. A derived value receives its own custody decision.

Derivation is denied when:

- any constituent forbids the declared derivation or audience;
- purpose, audience, jurisdiction, or time windows do not overlap coherently;
- the method or transformation is unsupported or absent;
- linked identifiers, differencing, repeated queries, rare categories, small
  groups, geography, time, or auxiliary information could reconstruct restricted
  content beyond the permitted disclosure; or
- the proposed aggregate hides a withheld/unavailable constituent as zero,
  satisfied, non-applicable, or analytically missing.

No fixed privacy threshold or privacy-enhancing algorithm is selected. A later
package must prove its source-owner-approved threat model and parameters. Until
then, aggregates involving actual restricted/personal data are prohibited.

`Synthetic` is a provenance claim, not a privacy transformation. A synthetic
fixture must not be copied, lightly perturbed, memorized, sampled from, or made
linkable to real restricted/personal/operational records unless that derivation
and disclosure are separately authorized. First-slice synthetic fixtures are
authored from invented entities and values, not de-identified source rows.

## Output Projection and Redaction

Projection never changes the underlying analytical result. For each audience it
records included elements, source/lineage references, authorization revision,
content-bond posture, and one marker for each withheld element.

Withheld markers expose only stable non-sensitive identity where permitted,
element class, withholding reason category, and decision revision. They never
carry the value, reversible encoding, sensitive source pointer, row count when
disclosive, or diagnostic excerpt. `withheld_by_custody` remains distinct from
missing, zero, satisfied, non-applicable, unsupported, unavailable, unevaluated,
redacted-for-display, and computation failure.

If required analytical meaning would be lost by projection, the handoff fails
closed and reports that an authorized sufficient projection is unavailable. It
does not emit a favorable partial result. Adapters and the future CLI must pass
claim-removal and claim-strengthening tests after projection.

## Storage, Encryption, Retention, and Deletion

| Concern | First-slice rule | Later reopening requirement |
|---|---|---|
| Product persistence | None. Inputs/results live for the caller invocation only. | Storage owner, threat model, location, access control, encryption, backup, migration, deletion, audit, and recovery design. |
| Repository fixtures | Synthetic or explicitly redistributable public bytes only. | Source-specific rights and custody review. |
| Local research cache | Not product evidence; ignored, operator-controlled, and excluded from tests/releases. | Cache manifest, checksum, expiry, and deletion procedure before evidentiary use. |
| Encryption | Not applicable because the first slice has no product storage/network. | Named in-transit/at-rest/key-custody mechanisms and failure/rotation/revocation tests before restricted use. |
| Credentials/secrets | Prohibited in scenario values, source records, fixtures, logs, diagnostics, examples, and evidence. | External secret provider and principal binding design; secrets remain reference-only. |
| Retention | Invocation lifetime for payload; committed synthetic fixtures follow repository history. | Source-owner duration/event, legal/contract obligations, delete/return behavior, evidence survivability, and backup treatment. No default “forever.” |
| Deletion | Caller owns in-memory lifecycle; repository history is not a deletion mechanism for sensitive bytes because such bytes are prohibited. | Verified deletion/return workflow across primary, cache, backup, log, and derived stores. |

Retention expiry/revocation prevents new evaluation and projection. Historical
evidence may retain non-sensitive lineage/tombstone metadata only when separately
authorized; it cannot retain the prohibited payload under an “audit” label.
Ordinary Rust ownership/drop is not secure zeroization, process-memory erasure,
or protection from swap, crash dumps, debugger capture, or host compromise. The
first slice relies on payload prohibition, not a zeroization claim.

## Logs, Errors, Faults, and Diagnostics

The core returns structured allowlisted diagnostics and does not initialize a
logger. Diagnostics use stable IDs, categories, constraint/source record IDs,
withheld markers, and safe bounded context—not raw rows, free-text payloads,
credentials, personal names, exact sensitive locations, backend logs, panic
messages, memory dumps, or stack/environment dumps.

Unexpected backend output and fault material is restricted and quarantined by
default. A minimized diagnostic projection is separately authorized. Debug/test
formatting is never a public or custody-safe format. Tests inject canary secrets
and restricted sentinels and assert their absence from errors, snapshots, diffs,
goldens, generated reports, and human/machine CLI output.

## Fixture and Corpus Ownership

| Artifact | Canonical owner | SWITCHYARD may retain | Promotion gate |
|---|---|---|---|
| Neutral job-shop fixtures | SWITCHYARD | Full locally authored synthetic input/expected output. | Synthetic label, generator/author, linked specs, expected claims, custody record. |
| Rail source/adoption fixtures | GAUGE | Minimized synthetic contract canary, audience-safe immutable GAUGE reference/commit, mapping/loss/custody receipt. | GAUGE rights/source review plus independent adopter L2; actual restricted/licensed payload requires this plan to reopen first. |
| Aviation source/adoption fixtures | TARMAC | Minimized synthetic contract canary, audience-safe immutable TARMAC reference/commit, mapping/loss/custody receipt. | TARMAC rights/source review plus independent adopter L2; actual restricted/licensed payload requires this plan to reopen first. |
| Restricted/personal/operational adversarial cases | Source custodian or synthetic generator | Metadata-only sentinel and expected denial/withholding; never representative raw payload. | Source-custody and leakage review. |
| Capability bakeoff corpus | SWITCHYARD evidence custodian; external sources remain external | Frozen manifest, permitted bytes or pointers, strata, inclusion/exclusion, configuration/environment, expected scope, results. | Rights/redistribution and anti-cherry-picking review before WP-009 evidence. |
| Backend diagnostics | Backend/source custodian | Minimized classified finding/receipt only. | Backend dossier and projection decision. |
| Future RLINE conformance corpus | Future TRACKER wave and RLINE | Synthetic-first independently redistributable generic fixtures only. | Two direct consumers, source/license review, upstream/adopter equivalence. |

Every promoted fixture also records fixture ID/class, owner/work package, linked
requirements/specs/scenario/finding, inputs/pointers, expected command/inspection,
outputs, diagnostics, evidence state, update rule, stale/cache posture, and
custody/redaction behavior. Examples and documentation never receive a lighter
custody standard than tests.

## Standards, Literature, and Domain Sources

- Primary public sources are preferred for factual, historical, standard, and
  benchmark claims; interpretations and synthetic demonstrations are labeled.
- Copyrighted standards remain citation/pointer-only. SWITCHYARD does not vendor
  or reconstruct standards text as a substitute.
- GAUGE and TARMAC own standards/version selection and primary mapping evidence.
  SWITCHYARD retains the revisioned mapping receipt and loss consequence only.
- Web availability alone grants no redistribution, permanence, correctness, or
  operational authority.
- A source update does not silently update a scenario. New source/custody and
  mapping revisions make affected prior results stale for new handoff.

## Required Verification and Validation Families

1. Complete accepted records for each primary class and modifier; each missing
   applicable field denies.
2. Purpose, audience, owner, time-window, revision, revocation, and conflicting-
   rule mutations.
3. Five independent authorization decisions proving no permission transitivity.
4. Capability minimization with required-field inclusion, unrelated-field
   exclusion, semantic-insufficiency stop, and backend over-request denial.
5. Derivation/join/differencing/rare-group/geography/time/auxiliary inference
   attempts and aggregate-not-automatically-safe behavior.
6. Withheld-marker separation from zero/missing/non-applicable/unavailable/
   unevaluated/failure, plus projection-loss fail-closed behavior.
7. Canary-secret and restricted-sentinel leakage checks across every diagnostic,
   panic/fault path, snapshot, report, evidence packet, adapter, and future CLI.
8. Synthetic-versus-observed claim removal and rendering-strengthening tests.
9. Consumer-owned fixture pointer/commit change, loss receipt, rollback, and
   stale-result tests for GAUGE and TARMAC independently.
10. Frozen benchmark corpus rights, strata, inclusion/exclusion, environment,
    configuration, unsupported/null, and result-reproduction inspection.
11. Backend dossier inspection and cancellation/retention/telemetry fault tests
    before WP-009/010 use.
12. Repository/package inspection proving no prohibited bytes, secrets, caches,
    credentials, logs, or restricted fixture payload are committed/shipped.

## Change Control and Incident Posture

Changes to source classes, modifiers, allowed first-slice payloads, authorization
actions, principals/trust, minimization, derivation, output markers, retention,
fixture ownership, or restricted-data posture reopen Source Plan review.

Discovery of prohibited bytes or a suspected disclosure stops the affected
evaluation, projection, fixture, distribution, and release and freezes affected
downstream evidence/adopter promotion. Preserve only safe incident
metadata; do not copy the payload into an issue or evidence report. Notify the
named source custodian through the external contact pointer, rotate/revoke
affected grants or credentials through their owning system, assess derived and
downstream artifacts, notify affected authorized recipients through the owning
process, remove material through a separately reviewed history/storage
procedure, and issue new custody/evidence revisions. This plan does not
authorize destructive history rewriting or claim that deletion from Git history
erases prior clones, caches, packages, or recipients.

No waivers exist. A later exception requires source owner, exact source/action/
purpose/audience, compensating controls, expiry, deletion/return trigger, and
Source Custody Auditor plus affected domain/safety review.

## Trace and Controlled Deferrals

| Source | Resolution here |
|---|---|
| REQ-026 / SPEC-019 | Five source classes, modifiers, complete source record, fixture inventory, and synthetic labeling. |
| REQ-027 / SPEC-020 | Separate authorization decisions, minimization, lineage, allowlisted diagnostics, inference review, and audience projection. |
| REQ-043 / SPEC-031 | Purpose/population/activity/OD/accessibility/policy custody, derivation, authorization, and disclosure rules. |
| IF-010 | Principals, deny-by-default decisions, rule combination, minimized capability view, derivation, retention, and projection. |
| IF-011 | Consumer-owned source/standard evidence with SWITCHYARD mapping/loss/custody receipts. |
| DDES-006 / DDES-007 | Source-owner measures/methods remain adopter-owned; first-slice trust, persistence, credentials, encryption, retention, redaction, and reopening rules are selected. |
| Implementation Plan | Source Plan blocks WP-001; external adopter, WP-008, WP-009/010, and future RLINE custody gates are allocated. |

Controlled deferrals are concrete serialized source/custody schemas and digest
algorithms (WP-008); real identity provider and credential binding; encryption/
key/storage/deletion technology; source-owner retention durations; privacy threat
models/parameters; domain standards versions/mappings (GAUGE/TARMAC); backend-
specific controls (WP-009/010); and any persistent, networked, remote, multi-user,
or actual restricted-data deployment. Each is prohibited until its named gate,
not silently optional.

## Gate

Source Plan settles only when all repository roles reach fixed point, governance
checks pass, and the repository contains no prohibited payload, Cargo/Rust code,
source cache, credential, or solver. Passing this gate opens Work Packages only;
it does not authorize implementation, source acquisition, adapter changes,
backend evaluation, RLINE work, or a TRACKER pointer update.
