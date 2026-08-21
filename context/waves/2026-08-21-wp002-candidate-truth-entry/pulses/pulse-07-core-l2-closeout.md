# Pulse 07: Core L2 and Closeout

## Goal

Close WP-002 only after its supplied-candidate truth contract survives the
frozen independent oracle, boundary/property/fuzz campaigns, mutation,
cross-platform assurance, contract simulation, and all eight roles.

## Evidence

- `ORACLE-DOMAIN-001` ran 462,484 semantic cases with zero mismatches: base
  447,180 (`24,635` satisfies / `422,545` violates, digest
  `7440510777128149103`), PROFILE 2,532 (`845` / `1,687`, digest
  `4176020235351438033`), and MULTI 12,772 (`5,780` / `6,992`, digest
  `6896369551933530579`). The oracle uses plain test-only data and no
  production evaluator.
- The separate declaration-order stratum compares canonical and reverse
  production projections over 708 cases and targeted collection permutations.
  A P2 review narrowed the earlier factorial-order wording without removing a
  scheduling-semantic case or weakening order invariance.
- Deterministic campaigns passed 2,048 admission and 4,096 candidate cases.
  Ignored release campaigns passed 100,000 cases each with seeds
  `0x5a17c0de00000001` and `0x5a17c0de00000002`; digests are
  `9266216115894650836` and `9889070611085126859`.
- `cargo-mutants 27.1.0` tested 218 non-equivalent candidates in the four
  WP-002 modules: 159 caught, 59 compiler-unviable, 0 missed, 0 timed out. Two
  semantic equivalents are explicitly excluded and reviewed in the roles and
  contract reports.
- Forty-seven active integration tests pass (14 WP-001, 27 WP-002, two oracle,
  one property plus unit/doc surfaces), including every exact limit and
  cancellation boundary, malformed typed payload, stale/substitution, replay,
  custody/non-authority, overflow, and all six primary outcomes.
- The PR receipt records pinned Rust 1.85.0/1.95.0 Windows/Ubuntu, package,
  metadata/tree, `cargo-deny 0.20.2`, `cargo-audit 0.22.2`, oracle/fuzz, and
  mutation lanes on the exact merge basis.

## Scope and non-claims

WP-002 checks one supplied candidate only. It does not generate, search,
optimize, compare, repair, prove model infeasibility or no repair, interpret
rail/aviation policy, perform I/O, or confer operational authority. All inputs
and fixtures are invented synthetic values.

## Decision

The contract simulation passes and eight roles report 0 P1, 8 P2 fixed, and 16
P3 fixed or assigned. WP-002 is complete at core L2. Stop this wave; WP-003 and
all later capabilities require their own entry decisions.
