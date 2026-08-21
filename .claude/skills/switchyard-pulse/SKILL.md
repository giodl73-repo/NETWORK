---
name: switchyard-pulse
description: Execute one SWITCHYARD wave pulse with scoped changes and validation.
allowed-tools: [Read, Write, Glob, Grep, Bash]
---

# SWITCHYARD Pulse

1. Read `AGENTS.md`, `context/waves/PHASES.md`, the active wave, and pulse.
2. Advance only the named VTRACE deliverable or accepted work package.
3. Run the required `.roles` review and close or defer findings explicitly.
4. Keep shared kernels free of rail, aviation, or other consumer policy.
5. Run the pulse validation commands and `git diff --check`.
6. Stop when the pulse gate is settled or a blocker is found.
