# Foundation and transport pilots

## Acceptance records for deployed scenarios

At `e0e6248c`, all 13 live entry pages and their WASM bytes matched
the published runtime receipts and exact project trees. Twelve browser
replays at mobile and desktop widths verified keyboard startup recovery
and exact standalone downloads. TERRAIN retains its earlier acceptance
record. SWITCHYARD passed 52 locked tests on both Rust 1.85.0 and 1.95.0.
All three retained release-mode campaigns also passed on 1.85.0. The
updated records cleared 64 missing CHARTER items. All 14 membership checks pass.

| Pulse | Work | Status |
| --- | --- | --- |
| 01 | Establish cross-project requirements and review roles | [Foundation record](pulses/pulse-01.md) |
| 02 | Pin and reproduce a ROUTE scenario | [Receipt](transport-pilot-receipts.md) |
| 03 | Pin and reproduce a GAUGE scenario and compare receipts | [Receipt](transport-pilot-receipts.md) |
| 04 | Test a utility receipt and rehearse the TAXLANE handoff | Planned |

Record the source revision, commands, observed results, and gaps for each pilot. Keep archival decisions separate from the local import.

## Shared launcher navigation

The launcher uses adjacent native portfolio and project selectors. The project selector separates runnable workbenches from source-only projects. Existing portfolio/project URLs, standalone links, and browser Back retain their behavior.

Verified locally with Chromium at 320, 390, and 1440 CSS pixels. At 390 pixels, the CANON frame starts at 176 pixels instead of 394. Keyboard-focusable native controls, source-only action visibility, direct links, and Back passed.

## TERRAIN release ownership

NETWORK Pages builds TERRAIN from its original source revision `fe8cb674cd51fc364f2c0cb2ec93b0457fb52e08` after verifying that its tree matches the imported project. The original dependency-custody, Rust validation, browser workflow, and outside-Git source replay checks run before publication.

