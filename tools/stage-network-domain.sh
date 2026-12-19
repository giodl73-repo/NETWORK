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
tree="$(git -C "$root" rev-parse "HEAD:projects/$name")"
original_tree="$(git -C "$root" rev-parse "$revision^{tree}")"
if [[ "$tree" != "$original_tree" ]]; then
    # Accept only the reviewed governance files and domain launcher integrations.
    case "$name" in
        basin) expected=$'M\t.roles/stakeholders/agricultural-irrigator.md\nM\t.roles/stakeholders/downstream-user.md\nM\t.roles/stakeholders/household-ratepayer.md\nM\t.roles/stakeholders/municipal-utility.md\nM\t.roles/stakeholders/tribal-water-rights.md\nM\tCargo.lock\nM\tCargo.toml\nM\tcrates/basin-cli/Cargo.toml\nA\tcrates/basin-contract/Cargo.toml\nA\tcrates/basin-contract/src/lib.rs\nM\tcrates/basin-corpus/Cargo.toml\nM\tcrates/basin-corpus/src/lib.rs\nM\tcrates/basin-network/Cargo.toml\nM\tcrates/basin-network/src/lib.rs\nM\tcrates/basin-web/Cargo.toml' ;;
        drain) expected=$'M\t.roles/stakeholders/downstream-community.md\nM\t.roles/stakeholders/industrial-discharger.md\nM\t.roles/stakeholders/public-health-officer.md\nM\t.roles/stakeholders/ratepayer-household.md\nM\t.roles/stakeholders/utility-operator.md\nM\tCargo.lock\nM\tCargo.toml\nM\tcrates/drain-cli/Cargo.toml\nM\tcrates/drain-cli/src/main.rs\nA\tcrates/drain-contract/Cargo.toml\nA\tcrates/drain-contract/src/corpus.rs\nA\tcrates/drain-contract/src/lib.rs\nA\tcrates/drain-contract/src/scoring.rs\nM\tcrates/drain-corpus/Cargo.toml\nM\tcrates/drain-corpus/src/lib.rs\nM\tcrates/drain-gap/Cargo.toml\nM\tcrates/drain-gap/src/lib.rs\nM\tcrates/drain-network/Cargo.toml\nM\tcrates/drain-network/src/lib.rs\nM\tcrates/drain-score/Cargo.toml\nM\tcrates/drain-score/src/lib.rs\nM\tcrates/drain-tier/Cargo.toml\nM\tcrates/drain-tier/src/lib.rs\nM\tcrates/drain-web/Cargo.toml' ;;
        harbor) expected=$'M\t.roles/stakeholders/drayage-trucker.md\nM\t.roles/stakeholders/longshore-worker.md\nM\t.roles/stakeholders/ocean-carrier.md\nM\t.roles/stakeholders/port-adjacent-community.md\nM\t.roles/stakeholders/shipper-bco.md\nM\tCargo.lock\nM\tCargo.toml\nM\tcrates/harbor-cli/Cargo.toml\nA\tcrates/harbor-contract/Cargo.toml\nA\tcrates/harbor-contract/src/lib.rs\nM\tcrates/harbor-corpus/Cargo.toml\nM\tcrates/harbor-corpus/src/lib.rs\nM\tcrates/harbor-network/Cargo.toml\nM\tcrates/harbor-network/src/lib.rs\nM\tcrates/harbor-web/Cargo.toml' ;;
        shield) expected=$'M\t.roles/stakeholders/frontline-clinician.md\nM\t.roles/stakeholders/patient-household.md\nM\t.roles/stakeholders/payer-purchaser.md\nM\t.roles/stakeholders/public-health-agency.md\nM\t.roles/stakeholders/rural-underserved-community.md\nM\tCargo.lock\nM\tcrates/shield-cli/Cargo.toml\nM\tcrates/shield-corpus/Cargo.toml\nM\tcrates/shield-gap/Cargo.toml\nM\tcrates/shield-score/Cargo.toml\nM\tcrates/shield-web/Cargo.toml' ;;
        slate) expected=$'M\t.roles/stakeholders/frontline-educator.md\nM\t.roles/stakeholders/funder-taxpayer.md\nM\t.roles/stakeholders/rural-underserved-community.md\nM\t.roles/stakeholders/student-family.md\nM\t.roles/stakeholders/workforce-economy.md\nM\tCargo.lock\nM\tcrates/slate-cli/Cargo.toml\nM\tcrates/slate-corpus/Cargo.toml\nM\tcrates/slate-gap/Cargo.toml\nM\tcrates/slate-score/Cargo.toml\nM\tcrates/slate-web/Cargo.toml' ;;
        tarmac) expected=$'M\t.roles/stakeholders/airline.md\nM\t.roles/stakeholders/airport-authority.md\nM\t.roles/stakeholders/cargo-shipper.md\nM\t.roles/stakeholders/regional-traveler.md\nM\t.roles/stakeholders/small-community-resident.md\nM\tCargo.lock\nM\tcrates/tarmac-cli/Cargo.toml\nM\tcrates/tarmac-corpus/Cargo.toml\nM\tcrates/tarmac-gap/Cargo.toml\nM\tcrates/tarmac-score/Cargo.toml\nM\tcrates/tarmac-web/Cargo.toml' ;;
    esac
    expected+=$'\nM\tdocs/vtrace/TRACE.md\nM\tdocs/vtrace/WORK_PACKAGES.md'
    if [[ "$name" == basin ]]; then
        expected+=$'\nM\tcrates/basin-cli/src/main.rs\nA\tcrates/basin-contract/src/corpus.rs\nA\tcrates/basin-contract/src/capacity.rs\nA\tcrates/basin-contract/src/scoring.rs\nA\tcrates/basin-contract/src/tier.rs\nM\tcrates/basin-gap/Cargo.toml\nM\tcrates/basin-gap/src/lib.rs\nM\tcrates/basin-score/Cargo.toml\nM\tcrates/basin-score/src/lib.rs\nM\tcrates/basin-tier/Cargo.toml\nM\tcrates/basin-tier/src/lib.rs'
    fi
    if [[ "$name" == harbor ]]; then
        expected+=$'\nM\tcrates/harbor-cli/src/main.rs\nA\tcrates/harbor-contract/src/capacity.rs\nA\tcrates/harbor-contract/src/corpus.rs\nA\tcrates/harbor-contract/src/scoring.rs\nA\tcrates/harbor-contract/src/tier.rs\nM\tcrates/harbor-gap/Cargo.toml\nM\tcrates/harbor-gap/src/lib.rs\nM\tcrates/harbor-score/Cargo.toml\nM\tcrates/harbor-score/src/lib.rs\nM\tcrates/harbor-tier/Cargo.toml\nM\tcrates/harbor-tier/src/lib.rs\nM\tcrates/harbor-web/src/lib.rs'
    fi
    if [[ "$name" == slate ]]; then
        expected+=$'\nM\tCargo.toml\nM\tcrates/slate-cli/src/main.rs\nA\tcrates/slate-contract/Cargo.toml\nA\tcrates/slate-contract/src/corpus.rs\nA\tcrates/slate-contract/src/lib.rs\nA\tcrates/slate-contract/src/scoring.rs\nA\tcrates/slate-contract/src/tier.rs\nM\tcrates/slate-corpus/src/lib.rs\nM\tcrates/slate-gap/src/lib.rs\nM\tcrates/slate-network/src/lib.rs\nM\tcrates/slate-score/src/lib.rs\nM\tcrates/slate-tier/src/lib.rs\nM\tcrates/slate-network/Cargo.toml\nM\tcrates/slate-tier/Cargo.toml'
    fi
    if [[ "$name" == shield ]]; then
        expected+=$'\nM\tCargo.toml\nM\tcrates/shield-cli/src/main.rs\nA\tcrates/shield-contract/Cargo.toml\nA\tcrates/shield-contract/src/corpus.rs\nA\tcrates/shield-contract/src/lib.rs\nA\tcrates/shield-contract/src/scoring.rs\nA\tcrates/shield-contract/src/tier.rs\nM\tcrates/shield-corpus/src/lib.rs\nM\tcrates/shield-gap/src/lib.rs\nM\tcrates/shield-network/src/lib.rs\nM\tcrates/shield-score/src/lib.rs\nM\tcrates/shield-tier/src/lib.rs\nM\tcrates/shield-network/Cargo.toml\nM\tcrates/shield-tier/Cargo.toml'
    fi
    if [[ "$name" == tarmac ]]; then
        expected+=$'\nM\tCargo.toml\nM\tcrates/tarmac-cli/src/main.rs\nA\tcrates/tarmac-contract/Cargo.toml\nA\tcrates/tarmac-contract/src/corpus.rs\nA\tcrates/tarmac-contract/src/lib.rs\nA\tcrates/tarmac-contract/src/scoring.rs\nA\tcrates/tarmac-contract/src/tier.rs\nM\tcrates/tarmac-corpus/src/lib.rs\nM\tcrates/tarmac-gap/src/lib.rs\nM\tcrates/tarmac-network/src/lib.rs\nM\tcrates/tarmac-score/src/lib.rs\nM\tcrates/tarmac-tier/src/lib.rs\nM\tcrates/tarmac-network/Cargo.toml\nM\tcrates/tarmac-tier/Cargo.toml'
    fi
    if [[ "$name" == basin || "$name" == tarmac || "$name" == drain || "$name" == harbor || "$name" == slate || "$name" == shield ]]; then
        expected+=$'\nA\ttests/browser/launcher-readiness.spec.js\nM\tweb/app.js\nM\tweb/index.html'
    fi
    case "$name" in
        basin|harbor|shield|slate|tarmac)
            expected="$(printf '%s\n%s\n' "$expected" $'A\tbick-roles.json' |
                LC_ALL=C sort -t $'\t' -k2,2)"
            ;;
    esac
    test "$(git -C "$root" diff --no-renames --name-status "$original_tree" "$tree")" = "$expected"
    owner_revision="$(git -C "$root" rev-parse HEAD)"
    date="$(git -C "$root" show -s --format=%cI "$owner_revision")"
    revision="$(printf '%s source from NETWORK revision %s\n' "${name^^}" "$owner_revision" |
        GIT_AUTHOR_NAME='NETWORK Pages' GIT_COMMITTER_NAME='NETWORK Pages' \
        GIT_AUTHOR_EMAIL='network-pages@example.invalid' GIT_COMMITTER_EMAIL='network-pages@example.invalid' \
        GIT_AUTHOR_DATE="$date" GIT_COMMITTER_DATE="$date" \
        git -C "$root" commit-tree "$tree" -p "$revision")"
fi
test "$(git -C "$root" rev-parse "$revision^{tree}")" = "$tree"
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
