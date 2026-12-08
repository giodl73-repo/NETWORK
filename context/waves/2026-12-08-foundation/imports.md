# NETWORK project imports

Each project keeps its workspace, license where supplied, and original history. The imported project tree was checked against the pinned source commit.

| Project | Source commit | Source visibility | Original Pages |
| --- | --- | --- | --- |
| [ROUTE](../../../projects/route/README.md) | 392c3292d5b04941e743ba0ce4aa9d3d52ff55f0 | public | [Pages](https://giodl73-repo.github.io/ROUTE/) |
| [GAUGE](../../../projects/gauge/README.md) | 14bcc81d86e9ad8a3b6c88a7a4f68aba209d779a | public | [Pages](https://giodl73-repo.github.io/GAUGE/) |
| [HARBOR](../../../projects/harbor/README.md) | a88f2ada6044a27801165d2479f4df56587dded4 | public | [Pages](https://giodl73-repo.github.io/HARBOR/) |
| [TARMAC](../../../projects/tarmac/README.md) | a8d8b32d2149ff030e862009522e31d1ed98cab8 | public | [Pages](https://giodl73-repo.github.io/TARMAC/) |
| [PACKET](../../../projects/packet/README.md) | d17505d002e1646567cbe5995071a3eeecbd11eb | public | [Pages](https://giodl73-repo.github.io/PACKET/) |
| [PYLON](../../../projects/pylon/README.md) | f83de813377643051de572d5239153baa0001dc2 | private | [Pages](https://giodl73-repo.github.io/PYLON/) |
| [BASIN](../../../projects/basin/README.md) | 9ff1ecfa1758a97238abd2d5578ecb8a0e6c1571 | private | [Pages](https://giodl73-repo.github.io/BASIN/) |
| [DRAIN](../../../projects/drain/README.md) | abd7c2afcafbf70f50dbf88e360593aef0658bc9 | private | [Pages](https://giodl73-repo.github.io/DRAIN/) |

Before archival, verify the hosted Git refs against the pins, run each original validation path, and verify the corresponding browser build and public routes. Review release artifacts and source access separately from the browser deployment.

## Hosted cutover

NETWORK contains the verified source commits for all eight projects and 14 tags under `migration/<project>/pr-<number>` preserving the open pull request heads at cutover. The original repositories are archived with their history, branches, and discussion records. Each original Pages URL returned HTTP 200 after archival.

All eight Rust workspaces passed `cargo +1.95.0 test --locked --workspace` in a fresh NETWORK checkout. The public [shared launcher](https://giodl73-repo.github.io/NETWORK/) loaded the existing workbenches and their WASM binaries. Standalone URLs, project-specific scenarios, worker code, and evidence output stay with each workbench.

The original workflows and browser tests are retained under each project. Future releases use the project workflow and verify the new runtime route, source access, and scenario links before changing the launcher target.
