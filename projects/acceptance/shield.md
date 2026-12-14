# SHIELD membership and acceptance

Open the [shared launcher](https://giodl73-repo.github.io/NETWORK/?portfolio=network&project=SHIELD)
or the [standalone workbench](https://giodl73-repo.github.io/NETWORK/workbenches/shield/).
The [project README](../shield/README.md) documents the frozen releases and
interpretation boundaries.

| Check | Fixture and observed outcome |
|---|---|
| Native source replay | From `projects/shield`, run `cargo run --locked -p shield-web --bin shield-browser -- fixtures/browser-national.json`. Exit 0 with 5,432 registered facilities in the frozen national denominator. |
| Native recovery | A missing fixture returned exit 2. Restoring the documented path returned exit 0. |
| Mobile primary task | The first downloadable national result signals readiness. The rurality view retains 72 unmatched facilities and an unestablished access measure. |
| Startup and input recovery | Force a WASM fetch failure, retry by keyboard, submit an unsupported jurisdiction, and reset. The launcher reports the startup error. The invalid query disables export and reset restores the original bytes. |

Reproduce with `cargo test --locked --workspace --all-targets`,
`python tools/build-pages.py`, `npm ci`, `npx playwright install chromium`,
and `npm test`. The [embedded test](../shield/tests/browser/launcher-readiness.spec.js)
covers the readiness protocol. The [published provenance](https://giodl73-repo.github.io/NETWORK/workbenches/shield/provenance.json)
identifies the staged source revision. Automated and AI-assisted review
on 2026-12-14 exercised the proposed launcher and client against the
published WASM.
