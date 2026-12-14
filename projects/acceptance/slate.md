# SLATE membership and acceptance

Open the [shared launcher](https://giodl73-repo.github.io/NETWORK/?portfolio=network&project=SLATE)
or the [standalone workbench](https://giodl73-repo.github.io/NETWORK/workbenches/slate/).
The [project README](../slate/README.md) describes the NCES query and the synthetic handoff graph.

| Check | Fixture and observed outcome |
|---|---|
| Native source replay | From `projects/slate`, run `cargo run --locked -p slate-web --bin slate-browser -- fixtures/nces-query-us.json`. The command returned exit 0 and scoped the US total to the 50 states and DC. |
| Native failure and recovery | The command returned exit 2 with a missing fixture and exit 0 after restoring the documented path. |
| Mobile startup and primary task | The embedded Cedar comparison signals readiness when the export is available. The handoff-loss fixture disconnects the destination and leaves staffed instruction unassessed. |
| Mobile recovery | A failed WebAssembly fetch reaches the launcher. Keyboard retry restores the comparison. Invalid input disables the stale export, and reset restores the original JSON bytes. |

Run `cargo test --locked --workspace --all-targets`, `python tools/build-pages.py`,
`npm ci`, `npx playwright install chromium`, and `npm test` to reproduce.
The [embedded test](../slate/tests/browser/launcher-readiness.spec.js) exercises
the graph readiness signal. The [published provenance](https://giodl73-repo.github.io/NETWORK/workbenches/slate/provenance.json)
records the staged revision. Automated and AI-assisted review on 2026-12-14
used the published WASM with the candidate launcher and client. The NCES
query has independent source custody and native-to-WASM parity tests.
