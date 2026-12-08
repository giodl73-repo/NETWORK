#!/usr/bin/env bash
set -euo pipefail

root="$(git rev-parse --show-toplevel)"
name="$1"
fixture=browser-reset
case "$name" in
    harbor) revision=a88f2ada6044a27801165d2479f4df56587dded4 ;;
    tarmac) revision=a8d8b32d2149ff030e862009522e31d1ed98cab8 ;;
    basin) revision=9ff1ecfa1758a97238abd2d5578ecb8a0e6c1571 ;;
    drain) revision=abd7c2afcafbf70f50dbf88e360593aef0658bc9 ;;
    shield) revision=3ce8f1137cd9c802f82f5b542713cb2b6aaf70d2; fixture=browser-national ;;
    slate) revision=17b1aaed84947a03f5cd9ea811c82cfcd9a4c9c4 ;;
    *) echo "Unknown NETWORK workbench: $name" >&2; exit 1 ;;
esac
source_dir="${RUNNER_TEMP:?}/network-$name-source"
test "$(git -C "$root" rev-parse "HEAD:projects/$name")" = "$(git -C "$root" rev-parse "$revision^{tree}")"
git -C "$root" worktree add --detach "$source_dir" "$revision"
cd "$source_dir"
export CARGO_TARGET_DIR="$RUNNER_TEMP/$name-target"

rustup show
if [[ "$name" == drain ]]; then
    python -m pip install --only-binary=:all: --require-hashes -r tools/requirements-source.txt
fi
cargo fmt --all --check
cargo check --locked --workspace --all-targets
cargo test --locked --workspace --all-targets
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo run --locked --quiet -p "$name-web" --bin "$name-browser" -- "fixtures/$fixture.json"
cargo clippy --locked -p "$name-web" --lib --target wasm32-unknown-unknown -- -D warnings
python tools/build-pages.py
npm ci --fetch-retries=1 --fetch-timeout=60000
npx playwright install chromium
npm test

mkdir -p "$root/target/domain-pages/$name"
cp -a "dist/${name^^}/." "$root/target/domain-pages/$name/"
