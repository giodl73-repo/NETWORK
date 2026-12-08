#!/usr/bin/env bash
set -euo pipefail

root="$(git rev-parse --show-toplevel)"
revision=fe8cb674cd51fc364f2c0cb2ec93b0457fb52e08
terrain="${RUNNER_TEMP:?}/terrain-source"
inputs="${RUNNER_TEMP}/terrain-inputs"
cargo_home="${RUNNER_TEMP}/terrain-cargo-home"
target="${RUNNER_TEMP}/terrain-target"
archive=wasm-bindgen-0.2.127-x86_64-unknown-linux-musl.tar.gz
bindgen="${RUNNER_TEMP}/terrain-bindgen"

tree="$(git -C "$root" rev-parse HEAD:projects/terrain)"
original_tree="$(git -C "$root" rev-parse "$revision^{tree}")"
if [[ "$tree" != "$original_tree" ]]; then
    network_revision="$(git -C "$root" rev-parse HEAD)"
    date="$(git -C "$root" show -s --format=%cI "$network_revision")"
    revision="$(printf 'TERRAIN source from NETWORK revision %s\n' "$network_revision" |
        GIT_AUTHOR_NAME='NETWORK Pages' GIT_COMMITTER_NAME='NETWORK Pages' \
        GIT_AUTHOR_EMAIL='network-pages@example.invalid' GIT_COMMITTER_EMAIL='network-pages@example.invalid' \
        GIT_AUTHOR_DATE="$date" GIT_COMMITTER_DATE="$date" \
        git -C "$root" commit-tree "$tree" -p "$revision")"
fi
test "$(git -C "$root" rev-parse "$revision^{tree}")" = "$tree"
git -C "$root" worktree add --detach "$terrain" "$revision"
cd "$terrain"

rustup show
gh release download 0.2.127 --repo wasm-bindgen/wasm-bindgen --pattern "$archive" --dir "$RUNNER_TEMP"
echo "61d4a7dc85acfa0d2354ccc0b8361928c7e52a746d17f28ebaa795ed3dc1614a  $RUNNER_TEMP/$archive" | sha256sum --check
mkdir -p "$bindgen"
tar --extract --gzip --file "$RUNNER_TEMP/$archive" --directory "$bindgen" --strip-components=1
export PATH="$bindgen:$PATH"

npm ci
npx playwright install --with-deps chromium
python -B -m unittest discover -s tools -p 'test_*custody.py' -v
python -B -m unittest discover -s tools -p 'test_rust_build.py' -v
sha="$(cut -d' ' -f1 cargo-inputs/inputs.sha256)"
python -I -S -B tools/input_custody.py --sha256 "$sha" --inputs "$inputs" --cargo-home "$cargo_home" --protect-target "$target"
export CARGO_HOME="$cargo_home" CARGO_TARGET_DIR="$target" CARGO_NET_OFFLINE=true
cargo fmt --check
cargo test --locked --workspace
cargo clippy --locked --no-deps -p terrain-web --all-targets --all-features -- -D warnings
python tools/build-pages.py --inputs "$inputs" --cargo-home "$cargo_home" --target "$target"
python tools/check-planner.py --site dist/TERRAIN --output "$RUNNER_TEMP/terrain-planner-parity"
npm test
python -I -S -B tools/input_custody.py --sha256 "$sha" --inputs "$inputs" --cargo-home "$cargo_home" --readback
python -B tools/check-source-replay.py --site dist/TERRAIN --output "$RUNNER_TEMP/terrain-source-replay" --browser

mkdir -p "$root/web/workbenches/terrain"
cp -a dist/TERRAIN/. "$root/web/workbenches/terrain/"
