# Source registry

`epa-cwns-2022-summary-2026-10-24`: U.S. Environmental Protection Agency,
[2022 Clean Watersheds Needs Survey summary](https://www.epa.gov/system/files/documents/2024-05/2022-cwns-summary.pdf),
publication 832F24005. Page 1: national reported total, assessment date, price
basis and planning horizon. Page 2: four national category amounts and rounded
shares, reporting limitations and funding-request interpretation.
[Original custody](cwns/custody.json) retains capture time, byte length and SHA-256.

Amounts are published to $0.1 billion in January 2022 dollars, assessed as of
January 1, 2022 with a 20-year planning horizon. They are reported capital needs,
not annual expenditure, a requested new federal appropriation, a construction
forecast, savings, benefit-cost or delivered treatment/overflow control. Tribal
wastewater needs are excluded and surveyed separately. EPA says the reported
total likely understates nationwide need; participation is not completeness.
Some projects may already be included in local funding plans.

`python tools/cwns_source.py` verifies the original PDF and deterministic
extraction of the four category amounts/shares, total and selected source
statements. `--write` regenerates normalized JSON. Both original pages were
rendered and visually checked against the extracted fields. Install the pinned,
hash-checked build-only parser with
`python -m pip install --only-binary=:all: --require-hashes -r tools/requirements-source.txt`.
The verifier uses pypdf 6.11.0 (BSD-3-Clause, https://github.com/py-pdf/pypdf);
the parser is not shipped in the WASM runtime.

Rust uses integer tenths of a billion, reconciles selected/unselected sums and
derives selected share from the published rounded amounts. Original whole-percent
shares stay separate; a more precise displayed ratio does not improve source
accuracy. Selecting none is an empty user selection, not a source finding of no
need. National categories are broader than the independent fictional sewer graph;
there is no cost-to-MGD conversion, source-to-graph calibration or fiscal admission.
POTW counts and the projected 2042 treatment chart in the PDF are outside this task.

The unchanged federal source PDF is provided for reproducibility/attribution;
its photographs, icons and layout are not copied into the authored interface.
No EPA, state, utility or operator endorsement is claimed.
