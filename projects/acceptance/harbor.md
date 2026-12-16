# HARBOR membership and acceptance

Use the [shared launcher](https://giodl73-repo.github.io/NETWORK/?portfolio=network&project=HARBOR)
or the [standalone workbench](https://giodl73-repo.github.io/NETWORK/workbenches/harbor/).
The [project README](../harbor/README.md) describes the cargo and hypothetical distribution tasks.

| Requirement | Fixture and steps | Observed outcome |
|---|---|---|
| Cargo source replay | From `projects/harbor`, run `cargo run --locked -p harbor-web --bin harbor-browser -- cargo fixtures/cargo-all.json`. | Exit 0 with 12 monthly rows for the Port of Los Angeles in calendar year 2023. |
| CLI failure and recovery | Use `fixtures/missing-query.json`, then restore the documented cargo fixture. | Exit 2 for the missing file, then exit 0 with the named source result. |
| Workbench readiness and primary task | Open HARBOR at 390 CSS pixels and run the systemic pattern after the reset comparison. | The launcher signals ready when the baseline can be downloaded. The hypothetical distribution changes from concentrated tail to systemic pattern. |
| Failure and recovery | Force a WASM fetch failure, retry by keyboard, submit invalid JSON, and reset. | The launcher reports the startup error. Retry produces the baseline. Invalid input disables the stale export and reset restores the original bytes. |

Reproduce with `cargo test --locked --workspace --all-targets`,
`python tools/build-pages.py`, `npm ci`, `npx playwright install chromium`,
and `npm test`. The [embedded acceptance check](../harbor/tests/browser/launcher-readiness.spec.js)
exercises the launcher message. The [published provenance](https://giodl73-repo.github.io/NETWORK/workbenches/harbor/provenance.json)
identifies the staged revision.

Automated and AI-assisted review on 2026-12-14 used the published WASM
with the proposed launcher and workbench client. The readiness signal
covers the hypothetical score comparison. The cargo comparison has
independent source custody and native-to-WASM parity checks.

## Live acceptance replay

| Requirement | Fixture and steps | Expected outcome | Observed outcome and evidence |
|---|---|---|---|
| One useful task | Compare the included port scenario. | Current and baseline match on the hypothetical fixture. | The downloaded comparison marked the fixture hypothetical and its two results matched. |
| One failure and recovery | Submit an empty comparison object, then reset. | Reject the invalid comparison and clear stale results. | The workbench hid the results, disabled download, and restored the baseline bytes on reset. |

Tested revision: NETWORK `e0e6248cd4bf46ba3427c5d404fb68ebc0052d0a`, identified by the [runtime receipt](https://giodl73-repo.github.io/NETWORK/workbenches/harbor-runtime.json).
Reviewer and review date: Automated Playwright Chromium replay, December 16, 2026 UTC.
Decision and open evidence: The public fixture passed at 390 × 844 and 1280 × 900 CSS pixels. Forcing a WASM startup failure through the launcher disabled export. Keyboard retry restored the exact standalone download. The public entry page and WASM matched the receipt. Reproduce with TRACKER's `scripts/check-workbench-ux.cjs`. This replay covers the documented fixture. The project panel owns model validation and downstream use.
