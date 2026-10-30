# Historical BPA transfer proposal: scope and custody

This source-only intake asks what north-to-south transfer-capability change
BPA's August 2014 DOE/EA-1937 FONSI described. It preserves the full publisher
PDF unchanged. Page 1 (Proposed Action, continuing page 2) describes 3100 MW
pre-project and 3220 MW proposed capability. The difference is 120 MW, or
120/3100 × 100 = approximately 3.87% of the pre-project figure. This is derived
proposal arithmetic from one document, not a measured time series, current
rating, completed gain, feasible load service, energy in MWh or reliability proof.

Source: [BPA original PDF](https://www.bpa.gov/-/media/Aep/efw/nepa/completed/pacific-direct-current-intertie/pacific-direct-intertie-fonsi-map.pdf),
20 pages; document vintage August 2014. Page 1 supplies the quantities and the
north-to-south qualifier; page 2 continues the paragraph and describes a proposed
construction schedule. The schedule does not prove completion. Environmental
findings in this historical document are not a new PYLON siting/EJ/legal finding.

The original PDF was retrieved for this intake at the UTC timestamp in the
retrieval record. The current capture is not an archived 2014 response or proof
of what was downloaded on the old browser reference's 2026-10-05 date.
HTTP Last-Modified identifies server metadata, not publication, completion or
rating vintage. SHA-256 identifies the 520555 retrieved PDF bytes; it does not
prove present-day operational accuracy or a cryptographic agency endorsement.

The four downloadable custody artifacts are original PDF, typed transcription,
retrieval record and unchanged older sandbox reference. PDF bytes remain exact;
repository JSON uses committed LF bytes. All artifact byte lengths and SHA-256
values are in source-custody.json. The publisher publication retains its original
rights and attribution and is excluded from PYLON's software/content license
grants. No third-party ownership or endorsement is claimed.

Pages builds and browsers use frozen local artifacts without calling BPA.
The independent Rust adapter accepts view summary/before/proposal/change only,
rejecting unknown fields/states and queries above 4 KiB. It preserves planned
and confidence-limited labels, explicit MW units and the historical direction.
The existing synthetic branch arithmetic/reference/results remain unchanged;
source intake does not fill the synthetic grid with measured data.

Seven authorities remain false; current operating limit, actual completed
increment and congestion savings remain null. PYL-PF-05 remains held: no new
corpus, gap, design, tier/SLA, reliability, NERC compliance, procurement,
regulatory, advocacy or build claim. Source custody is not downstream engineering
acceptance, a cost case, household benefit or a queue-deliverability study.

Reproduce the source query with `cargo run --locked -p pylon-web --example
source_reference -- fixtures/source-summary.json`. Build compares four native
source strings and four pre-change native synthetic strings; browser tests
compare all eight to actual WASM. The PDF transcription was separately checked
against extracted original pages and visually inspected pages 1-2 before typing
the fixture. Full raw PDF hash, fixture/capture metadata and original reference
values are validated offline in tools/build-pages.py.

## Exact byte-range storage

The upload gateway stalls on the complete PDF payload. Preserve its full original
bytes in two committed binary ranges, with ordered storage.json byte counts and
SHA-256 values. Build concatenates the canonical Git ranges offline and verifies
the unchanged full-PDF hash before publishing the ordinary PDF download. No PDF
rewriting, recompression, source-value change or network fetch is introduced.
The full PDF is a generated local artifact; source-custody.json names both input
ranges and their manifest. The preserved document is still complete and exact.
This storage amendment leaves the accepted source/query/claim boundary unchanged.
