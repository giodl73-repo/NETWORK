# Capacity arithmetic sandbox

Live: https://giodl73-repo.github.io/PYLON/ . Accepted WP-007 uses native pylon-network::Grid in pylon-web, compiled to WASM in a worker. This is a synthetic teaching model; it does not promote the first cited grid finding or satisfy PYL-PF-05 downstream acceptance.

Three synthetic incident ratings default to3100/1000/1000 MW, demand2500 MW, multiplier100%. The 3100 is only a historical scale reference from the BPA PDCI 2014 upgrade-project context, preserved in data/browser-reference.v1.json. It is not a current PDCI rating or topology. Sum minus largest branch is a rating arithmetic proxy, not N-1 conformance or feasible load service. Baseline remains fixed. Uniform multiplier applies to all branch ratings only and is not a weather model.

Scenario JSON has branches_mw (three finite values0–5000), demand_mw (0–10000), multiplier_percent(0–100), no unknown fields;4KB maximum. The scenario URL parameter, JSON export and native API reproduce the same inputs, baseline, results and source/held-claim metadata. Browser query parsing uses slider-step-aligned values. Zero omits a branch. Signed rating margins are not actual shedding. Source and WASM downloads and the split-license notice are exposed.

Build from this repository alone:

```powershell
cargo fmt --all --check
cargo test --locked --workspace
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo run -p pylon-cli -- --help
pwsh -File tests/check-first-public-run-boundary.ps1
cargo install wasm-bindgen-cli --version 0.2.127 --locked
python tools/build-pages.py
npm ci
npx playwright install chromium
npm run test:pages
```

Rust1.95.0 and wasm-bindgen0.2.127 pinned. Browser tests exercise actual WASM on port8774. Build output is dist/PYLON with a5MB budget. Pages deploys only from master after build/browser gates; PRs validate without deployment. No research corpus, dimensions, tiers or public-run admission state is modified.
