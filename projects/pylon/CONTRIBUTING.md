# Contributing

Keep PYLON scale-aware, evidence-labelled, and explicit about the difference between analysis and operational, regulatory, or individual decisions.

Useful public contributions include source inventories for transfer,
congestion, interconnection, resilience, and planning evidence. For first public
run scoping, start with [`docs/adoption/README.md`](docs/adoption/README.md).

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --locked
cargo run -p pylon-cli -- --help
```

Do not commit restricted datasets, credentials, local build state, personal records, or uncited public claims.
