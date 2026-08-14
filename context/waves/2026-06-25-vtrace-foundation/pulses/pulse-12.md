<<<<<<< HEAD
# Pulse 12: WORK_PACKAGES — runnable handoff for implementation automation
=======
# Pulse 12: WORK_PACKAGES — runnable handoff for CRAFT
>>>>>>> origin/preserve/windows-reinstall-20260814

## Goal

Author `docs/vtrace/WORK_PACKAGES.md`: six runnable, ordered work packages that an
<<<<<<< HEAD
implementing agent (implementation automation) can execute end-to-end, and drive to a `.roles` fixed
=======
implementing agent (CRAFT) can execute end-to-end, and drive to a `.roles` fixed
>>>>>>> origin/preserve/windows-reinstall-20260814
point.

## Changes

- Add `WORK_PACKAGES.md`: WP-001..006 (graph kernel → corpus → score → tier →
  gap → CLI), each with objective, parent IDs, product files, entry/exit criteria,
  verification commands, L0/L1/L2, boundary control, git execution, and stop
  condition. Orphan check complete; WP-001 marked `ready`.

## Role review

Systems engineering / V&V / scope-keeper / software-assurance / reliability →
pass. Each WP self-contained with concrete commands; product/process split
enforced; WP-001 pins the N-1 invariant test; WP-004 requires the contingency
basis on DIM-13. Fixed point; no change required.

## Validation

- `proof check .` ; `git diff --check`

## Status

<<<<<<< HEAD
Settled. Left side of the V complete. **WP-001 is ready for implementation automation to build.**
=======
Settled. Left side of the V complete. **WP-001 is ready for CRAFT to build.**
>>>>>>> origin/preserve/windows-reinstall-20260814
Next: a `pylon-implementation` wave begins with WP-001.
