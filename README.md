# NETWORK

What happens to a service when the network underneath it changes? NETWORK
brings that question to roads, rail, ports, aviation, communications,
electricity, water, and territory planning. Each project models its own domain.
The workbenches give you a place to explore a scenario and see the assumptions
behind the result.

<a href="https://giodl73-repo.github.io/NETWORK/workbenches/route/"><img src="projects/route/maps/beck-schematic.png" alt="ROUTE Continental Metro map showing Interstate freight corridors as colored subway-style lines with transfer hubs" width="880"></a>

*The Continental Metro from ROUTE draws selected U.S. Interstate freight
corridors as subway lines. Open the map to try the ROUTE workbench.*

## Start with a network you know

Follow a freight corridor in [ROUTE](https://giodl73-repo.github.io/NETWORK/workbenches/route/)
or look at passenger rail frequency in
[GAUGE](https://giodl73-repo.github.io/NETWORK/workbenches/gauge/).
[HARBOR](https://giodl73-repo.github.io/NETWORK/workbenches/harbor/) and
[TARMAC](https://giodl73-repo.github.io/NETWORK/workbenches/tarmac/) take the
transport questions to ports and aviation. For a different kind of connection,
open [PACKET](https://giodl73-repo.github.io/NETWORK/workbenches/packet/) for
communications or [PYLON](https://giodl73-repo.github.io/NETWORK/workbenches/pylon/)
for electricity. The [project catalog](projects/README.md) covers all the
projects, including BASIN, DRAIN, and TERRAIN.

The common thread is a scenario record. It gives the reader a way to see the
baseline, the proposed change, and its effect on capacity or access. That
record can also travel to TAXLANE when there is a fiscal question to ask.
NETWORK owns the service evidence, and TAXLANE decides how it enters the
budget analysis.

## Project contracts and sources

[Project integration](PROJECT_INTEGRATION.md) · [Review roles](.roles/ROLE.md) · [License and source rights](LICENSE.md)

Start with the [project requirements](contracts/project-requirements.md), [scenario receipt](contracts/scenario-receipt.md), [TAXLANE handoff](contracts/taxlane-handoff.md), and [review panel](.roles/ROLE.md). The [first wave](context/waves/2026-12-08-foundation/WAVE.md) records the pilot sequence.

The [project index](context/waves/2026-12-08-foundation/imports.md) links the eight imported workspaces and records their source revisions.

The [scenario workbenches](https://giodl73-repo.github.io/NETWORK/) provide one launcher for NETWORK and TAXLANE. Each entry runs its own Rust and WebAssembly workbench and links to its standalone page and source.

[Consolidated project catalog](projects/README.md)

## Licensing

Destination-owned software is MIT. Original destination content uses CC BY-NC 4.0. Imported projects and data retain their own terms. See the [scoped license notice](LICENSE.md).
