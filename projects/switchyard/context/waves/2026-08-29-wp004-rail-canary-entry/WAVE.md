# Wave: WP-004 Rail Contract Canary Entry

## Goal

Authorize and then prove one minimized synthetic rail mapping canary without
moving rail semantics or authority into SWITCHYARD.

## Trigger

WP-003 is complete at job-shop L2 on merge `3b253c9`, and its bounded AI
validation simulation closed on merge `462e03c`. WP-004 is the first eligible
successor but retains a separate entry review.

## Pulse table

| Pulse | Deliverable | Status | Outcome |
|---:|---|---|---|
| 01 | WP-004 entry review | settled | Authorized only locally authored test/support canary fixtures and receipts, with exact loss, custody, ownership, and non-authority boundaries. |
| 02 | WP-004 canary implementation and L1 Verification | blocked by Pulse 01 merge | Implement the authorized tests and retain VER-006 receipts. |
| 03 | WP-004 AI validation simulation | blocked by Pulse 02 | Adversarially test mapping comprehension and claim-removal without calling it GAUGE adoption or real validation. |

## Boundary

Pulse 01 changes `REVIEW.md` and review evidence only. No Rust, dependency,
schema, public API, adapter, external source, GAUGE/TARMAC/TRACKER change, or
operational claim belongs in this pulse.

## Stop rule

Question-changing loss, inferred rail/calendar/standards policy, non-synthetic
payload, authority strengthening, stale evidence, or any open P1/P2 keeps WP-004
blocked.

## Result

Pulse 01 is settled at the eight-role fixed point. Implementation may begin only
after the Review merges and only within its exact test/support authorization.
