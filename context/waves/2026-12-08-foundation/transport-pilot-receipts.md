# Transport pilot receipts

ROUTE and GAUGE reproduced their pinned native scenarios using the imported fixtures and binaries built at the revisions in the [project index](imports.md). Run the commands from the corresponding project directory with Rust 1.95.0.

| Receipt v1 | Scenario and pinned input | Reproduction command | Modeled result |
| --- | --- | --- | --- |
| ROUTE / ny-la-relay | I-80 New York to Los Angeles, annual-average conditions, 10,000 seeded trips. Tracked input: `data/od-corridors.toml`. Compare solo driving and relay staffing on general-purpose lanes. | `cargo +1.95.0 run --locked -q -p route -- od ny-la --trips 10000 --seed 42` | Displayed commitment window of 87 hours solo and 58 hours with relays. Two command runs produced identical output. |
| GAUGE / california-zephyr-frequency | Chicago–Emeryville, one versus sixteen hypothetical round trips per day. The two tracked JSON fixtures pin corridor and comparison threshold. | `cargo +1.95.0 run --locked -q -p gauge-web --bin gauge-browser -- fixtures/browser-baseline.json`. Repeat with `fixtures/browser-single.json`. | Frequency score moved from 0.6 to 10.0 against a provisional bar of 7.0. Replays matched after stripping trailing whitespace. |

ROUTE needs current corridor observations and validated station availability before operational use. The displayed commitment windows come from the model. The scenario's station price is an input assumption.

GAUGE marks all twelve historical frequency inputs as needing a primary source. Verify dated service frequencies and operating days, then assess departure spacing, track capacity, reliability, reach, and equity before drawing a service conclusion.

Both outcomes are contextual under the [TAXLANE handoff](../../../contracts/taxlane-handoff.md). No fiscal effect is admitted. A fiscal request needs its own evidenced intervention costs, funding and timing basis, and separate TAXLANE review.
