# Source Registry

Every cited corpus quantity points to a source id in this registry. Entries can
be expanded as the corpus grows; a source id is stable once cited. Candidate
public sources for the water-supply corpus include USGS National Water
Information System, USBR reservoir and project data, state water-resources
agency reports, EPA SDWIS public water systems, and Census/ACS service-area data.

| Source ID | Label | Citation | Notes |
|---|---|---|---|
| `SRC-SEED-001` | source-needed | BASIN seed placeholder | Used only to document the registry shape until real public sources are admitted. |

## Frozen daily streamflow explorer

`usgs-lees-ferry-wy2023-2024-2026-10-24`: USGS Water Services daily values,
station 09380000, COLORADO RIVER AT LEES FERRY, AZ. Parameter 00060 discharge,
statistic 00003 daily mean, ft3/s. Two original JSON captures cover water years
2023 (2022-10-01–2023-09-30) and 2024 (2023-10-01–2024-09-30).
[Exact request URLs, capture times and SHA-256](usgs/custody.json).

Sources are public federal statistical data. Original values, site metadata,
statistic, units, query notes and qualifier definitions remain with the captures.
[USGS daily-values documentation](https://waterservices.usgs.gov/docs/dv-service/daily-values-service-details/)
explains daily statistical data, parameters and qualifiers. The original service
is being replaced by [modernized USGS APIs](https://api.waterdata.usgs.gov/docs/ogcapi/migration/);
this frozen release has no runtime dependency on either service. Upstream records
may be revised; no current conditions or perpetual endpoint availability is claimed.

`python tools/usgs_source.py` verifies original bytes and deterministic derivation
of all 731 calendar rows. `--write` regenerates normalized JSON. Missing returned
values/sentinels and absent dates become explicit nulls without imputation.
This capture has 365/366 numeric days, all exactly A. A means approved for
publication, processing/review completed; it does not mean error-free.
Rust validates the full calendar, retains leap day and compares identical months
or full water years. Derived means require complete exactly-A coverage; extrema
describe approved daily means, never instantaneous flood peaks or lows.

Single-station/local observed discharge is not naturalized flow, firm yield,
allocable supply, a basin budget, hydraulic capacity, ecological adequacy or safe
tap access. No volume conversion, rights/compact/treaty determination, operating
instruction or source-to-fictional-graph calibration is made. No agency endorsement.