The old TERRAIN Pages URL and the new [NETWORK-owned workbench](https://giodl73-repo.github.io/NETWORK/workbenches/terrain/) both passed startup, keyboard input, links and a 22-feature GeoJSON export. The exported GeoJSON matched between URLs. Keep the original URL available for existing links.

Changes after the original TERRAIN intake are built as a standalone Git source
snapshot from the current NETWORK project tree. Its commit message records the
owning NETWORK revision. The stage checks the packaged tree against that revision.

The sample-loading regression holds the sample response while the user changes a
setting. The sample still loads into the editor, uses the newer setting, and
produces a current export. Manual CSV edits and stopped state retain precedence.

## Workbench release cutover

NETWORK owns the releases for HARBOR, TARMAC, BASIN, DRAIN, SHIELD, and SLATE.
GRAPH owns RCOUNT, RLINE, and RPLAN. Each active URL ran WASM and exported
example JSON matching its original deployment before the launcher switched.
The original URLs remain available for existing links.

Ten of the 37 original archived Pages routes now have active owner releases.
Twenty-seven still use their original routes.

ROUTE, GAUGE, PACKET, PYLON, ZONES, and TURF also passed their original
qualification and exported the same example results at the NETWORK-owned URLs.
ZONES retained its pinned dependency revisions through GRAPH. ANNALS now
publishes LUCIA, and LATTICE publishes WITNESS. Both replacement routes
produced the original workbench report for the public example.

The launcher points all 18 verified replacements at active owners.
Nineteen of the original 37 archived Pages routes still use their old URLs.

RULEYARD now publishes CERES, HUNT, PARLOR, and TIGRIS. CHARTER publishes
VTRACE, SCENARIUM, RUNE, and LEXICON. Each replacement matched the
original workbench's sample download in a live browser.

After this cutover, 26 of the 37 workbenches have active owner routes.
The remaining 11 are the five MDVIEW and six TAXLANE workbenches.

MDVIEW now publishes PROOF, MDCROP, MDPATH, MDPORT, and SLICE. All five
produced matching live WASM downloads at the original and active routes.
The launcher now has 31 active replacements. Six fiscal routes remain.

The [workflow guide](https://giodl73-repo.github.io/NETWORK/journeys.html)
shows the LATTICE algebra result attachment in WITNESS. A live export
survived replay steps four and five with the original report and frame
unchanged inside the combined download.

TAXLANE now publishes ANCHOR, LIFELINE, COVENANT, BASTION, ENVOY, and TRIBUNAL.
Each new URL loaded WASM and produced the original sample download in a live
browser. The public paths for ANCHOR, LIFELINE, and BASTION exposed their
runtime manifests and returned 404 for the separate source packages and
receivers.

The launcher now points all 37 replaced routes at active repos. Original
URLs remain usable for existing links.

## SWITCHYARD work-package audit correction

On base `8dcb665fdd938d68ff043790f36e302b20635426`, the Rust
`charter-repo check . --json` found 70 structural errors for SWITCHYARD.
Using the common VTRACE work-package headings and the existing shared
validation levels reduced that count to four. All 11 original package
rows retain their entry, exit, and status text. Three findings refer to
IDs already represented by a range in the trace. The review lane record
is a separate deliverable.

In the isolated checkout, Rust 1.95.0 passed formatting, locked build
checks, Clippy, standard tests, doctest invocation, and locked package
verification. The standard test run passed 52 tests with three retained
extended campaigns ignored. Rust 1.85.0 installation failed during
extraction, so the minimum-version lane remains unverified here.

On base `37bb5cf5bfc88b20d113eb6529199ee215666f51`, the follow-up lists
the four existing specification IDs explicitly in the trace and links the
retained eight-role WP-004 entry decision in the review table.
`charter-repo check . --json` reports zero SWITCHYARD structural errors
and 118 for NETWORK overall. Rust 1.95.0 formatting, locked check,
Clippy, standard tests, doctest invocation, and package verification
passed. Three extended campaigns were ignored by the standard suite.

## NETWORK work-package and trace audit corrections

On base a17b1b620e956da98b95c0887c104689ef82f343, the Rust CHARTER check reported 118 structural errors
across BASIN, DRAIN, GAUGE, HARBOR, PACKET, PYLON, SHIELD, SLATE, and TARMAC.
The package tables now expose the documented entry dependencies and refer
to each package's detailed exit criteria. Traces list existing specification
IDs explicitly and PYLON points SPEC-017 to the accepted WP-008 contract.
The same check reports zero structural errors. Advisory and missing-record
findings remain visible.

Locked Rust 1.95.0 workspace tests passed for all nine affected projects.

## Catalog membership validation

On base 2479febff67661dd137dad521b90ccb7ced84bc6, the Rust CHARTER CLI passed structural membership
for all 14 projects. The host-owned acceptance records
name the representative task and its expected recovery outcome.
The new records retain runtime replay as pending.

## Hosted membership check and GUIDE registration

On base a39f14b27b6168334b8973a26fc1a6d006a073ab, the launcher catalog workflow gained a membership check
using CHARTER revision a6d019694d8c7fced17c5fe73ae93d9f1f36cf58 and locked
Cargo dependencies. The equivalent local command passed all 14 NETWORK
members. The existing catalog audit exposed the absent GUIDE launcher
entry. Adding its source quickstart brought the launcher back into sync
with all 11 host catalogs. Workflow YAML, JavaScript syntax, and
whitespace checks passed locally.

## MDKIT launcher cutover

The launcher now points the five document-tool entries to MDKIT source and
workbenches. It displays MDKIT and retains the existing `mdview` portfolio
key and journey anchor for saved links.

The launcher deployment on 2f49ee9b23deff8f2610f5e8cacab64ffeef2277 exposed stale source-tree checks
after the project VTRACE corrections. Pages staging now binds the exact
current tree to its pinned source parent when the only difference is the
reviewed modification of TRACE.md and WORK_PACKAGES.md. The existing
ZONES dependency-owner exception retains its exact two-file boundary.
Bash syntax and source-tree preflight passed for all twelve staged
domain, transport, and utility sources.

## CHARTER workbench acceptance pilot

On NETWORK base `0b3a700c`, the
[workbench acceptance requirements](../../../contracts/project-requirements.md#workbench-acceptance)
now apply CHARTER's contract to NETWORK releases. The
[TERRAIN record](../../../projects/acceptance/terrain.md) records the locked CLI
audit, failure and recovery, and a public mobile browser run against the
same TERRAIN source tree as the deployed release. The launcher signaled
readiness and the recovered browser export matched the original bytes.

## BASIN launcher readiness

The [BASIN acceptance record](../../../projects/acceptance/basin.md)
documents the native annual replay and the synthetic Cedar graph workflow.
The launcher reports readiness after the graph's reset comparison is
rendered and downloadable. The graph supports keyboard retry after a fatal
engine failure. Invalid graph input clears the previous export, and reset
recovers the original bytes. The Pages build stages the exact reviewed
BASIN source tree against its pinned original parent.

## TARMAC launcher readiness

The [TARMAC acceptance record](../../../projects/acceptance/tarmac.md)
records the frozen BTS query replay and the synthetic Cedar graph workflow.
The graph reports readiness after rendering a downloadable comparison.
The launcher surfaces fatal engine errors and the graph offers keyboard
retry. The community-route outage removes the synthetic path to the hub.
Invalid graph JSON clears the export and reset restores the original bytes.
Pages stages the reviewed TARMAC tree against its pinned source parent.

## DRAIN launcher readiness

The [DRAIN acceptance record](../../../projects/acceptance/drain.md)
covers the retained survey query and the synthetic Cedar graph.
The graph reports launcher readiness after rendering an exportable
comparison and supports keyboard retry after fatal errors. The fixture
loses its path to the outfall after the outfall-link outage. Invalid
graph input clears the previous export, and reset recovers its bytes.
Pages stages the reviewed DRAIN source tree against the pinned parent.

## HARBOR launcher readiness

The [HARBOR acceptance record](../../../projects/acceptance/harbor.md)
records the cargo fixture replay and hypothetical distribution comparison.
The latter reports readiness when the comparison renders and can be
downloaded. The launcher surfaces startup errors and the comparison
supports keyboard retry. Invalid input disables export, and reset restores
the original bytes. Pages stages the reviewed tree against its pinned parent.

## SLATE launcher readiness

The [SLATE acceptance record](../../../projects/acceptance/slate.md)
records the national NCES replay and synthetic Cedar handoff workflow.
The first downloadable graph comparison signals readiness. A fatal
engine failure reaches the launcher and can be retried by keyboard.
The handoff-loss fixture disconnects the destination. Invalid input
blocks stale downloads and reset restores the original JSON bytes.

## SHIELD launcher readiness

The [SHIELD acceptance record](../../../projects/acceptance/shield.md)
records native source replay and the workbench recovery check.
The frozen aggregate explorer signals readiness after rendering the
downloadable national query. A fatal engine failure propagates to the
launcher and can be retried by keyboard. Unsupported queries clear the
previous export, and reset recovers the original bytes.

## GAUGE launcher readiness

The [GAUGE acceptance record](../../../projects/acceptance/gauge.md)
covers the hypothetical frequency explorer. The first downloadable
scenario reports readiness, and engine startup failures can be retried
by keyboard. The keyboard frequency change and byte-identical reset
use the established twelve-corridor fixture.

## ROUTE launcher readiness

The [ROUTE acceptance record](../../../projects/acceptance/route.md)
covers the synthetic freight explorer. The first downloadable
comparison reports readiness. Fatal engine failures surface in the
launcher and support keyboard retry. An invalid travel target disables
the export, and reset restores the original comparison bytes.

## ZONES launcher readiness

The [ZONES acceptance record](../../../projects/acceptance/zones.md)
covers the synthetic clock comparison. The evaluator reports readiness
once the first result is downloadable and supports keyboard retry after
a fatal startup failure. The reassignment and reset checks verify the
connectivity change and reproduce the original comparison bytes.

## PYLON launcher readiness

The [PYLON acceptance record](../../../projects/acceptance/pylon.md)
covers the synthetic capacity comparison. It reports readiness after
rendering the first downloadable result and supports keyboard retry
after a fatal engine error. The preset and reset checks exercise the
established synthetic scenario and confirm byte-identical recovery.

## PACKET launcher readiness

The [PACKET acceptance record](../../../projects/acceptance/packet.md)
covers the built-in synthetic corpus. The inspector reports readiness
after rendering the first downloadable report. Fatal engine errors reach
the launcher and can be retried using the existing keyboard control.
Malformed corpus input clears stale results and produces a diagnostic.
Restoring the example recovers the first report byte for byte.

## TURF launcher readiness

The [TURF acceptance record](../../../projects/acceptance/turf.md)
documents the direct market workbench route and the authored synthetic
CSV inspection. In the launcher, the first exportable report signals readiness.
Startup failure and keyboard restart exercise the engine recovery path.
An invalid CSV produces a current diagnostic, and the example recovers
the original report bytes. The exact software archive is staged against
the pinned TURF parent and links to the merged NETWORK source.

## DRAIN and PYLON deployed recovery

The [DRAIN](../../../projects/acceptance/drain.md) and
[PYLON](../../../projects/acceptance/pylon.md) records bind the live
mobile keyboard and exact-export recovery checks to the staged commits
for the current NETWORK project trees.

## Launcher readiness registration check

At base `5ccf738e`, the catalog workflow now validates the optional
`engineStatus` field in every launcher entry, including standalone entries.
The flag must be boolean and an opt-in must have an HTTPS workbench URL.
The existing checker matched all 11 host catalogs. Four fixture cases
confirmed rejection of a string flag, missing URL and malformed HTTPS URL,
and acceptance of a disabled flag on a source-only entry.

## ROUTE and GAUGE review role metadata

Against `7214535e`, twenty ROUTE and five GAUGE role cards now carry
the tiers used by their review panels and directories. CHARTER cleared
all findings for both projects. All fourteen NETWORK catalog entries
passed. The transport release guard lists the exact changed role paths
so both workbenches can stage source from the reviewed trees.

## Stakeholder tier metadata

Against `44614ea4`, forty role cards across BASIN, DRAIN, HARBOR,
PACKET, PYLON, SHIELD, SLATE, and TARMAC now use the tier shown by
their stakeholder directory. The release staging guards list these
exact role paths. CHARTER cleared all findings for these eight
projects. All fourteen entries passed the catalog check.

## TERRAIN, TURF, and ZONES review role metadata

Against `bc52bda8`, twenty-nine role cards received names from their
headings and slugs and tiers from their existing paths. CHARTER reports
zero findings across all fourteen projects. The TURF and ZONES staging
guards list the exact modified role paths. TERRAIN continues to stage
and verify its complete project tree.

## Launcher build guide validation

At base `f65a1d38`, the catalog check now verifies explicit build
guide URLs alongside quickstart targets and release receipts. It
accepts GitHub files and guides hosted on the workbench HTTPS origin.
All 28 registered guide links passed. A negative replay returned HTTP
404 for the SCENARIUM guide and received the expected catalog error.


## BICK roles for TERRAIN, TURF, ZONES and SWITCHYARD

On NETWORK base b700b27, declare the model implementations and CLI and
browser entry points. Local BICK enforcement passed for all five Cargo
workspaces, including the separate TURF browser adapter. Its request
type stays with its browser adapter. SWITCHYARD's request and probe
interfaces remain part of the current checker API.

Locked offline Rust tests passed for all five workspaces. SWITCHYARD ran
on installed Rust 1.95.0 because the toolchain drive lacked space to
install its pinned 1.85.0 locally. Verified all six transport staging
path lists against their archived imports, including the merged GAUGE
scoring bakeoff proposal. Hosted workbench validation remains pending.


## TURF native foundation after BICK declarations

NETWORK run 50203841331 stopped TURF at the archived native foundation
comparison. The staged source contains two reviewed Cargo role blocks.
Both packaging entry points now use the same verifier. It compares Git
trees against the archive pin and permits the exact appended role block
in each reviewed manifest.

The current TURF tree passed. Isolated Git index controls rejected a
different role and an edit to native Rust source. All six transport
staging path lists match. Hosted release qualification remains pending.

## BICK roles for NETWORK command and browser entry points

On NETWORK base 8db41450, declare 20 binary roles across the BASIN, DRAIN,
GAUGE, HARBOR, PACKET, PYLON, ROUTE, SHIELD, SLATE, and TARMAC projects.
Cargo metadata identifies each as a native or WASM entry point with no
production dependents in its own workspace. BICK reported no disallowed
normal dependencies to or from those packages. Implementation-to-
implementation findings remain for review.

Rust 1.95.0 locked offline all-target checks passed for all 20 packages
across 11 workspaces. The transport and domain staging path lists include
the reviewed manifest edits. Hosted Pages validation remains pending.

## BASIN and HARBOR capacity basis contracts

On NETWORK base 8db41450, BASIN moves HydroBasis and HARBOR moves
DemandBasis into their project contracts. The corpus and network crates
re-export the same types. Corpus loading now consumes the contract
directly, without a production dependency on graph implementation.

BICK confirmed the removed edges and the contract and implementation
roles. Both workspaces passed locked offline Rust 1.95.0 tests (94
tests total). All six domain staging lists matched.

## DRAIN unused graph dependencies

On NETWORK base 7b838b71, DRAIN removes unused drain-network
dependencies from the corpus, score, and gap packages. Tier retains its
graph dependency for conformance. BICK reports exactly three fewer
normal edges and three fewer disallowed dependencies.

The fresh worktree passed locked offline Rust 1.95.0 workspace tests
and strict all-target Clippy. The native browser reset response matched
the base byte for byte. The DRAIN staging list matches the archived
source delta. Hosted Pages validation remains pending.

## DRAIN tier conformance contract

On NETWORK base aa013c91, drain-contract owns the Score value and
the node-degree query used by tier conformance. drain-score re-exports
Score and drain-network implements the query through its existing
degree method. BICK confirms the tier crate depends on neither
implementation in production. Its graph fixtures retain a development
dependency. The corpus edge remains.

The fresh worktree passed 39 locked offline workspace tests and strict
all-target Clippy. Native browser reset output matched the base, and
the DRAIN archive staging list matched. Hosted Pages validation remains
pending.

## DRAIN tier shortfall record

On NETWORK base eca4050e, drain-contract owns the shared Tier,
TierSlaGap, and EvidenceLabel types. The original tier and corpus APIs
re-export those types. Gap analysis reads the shortfall record without
a dependency on the tier implementation. The corpus parser stays in
drain-corpus.

BICK confirms the removed gap-to-tier edge. The fresh worktree passed
40 locked offline workspace tests, including the new shortfall
selection test, and strict all-target Clippy. The native browser reset
response matched the baseline. The archive staging paths match.

## SHIELD, SLATE, and TARMAC unused graph dependencies

On NETWORK base e48e84f8, all three projects remove the unused graph
dependency from their corpus, score, and gap packages. BICK reports
three fewer normal edges and disallowed dependencies per project.

The fresh worktree passed locked offline workspace tests and strict
all-target Clippy for all three projects. Native browser responses
matched the baseline byte for byte for SHIELD national and the SLATE
and TARMAC reset fixtures. All three archive staging lists matched.
Hosted Pages validation remains pending.

## PACKET unused graph edges

At 74960148, the PACKET corpus, score, and gap packages declared
packet-network but had no Rust references to it. Remove those declarations
and refresh the root and standalone browser locks. Tier retains its
runtime graph dependency for capacity and path checks.

BICK reports 12 internal normal edges after the three removals. All 30
locked native workspace tests and eight locked browser adapter tests
passed on Windows with Rust 1.95.0.

## BICK workspace sweep

The BICK checker built from CHARTER 9d1a4af4 audited each immediate project
directory containing Cargo.toml in NETWORK 8726504e. The normal graph and
enforcement totals are per workspace.

| Project | Normal edges | Longest chain | Disallowed edges | Blocking dependencies | Missing roles |
| --- | ---: | ---: | ---: | ---: | ---: |
| BASIN | 14 | 6 | 7 | 0 | 3 |
| DRAIN | 15 | 5 | 4 | 4 | 0 |
| GAUGE | 14 | 5 | 7 | 0 | 5 |
| HARBOR | 16 | 6 | 7 | 0 | 3 |
| PACKET | 12 | 5 | 7 | 0 | 5 |
| PYLON | 12 | 5 | 7 | 0 | 5 |
| ROUTE | 16 | 5 | 9 | 0 | 7 |
| SHIELD | 14 | 5 | 7 | 0 | 6 |
| SLATE | 13 | 5 | 7 | 0 | 5 |
| SWITCHYARD | 0 | 1 | 0 | 0 | 0 |
| TARMAC | 13 | 5 | 7 | 0 | 5 |
| TERRAIN | 2 | 2 | 0 | 0 | 0 |
| TURF | 1 | 2 | 0 | 0 | 0 |
| ZONES | 2 | 2 | 0 | 0 | 0 |
| **Total** | **144** | | **69** | **4** | **44** |

DRAIN's blocking edges are score to corpus, tier to corpus, gap to corpus,
and gap to score. Review the corpus-shaped inputs and the score call in gap
before changing crate roles. BASIN, GAUGE, HARBOR, PACKET, PYLON, SHIELD, SLATE
and TARMAC all have a score-to-corpus edge, but their public call sites and
compatibility requirements need project-level review. GAUGE's consumer
inventory is in its scoring boundary work package. ROUTE's nine edges are a
separate graph and include map and report dependencies on network and score.

This sweep covers Cargo architecture. Runtime verification and project
work-package approvals are tracked by the owning projects.

### DRAIN analysis boundary work package proposal

Status is proposed for DRAIN role and owner review. Scope is the four blocking
DRAIN dependencies in the sweep. The workspace and fixture controls were
measured at 8726504e. No change to thresholds, evidence labels, scales, demand
basis, parser rules, or the public output schema is in scope.

| Dependency | Current reason | Candidate boundary |
| --- | --- | --- |
| score to corpus | The scoring trait receives a CorpusEntry, then reads one value from its scores map. | Take stored-score lookup as an input. Preserve zero for a missing value and the current clamping behavior. |
| tier to corpus | Tier reads the entry ID, declared tier, and first MGD quantity. Its result exposes DemandBasis. | Share the declared tier, observed quantity, and demand basis as contract data. Preserve the default tier, first-match behavior, and NodeDegree contract. |
| gap to corpus | Gap selects input rows by scale and uses their IDs in mean, tail, and tier-gap evidence. | Accept the stable ID and optional scale through a contract input. Preserve missing-scale and cross-scale semantics and the selected ID order. |
| gap to score | Gap constructs ProvisionalScorer internally, accepts Rubric, and exposes Dimension in the output. | Put stable score vocabulary in the contract and supply scoring through a caller-wired contract or pre-scored input. Keep the score implementation outside gap. |

Keep CorpusEntry parsing and validation with the corpus implementation. Verify
existing Rust imports, method calls, and serialized shapes before promoting a
candidate. A compatibility adapter that still requires an implementation crate
must be identified explicitly and counts as a remaining BICK dependency. Review
signature migrations with the owner before implementation.

Acceptance evidence includes a locked workspace test and strict Clippy run, a
default and cross-scale gap comparison with non-empty input, a tier shortfall
and network-degree comparison, and exact native and browser output comparisons.
The baseline passed 40 locked tests. The native browser adapter's
fixtures/browser-outage.json response parsed as JSON and hashed to
aec1dfda68e10f0ade1b7cd70135688aaf1ba13b91fd76049e25f29cb19d8fb1
as UTF-8 with LF and no terminal newline. Capture a dedicated non-empty gap
control before comparing candidates. The normal CLI gap command currently
passes an empty corpus, so its null result cannot verify scoring or selection.

## Declared implementation roles across NETWORK

On base c4939474, workspace discovery found 44 undeclared packages across
nine NETWORK projects. The graph and source review classified model,
corpus, scoring, tier, gap, report, and evidence adapters as implementations.
ROUTE's shared calculation kernel is a kit with no internal dependencies.
Sidecars retain the imported Cargo manifests and make these roles explicit.

| Workspace | Confirmed blocking dependencies |
| --- | ---: |
| BASIN | 7 |
| DRAIN | 4 |
| GAUGE | 7 |
| HARBOR | 7 |
| PACKET native | 7 |
| PYLON | 7 |
| ROUTE | 8 |
| SHIELD | 7 |
| SLATE | 7 |
| TARMAC | 7 |

Discovery reports no undeclared roles and 68 blocking production
dependencies across 16 workspaces. Before the sidecars, 44 missing-role
findings and four dependency findings blocked enforcement; the checker
already reported the other dependency findings from inferred roles.
The six previously passing workspaces still pass. The declarations expose
the exact edges the owning work packages need to address.

The changed source provenance allowlists admit the exact sidecar additions.
All twelve staged domain and transport source comparisons passed.

All nine changed native workspaces passed 846 locked offline Rust 1.95.0
tests. The HARBOR national gap JSON and browser-reset response matched
the parent byte for byte. Their SHA-256 values were
dd33fb5ba4e04bdfd3895ae18e42f6775100e0547611699094a6c996035001d6 and
644f749dda81c1bd5a8aba6a49ce8e940f613d14aca0294f260c6dce2ddbdc5d.
Hosted workbench verification is pending.

### BASIN score records at the analysis boundary

Input 55764ef2. This maintenance follows BASIN WP-003/004/005, including
IF-003 and the existing rules on provisional scores and scale. The score
record, dimensions, rubric and range error now live in the BASIN contract.
Scoring retains its existing imports through re-exports and still owns
corpus-based scoring. Tier and gap use the contract directly.

BICK at CHARTER 62d6a1d3 reports five BASIN dependency findings, down from
seven. NETWORK discovery reports 66 findings over 16 workspaces. Locked
offline BASIN workspace tests and strict native and WASM Clippy passed.
The regional gap fixture and browser-reset outputs matched the parent
revision. The Pages source comparison admits the exact changed BASIN paths.

### BASIN tier capacity contract

Input 8702dd2f. This maintenance covers BASIN WP-001 and WP-004 and
the redundant-capacity input to tier conformance. The shared contract
defines the capacity query and network error. The graph retains its
existing capacity calculation and public error import. Tier code uses
the query and keeps the concrete graph only as a test dependency.

All 47 locked BASIN tests passed, including tier conformance and the
original unknown-node error. Strict native and WASM Clippy and the
browser-reset smoke test passed. The locked normal dependency tree
excludes basin-network from basin-tier. BICK reports four BASIN findings
and 65 across 16 NETWORK workspaces. The Pages source comparison includes
the added capacity contract file.

### BASIN corpus contract

Input c4384d70. This change follows BASIN WP-002 through WP-006 and
IF-001. The contract owns the existing corpus records, decoding from
supplied Markdown, and checks for stable IDs, scale tags and evidence
labels. The CLI still owns filesystem reads. The original basin-corpus
imports remain available and retain their five compatibility tests.

All 47 locked offline BASIN tests and strict native and WASM Clippy
passed. The locked CLI dependency tree excludes basin-corpus. BICK
reports one BASIN dependency finding and 62 findings across 16 NETWORK
workspaces. The Pages source comparison includes the contract module
and CLI import change.

### BASIN stored tier-gap evidence

Input 775fcb1d. Under BASIN WP-004/005 and IF-004, the tier label, gap
record, errors, and projection of stored DIM-13 evidence are part of the
contract. The tier crate still calculates capacity-based conformance and
provides provisional SLA defaults. Its previous public tier and gap imports
still work. Gap analysis reads the shared evidence without a tier library
dependency.

All 47 locked BASIN tests and strict native and WASM Clippy passed. The
locked basin-gap dependency tree excludes basin-tier. BICK enforcement
passes for BASIN. NETWORK discovery reports 61 blocking findings across
nine of 16 workspaces and no discovery errors. The Pages source comparison
includes the tier evidence module.

### HARBOR contract boundaries

Input 15e3e50c. This maintenance covers HARBOR WP-001 through WP-006
and IF-001/003/004/005. The contract owns corpus records and text
decoding, scoring records, stored tier-gap evidence, and the incident
lane-capacity query. Live conformance still evaluates incident TEU and
uses the existing demand basis. Existing corpus, score, network error,
and tier imports are preserved. The CLI and workbench use the shared
records directly.

The 47 locked HARBOR tests, strict native and WASM Clippy, and Pages
source comparison passed. The national gap JSON and browser-reset JSON
matched the parent revision byte for byte. HARBOR passes BICK enforcement.
NETWORK discovery reports 54 findings across eight of 16 workspaces and
no discovery errors.

### DRAIN corpus and provisional scoring contracts

Input 6ca00f49. This maintenance preserves the existing DRAIN corpus and
scoring behavior under IF-001 and IF-003. Corpus records, Markdown
decoding and evidence holds now live in the contract. The scoring trait,
rubric and stored score projection share the same boundary. The scorer
and gap analyzer use the same zero fallback and clamping. Original
corpus and score imports remain available.

All 41 locked DRAIN tests and strict native and WASM Clippy passed,
including a gap regression that checks missing-score fallback and
clamping before aggregation. The browser-reset and national gap CLI
outputs matched the parent. DRAIN passes BICK enforcement. NETWORK
discovery reports 50 findings across seven of 16 workspaces, with no
discovery errors. The Pages source comparison includes the moved records
and CLI import change.

### PYLON contract boundaries

Input b9a89034. This maintenance follows PYLON WP-001 through WP-006
and IF-001/003/004/005. Corpus and scoring records, stored tier-gap
evidence, and the N-1 headroom interface now belong to pylon-contract.
The network owns the graph calculation, and the tier implementation
uses the existing MW and headroom basis. Original corpus, score, grid
error, and tier imports remain available.

All 37 locked PYLON tests, strict all-feature native and WASM Clippy,
and the Pages source comparison passed. Seed-corpus gap JSON matched
the parent byte for byte. PYLON passes BICK enforcement. NETWORK
discovery reports 43 findings across six of 16 workspaces with no
discovery errors.

### PACKET analysis and browser contracts

Input 14f81200. This maintenance preserves the existing native and
WP-WEB-001 evidence boundaries under IF-001/003/004. The contract owns
corpus records and decoding, the scoring interface and stored-score
fallback, tier shortfall records, and the node-degree query. The tier
implementation still selects provisional SLA thresholds and calculates
live conformance. Legacy corpus, score, and tier imports remain available.

All 30 native and eight browser-adapter tests, strict native and WASM
Clippy, and the Pages source comparison passed. The regional gap output,
all seven browser example requests, and their native adapter response
JSON matched the parent byte for byte. Both PACKET workspaces pass BICK
enforcement. NETWORK discovery reports 36 findings across five of 16
workspaces and no discovery errors.

### SLATE analysis contracts

Input 3f29bcab. This maintenance preserves SLATE's existing analysis
surfaces under IF-001/003/004/005. The contract owns corpus records and
decoding, provisional scoring records and lookup, recorded seat
shortfalls, and the school-degree query. The network still owns the
graph and the tier implementation still owns live conformance and
provisional seat thresholds. Existing corpus, scoring, and tier import
paths remain available.

All 41 locked tests, strict native and WASM Clippy, and the Pages
source comparison passed. The school-network browser fixture, frozen
NCES national query, and national gap CLI output matched the parent byte
for byte. SLATE passes BICK enforcement. NETWORK discovery reports 29
blocking findings across four of 16 workspaces and no discovery errors.

### SHIELD analysis contracts

Input 27146538. This maintenance preserves the existing SHIELD
analysis boundaries under IF-001/003/004/005. The contract owns corpus
records and decoding, scoring records and stored score interpretation,
recorded bed shortfalls, and the facility-degree query. Live graph and
tier calculations retain their existing owners. The CMS and HRSA
source fixtures and authority boundaries retain their existing behavior.

All 67 locked tests, strict native and WASM Clippy, and the Pages source
comparison passed. National browser, geography, capacity, and gap CLI
outputs matched the parent byte for byte. SHIELD passes BICK enforcement.
NETWORK reports 22 blockers across three of 16 workspaces with no
discovery errors.

### TARMAC analysis contracts

Input 989eb454. This maintenance preserves TARMAC analysis behavior under
IF-001/003/004/005. The shared contract owns corpus records and decoding,
provisional scoring, recorded operations shortfalls, and the airport-degree
query. The network owns the graph. Tier still computes live conformance on
the existing peak-demand basis and owns provisional operations thresholds.

All 42 locked tests, strict native and WASM Clippy, and the Pages source
comparison passed. Browser reset, route outage, historical BTS, and gap
CLI outputs matched the parent revision byte for byte. TARMAC passes BICK
enforcement. NETWORK discovery reports seven blockers in GAUGE and eight
in ROUTE across 16 audited workspaces, with no discovery errors.

### ROUTE analysis contracts

Input 3f936f14. The shared contract owns feed records, corridor and
bundle records, the highway topology and its queries, score records, and
route-tier and stop classifications. Feed readers retain file access and
ingestion. Graph construction and live network analysis stay in
route-network, with the CLI assembling the implementation crates. The
original import paths remain available through re-exports.

ROUTE passes BICK enforcement and the Pages source comparison. NETWORK
discovery reports seven blockers, all in GAUGE, across 16 audited
workspaces with no discovery errors.

All 487 locked native workspace tests passed. The CLI bundle architecture
gate emitted eight passing rows and reproduced the committed ledger.
The I-80 flagship packet check, scoped strict native Clippy, and strict
Clippy for the WASM browser library passed.

The hosted Pages build exposed two vintage-audit inputs that pointed to
live paths changed by this refactor. The audited HPMS reader and graph
builder now resolve to frozen copies of their original Git blobs. The
offline verifier passes against all nine original hashes and excerpts.

## Lexicon launcher handoff

Workspace and validation review (AI), 2026-12-31. Retain the existing
CHARTER launcher share key for Lexicon and point its source, inspector,
build guide, and receipt to the standalone public LEXICON repository.
All four destinations returned HTTP 200. At 390 CSS pixels, Chromium
loaded the declared-query example by keyboard and the Rust inspector
produced validated exports. The launcher keeps the existing share key so
bookmarks can open the same task after the handoff.

## TENSOR course handoff

AI-assisted workspace and browser review, 2027-01-01 UTC. Input NETWORK
`97054aadc0b1b1dd2f67b15220800e908cc3efaa` lacked a TENSOR row for the
RADIX catalog at `0e819cb4e4022169713de5ce76a2aba179b97bd1`.
Keep the earlier source and point the standalone link to the
[active course](https://giodl73-repo.github.io/TENSOR/) at TENSOR
`b2c097866cfc60cdfaceaca308399d35eed4dbd4`. The course owns its
browser files and download. No model or workbench was imported.

Use the local launcher with JavaScript MIME types for both .js and .mjs.
The first Windows preview served modules as plain text. With the MIME type
corrected, Edge at 390 and 1,250 px selected TENSOR using End from the RADIX
ROOT entry. Enter on Open standalone reached the course. Changing the prime
to 7 produced eight points. Guides led to the journey and back. SQUAREBIT
retained its original source-only controls and LEXICON its inspector URL.

`node tools/check-launcher-catalog.mjs` recognized TENSOR. It still reported
missing CHARTER entries for USAGE and SEARCH. Check those catalog entries
separately. `charter-repo check . --json` reported zero findings and
`git diff --check` passed. Verify the launcher route again after deployment.

### Catalog check for the course handoff

On NETWORK `4c2a3a4d9516e59727542e3f70fd63ad3d7c6b2f`, check the
two missing source entries against CHARTER
`fde6a330c0ea7bb57b070b1046087ed0fa24ed22`. This AI-assisted check
used the existing examples. In `projects/usage` run
`cargo run --locked -- examples/study.json`. The seed-42 fixture recovered
mobile-1 with no regressions. In `projects/search` run
`cargo run --locked -- examples/plan.json examples/results.json`. All three
ranked targets came first. The distinct and empty cases also passed.
These examples exercise the checkers and describe synthetic data.

Add the two source quickstarts. `node tools/check-launcher-catalog.mjs`
passed all 11 host catalogs, 90 quickstart targets, 28 build guides and 47
release receipts. The new TENSOR standalone URL passed its HTTPS check.
`charter-repo check . --json` returned zero findings. The RADIX host
comparison covered all six projects. `git diff --check` passed. Hosted
launcher readback remains open until the new catalog is deployed.
