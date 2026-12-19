#!/usr/bin/env bash
set -euo pipefail

root="$(git rev-parse --show-toplevel)"
name="$1"
case "$name" in
    route) revision=392c3292d5b04941e743ba0ce4aa9d3d52ff55f0 ;;
    gauge) revision=14bcc81d86e9ad8a3b6c88a7a4f68aba209d779a ;;
    packet) revision=d17505d002e1646567cbe5995071a3eeecbd11eb ;;
    pylon) revision=f83de813377643051de572d5239153baa0001dc2 ;;
    zones) revision=2dd54aae84a2d67f4526380367d06b59ba1ad3d3 ;;
    turf) revision=e7ef4215a167037c9f896fcc67a35597c1743636 ;;
    *) echo "Unknown NETWORK transport or utility workbench: $name" >&2; exit 1 ;;
esac

source_dir="${RUNNER_TEMP:?}/network-$name-source"
tree="$(git -C "$root" rev-parse "HEAD:projects/$name")"
original_tree="$(git -C "$root" rev-parse "$revision^{tree}")"
owner_revision="$(git -C "$root" rev-parse HEAD)"
if [[ "$tree" != "$original_tree" ]]; then
    case "$name" in
        zones) expected=$'M\t.roles/parliament/boundary-data-steward.md\nM\t.roles/parliament/civil-time-policy-reviewer.md\nM\t.roles/parliament/graph-optimization-reviewer.md\nM\t.roles/parliament/public-map-editor.md\nM\t.roles/parliament/solar-time-methodologist.md\nM\tCargo.lock\nM\tCargo.toml\nM\tcrates/zones-cli/Cargo.toml\nM\tcrates/zones-core/Cargo.toml\nM\tcrates/zones-web/Cargo.toml\nA\ttests/browser/launcher-readiness.spec.js\nM\tweb/app.js\nM\tweb/index.html' ;;
        route) expected=$'M\t.roles/panel-reviewer/R-T1.md\nM\t.roles/panel-reviewer/R-T10.md\nM\t.roles/panel-reviewer/R-T2.md\nM\t.roles/panel-reviewer/R-T3.md\nM\t.roles/panel-reviewer/R-T4.md\nM\t.roles/panel-reviewer/R-T5.md\nM\t.roles/panel-reviewer/R-T6.md\nM\t.roles/panel-reviewer/R-T7.md\nM\t.roles/panel-reviewer/R-T8.md\nM\t.roles/panel-reviewer/R-T9.md\nM\t.roles/stakeholders/environmental-community.md\nM\t.roles/stakeholders/freight-industry.md\nM\t.roles/stakeholders/intercity-traveler.md\nM\t.roles/stakeholders/local-official.md\nM\t.roles/stakeholders/long-haul-trucker.md\nM\t.roles/stakeholders/regional-shipper.md\nM\t.roles/stakeholders/rural-farmer.md\nM\t.roles/stakeholders/rural-resident.md\nM\t.roles/stakeholders/state-dot.md\nM\t.roles/stakeholders/transit-dependent.md\nM\tcrates/route-cli/Cargo.toml\nM\tcrates/route-web/Cargo.toml\nA\ttests/browser/launcher-readiness.spec.js\nM\tweb/app.js\nM\tweb/index.html' ;;
        gauge) expected=$'M\t.roles/stakeholders/commuter.md\nM\t.roles/stakeholders/host-freight-railroad.md\nM\t.roles/stakeholders/intercity-traveler.md\nM\t.roles/stakeholders/rural-feeder-rider.md\nM\t.roles/stakeholders/state-dot-rail.md\nM\tcrates/gauge-cli/Cargo.toml\nM\tcrates/gauge-web/Cargo.toml\nA\tdocs/vtrace/BICK_SCORING_BOUNDARY.md\nM\tdocs/vtrace/TRACE.md\nM\tdocs/vtrace/WORK_PACKAGES.md\nA\ttests/browser/launcher-readiness.spec.js\nM\tweb/app.js\nM\tweb/index.html' ;;
        pylon) expected=$'M\t.roles/stakeholders/frontline-community.md\nM\t.roles/stakeholders/grid-operator.md\nM\t.roles/stakeholders/large-load.md\nM\t.roles/stakeholders/residential-ratepayer.md\nM\t.roles/stakeholders/rural-coop.md\nM\tcrates/pylon-cli/Cargo.toml\nM\tcrates/pylon-web/Cargo.toml\nM\tdocs/vtrace/TRACE.md\nM\tdocs/vtrace/WORK_PACKAGES.md\nA\ttests/browser/launcher-readiness.spec.js\nM\tweb/app.js\nM\tweb/index.html' ;;
        turf) expected=$'M\t.roles/editorial/readme-product-editor.md\nM\t.roles/editorial/report-contract-editor.md\nM\t.roles/parliament/atlas-designer.md\nM\t.roles/parliament/catchment-modeler.md\nM\t.roles/parliament/kernel-boundary-engineer.md\nM\t.roles/parliament/market-geographer.md\nM\t.roles/parliament/retail-operator.md\nM\t.roles/parliament/scale-gate-steward.md\nM\t.roles/parliament/source-policy-auditor.md\nM\t.roles/parliament/source-status-steward.md\nM\t.roles/stakeholders/future-agent.md\nM\t.roles/stakeholders/market-analyst.md\nM\t.roles/stakeholders/real-estate-strategist.md\nM\tbrowser/market/Cargo.toml\nM\tbrowser/market/package-site.py\nA\tbrowser/market/tests/launcher-readiness.spec.js\nA\tbrowser/market/verify-native-foundation.py\nM\tbrowser/market/web/app.js\nM\tturf-cli/Cargo.toml\nM\tturf-core/Cargo.toml' ;;
        packet) expected=$'M\t.roles/stakeholders/anchor-institution.md\nM\t.roles/stakeholders/content-cloud-provider.md\nM\t.roles/stakeholders/rural-household.md\nM\t.roles/stakeholders/small-business.md\nM\t.roles/stakeholders/underserved-urban-household.md\nM\tCargo.lock\nM\tcrates/packet-cli/Cargo.toml\nM\tcrates/packet-corpus/Cargo.toml\nM\tcrates/packet-gap/Cargo.toml\nM\tcrates/packet-score/Cargo.toml\nM\tdocs/vtrace/TRACE.md\nM\tdocs/vtrace/WORK_PACKAGES.md\nA\ttests/browser/launcher-readiness.spec.js\nM\tweb/adapter/Cargo.lock\nM\tweb/adapter/Cargo.toml\nM\tweb/app.js' ;;
        *) echo "Unexpected source changes for $name" >&2; exit 1 ;;
    esac
    if [[ "$name" == pylon ]]; then
        expected+=$'\nM\tCargo.lock\nM\tCargo.toml\nM\tcrates/pylon-cli/src/main.rs\nA\tcrates/pylon-contract/Cargo.toml\nA\tcrates/pylon-contract/src/capacity.rs\nA\tcrates/pylon-contract/src/corpus.rs\nA\tcrates/pylon-contract/src/lib.rs\nA\tcrates/pylon-contract/src/scoring.rs\nA\tcrates/pylon-contract/src/tier.rs\nM\tcrates/pylon-corpus/Cargo.toml\nM\tcrates/pylon-corpus/src/lib.rs\nM\tcrates/pylon-gap/Cargo.toml\nM\tcrates/pylon-gap/src/lib.rs\nM\tcrates/pylon-network/Cargo.toml\nM\tcrates/pylon-network/src/lib.rs\nM\tcrates/pylon-score/Cargo.toml\nM\tcrates/pylon-score/src/lib.rs\nM\tcrates/pylon-tier/Cargo.toml\nM\tcrates/pylon-tier/src/lib.rs'
    fi
    if [[ "$name" == packet ]]; then
        expected+=$'\nM\tCargo.toml\nM\tcrates/packet-cli/src/main.rs\nA\tcrates/packet-contract/Cargo.toml\nA\tcrates/packet-contract/src/corpus.rs\nA\tcrates/packet-contract/src/lib.rs\nA\tcrates/packet-contract/src/scoring.rs\nA\tcrates/packet-contract/src/tier.rs\nM\tcrates/packet-corpus/src/lib.rs\nM\tcrates/packet-gap/src/lib.rs\nM\tcrates/packet-network/src/lib.rs\nM\tcrates/packet-score/src/lib.rs\nM\tcrates/packet-tier/src/lib.rs\nM\tcrates/packet-network/Cargo.toml\nM\tcrates/packet-tier/Cargo.toml\nM\tweb/adapter/src/lib.rs'
    fi
    if [[ "$name" == route ]]; then
        expected+=$'\nM\tCargo.lock\nM\tCargo.toml\nM\tcrates/route-cli/src/support/network/bundle_architecture_rows.rs\nA\tcrates/route-contract/Cargo.toml\nA\tcrates/route-contract/src/bundle.rs\nA\tcrates/route-contract/src/corridor.rs\nA\tcrates/route-contract/src/graph.rs\nA\tcrates/route-contract/src/lib.rs\nA\tcrates/route-contract/src/scoring.rs\nA\tcrates/route-contract/src/source.rs\nA\tcrates/route-contract/src/tier.rs\nM\tcrates/route-data/Cargo.toml\nM\tcrates/route-data/src/census.rs\nM\tcrates/route-data/src/hpms.rs\nM\tcrates/route-data/src/nbi.rs\nM\tcrates/route-data/src/nhs.rs\nM\tcrates/route-map/Cargo.toml\nM\tcrates/route-map/src/beck.rs\nM\tcrates/route-map/src/megamap.rs\nM\tcrates/route-map/src/renderer.rs\nM\tcrates/route-map/src/t3_zone.rs\nM\tcrates/route-network/Cargo.toml\nM\tcrates/route-network/src/aggregate.rs\nM\tcrates/route-network/src/build.rs\nM\tcrates/route-network/src/bundle.rs\nM\tcrates/route-network/src/centrality.rs\nM\tcrates/route-network/src/corridor.rs\nM\tcrates/route-network/src/coverage.rs\nM\tcrates/route-network/src/diamond.rs\nM\tcrates/route-network/src/flow.rs\nM\tcrates/route-network/src/graph.rs\nM\tcrates/route-network/src/join.rs\nM\tcrates/route-network/src/tier.rs\nM\tcrates/route-report/Cargo.toml\nM\tcrates/route-report/src/lib.rs\nM\tcrates/route-score/Cargo.toml\nM\tcrates/route-score/src/ledger.rs\nM\tcrates/route-score/src/score.rs\nM\tcrates/route-sim/Cargo.toml\nM\tcrates/route-sim/src/assignment.rs\nM\tcrates/route-sim/src/chaos.rs\nM\tcrates/route-sim/src/incident.rs\nM\tcrates/route-sim/src/metrics.rs\nM\tcrates/route-sim/src/scenario.rs\nM\tdata/bundle-architecture.csv\nM\tdocs/route-architecture.md\nM\tdata/browser-hpms-vintage-audit.json\nA\tdata/source-evidence/hpms-vintage/data-hpms-before-contract.rs.txt\nA\tdata/source-evidence/hpms-vintage/network-build-before-contract.rs.txt\nM\tdocs/hpms-vintage-audit.md'
    fi
    case "$name" in
        route|gauge|pylon|packet)
            expected="$(printf '%s\n%s\n' "$expected" $'A\tbick-roles.json' |
                LC_ALL=C sort -t $'\t' -k2,2)"
            ;;
    esac
    test "$(git -C "$root" diff --no-renames --name-status "$original_tree" "$tree")" = "$expected"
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

install_bindings() {
    local directory="$RUNNER_TEMP/$name-bindgen"
    mkdir -p "$directory"
    curl --fail --location --retry 2 --max-time 60 https://github.com/wasm-bindgen/wasm-bindgen/releases/download/0.2.127/wasm-bindgen-0.2.127-x86_64-unknown-linux-musl.tar.gz -o "$directory/bindgen.tar.gz"
    echo "61d4a7dc85acfa0d2354ccc0b8361928c7e52a746d17f28ebaa795ed3dc1614a  $directory/bindgen.tar.gz" | sha256sum --check
    tar -xzf "$directory/bindgen.tar.gz" -C "$directory" --strip-components=1
    export PATH="$directory:$PATH"
}

case "$name" in
    route)
        rustup show
        install_bindings
        npm ci --fetch-retries=1 --fetch-timeout=60000
        npx playwright install chromium
        cargo fmt -p route-kernel -p route-web -p route-sim -p route-score -p route-report --check
        cargo check --locked -p route-kernel -p route-web -p route-sim -p route-score -p route-report --all-targets
        cargo test --locked -p route-kernel -p route-web -p route-sim -p route-score -p route-report
        cargo clippy --locked -p route-kernel -p route-web --all-targets -- -D warnings
        cargo clippy --locked -p route-score -p route-report --all-targets --no-deps -- -D warnings
        cargo clippy --locked -p route-web --lib --features wasm --target wasm32-unknown-unknown -- -D warnings
        python tools/build_i80_flagship_packet.py --check
        python tools/build-pages.py
        npm run test:pages
        site=dist/ROUTE
        ;;
    gauge)
        python -m pip install --require-hashes --only-binary=:all: -r tools/requirements-timetable.txt
        rustup show
        install_bindings
        npm ci --fetch-retries=1 --fetch-timeout=60000
        npx playwright install chromium
        cargo fmt --all --check
        cargo test --locked --workspace
        cargo clippy --locked --workspace --all-targets -- -D warnings
        cargo clippy --locked -p gauge-web --lib --features wasm --target wasm32-unknown-unknown -- -D warnings
        python tools/build-pages.py
        npm run test:pages
        site=dist/GAUGE
        ;;
    packet)
        export RUSTUP_TOOLCHAIN=1.95.0
        rustup toolchain install 1.95.0 --profile minimal --component rustfmt --component clippy --target wasm32-unknown-unknown
        install_bindings
        npm ci --fetch-retries=1 --fetch-timeout=60000
        npx playwright install --with-deps chromium
        cargo fmt --all --check
        cargo test --locked --workspace
        pwsh -NoProfile -File tests/check-public-finding-boundary.ps1
        cargo run --locked -p packet-cli -- --help
        cargo doc --locked --workspace --no-deps
        cargo test --locked --manifest-path web/adapter/Cargo.toml --all-features
        cargo clippy --locked --workspace --all-targets -- -D warnings
        cargo fmt --manifest-path web/adapter/Cargo.toml --check
        cargo clippy --locked --manifest-path web/adapter/Cargo.toml --all-features --all-targets -- -D warnings
        cargo clippy --locked --manifest-path web/adapter/Cargo.toml --lib --features wasm --target wasm32-unknown-unknown -- -D warnings
        python -B tools/build-pages.py
        python -c "import json; assert not json.load(open('dist/PACKET/provenance.json'))['dirty']"
        npm run test:pages
        site=dist/PACKET
        ;;
    pylon)
        rustup show
        install_bindings
        npm ci --fetch-retries=1 --fetch-timeout=60000
        npx playwright install chromium
        cargo fmt --all --check
        cargo check --locked --workspace --all-targets
        cargo test --locked --workspace
        cargo clippy --locked --workspace --all-targets -- -D warnings
        cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
        cargo clippy --locked -p pylon-web --lib --features wasm --target wasm32-unknown-unknown -- -D warnings
        python tools/build-pages.py
        npm run test:pages
        site=dist/PYLON
        ;;
    zones)
        rustup show
        install_bindings
        npm ci --fetch-retries=1 --fetch-timeout=60000
        npx playwright install chromium
        cargo fmt --all --check
        cargo check --locked --workspace --all-targets
        cargo test --locked --workspace --all-targets
        cargo clippy --locked --workspace --all-targets -- -D warnings
        cargo clippy --locked -p zones-web --lib --features wasm --target wasm32-unknown-unknown -- -D warnings
        python tools/build-pages.py
        npm test
        site=dist/ZONES
        ;;
    turf)
        export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
        rustup toolchain install 1.95.0 --profile minimal --component clippy --component rustfmt --component rust-docs --target wasm32-unknown-unknown
        install_bindings
        python -B browser/market/verify-native-foundation.py
        cargo +1.95.0 fmt --all -- --check
        cargo +1.95.0 fmt --manifest-path browser/market/Cargo.toml -- --check
        cargo +1.95.0 clippy --workspace --locked --all-targets -- -D warnings
        cargo +1.95.0 test --workspace --all-targets --locked
        pwsh -NoProfile -File tools/check-pitfall-boundaries.ps1
        cargo +1.95.0 test --manifest-path browser/market/Cargo.toml --locked
        cargo +1.95.0 clippy --manifest-path browser/market/Cargo.toml --locked --all-targets -- -D warnings
        cargo +1.95.0 clippy --manifest-path browser/market/Cargo.toml --locked --target wasm32-unknown-unknown --lib -- -D warnings
        cargo +1.95.0 build --manifest-path browser/market/Cargo.toml --locked --release --target wasm32-unknown-unknown --lib
        cargo +1.95.0 build --manifest-path browser/market/Cargo.toml --locked --bin turf-market-workbench-cli
        (cd browser/market
            npm ci --ignore-scripts
            npx playwright install --with-deps chromium
        )
        python -B browser/market/build-prototype.py --bindgen "$(command -v wasm-bindgen)"
        TURF_NETWORK_OWNER_REVISION="$owner_revision" python -B browser/market/package-site.py
        python -B browser/market/verify-site.py target/turf-release/TURF/market --commit "$(git rev-parse HEAD)"
        (cd browser/market
            npm run test:pages
        )
        python -B browser/market/verify-source.py --bindgen "$(command -v wasm-bindgen)"
        site=target/turf-release/TURF
        ;;
esac

mkdir -p "$root/target/domain-pages/$name"
cp -a "$site/." "$root/target/domain-pages/$name/"
