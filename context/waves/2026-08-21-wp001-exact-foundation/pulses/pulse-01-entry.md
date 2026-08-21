# Pulse 01: Pre-manifest Entry

## Parent and scope

- Final Review: `118b4d4c122f6d6d4037edfb7ac285e00b0e3186`.
- Package: WP-001 Exact Foundation only.
- Branch/PR unit: `feat/wp001-exact-foundation` in SWITCHYARD.
- No manifest existed while this checkpoint was prepared and reviewed.

## Identity and metadata decision

| Item | Fixed decision / evidence |
|---|---|
| Cargo package | `switchyard-core`; crates.io API returned `HTTP 404` on 2026-08-21. |
| Repository collision | GitHub name search found only unrelated public `jboss-switchyard/core`; SWITCHYARD remains `giodl73-repo/SWITCHYARD`. |
| Release posture | Private development, `publish = false`; registry publication remains prohibited. |
| License | MIT, inherited from repository `LICENSE`. |
| Repository metadata | `https://github.com/giodl73-repo/SWITCHYARD`; package description is neutral structural scheduling admission. |
| Language | Rust 2024, `rust-version = "1.85"`, default local toolchain 1.85.0. |
| Lockfile | Root `Cargo.lock` is committed even for the library package. |
| Unsafe | Crate root uses `#![forbid(unsafe_code)]`. |

The name checks are dated collision evidence, not a reservation or publication
claim. A later release decision must refresh them and pass a new gate.

## Dependency and feature decision

- Runtime dependencies: none; standard library only.
- Build dependencies: none.
- Development dependencies: none. Property checks use deterministic exhaustive
  and table-driven standard-library tests.
- Cargo features: none.
- Workspace or second package: prohibited.
- Git/local/path dependencies, RLINE, solver SDKs, FFI, dynamic loading, shell
  execution, filesystem/network behavior, and logging initialization: prohibited.

## Assurance tool decision

Assurance tools execute under the pinned current-stable lane when their own
MSRV exceeds 1.85.0; they do not raise the package MSRV and are not dependencies.

| Control | Exact tool/configuration | WP-001 use |
|---|---|---|
| Advisory | `cargo-audit 0.22.2`, locked dependency graph | Run after manifest/lockfile creation. |
| License/source/dependency policy | `cargo-deny 0.20.2`, repository `deny.toml` | Run checks for advisories, bans, licenses, and sources. |
| Property | Standard-library deterministic boundary/permutation matrices | Required at WP-001 L1. |
| Fuzz | `cargo-fuzz 0.13.2`, libFuzzer, nightly toolchain | Version fixed; no fuzz package/harness in WP-001 because L2 is not authorized or required. |
| Mutation | `cargo-mutants 27.1.0`, default timeout multiplier 5.0, jobs 1 | Version/config fixed; execution begins only at an applicable L2 gate. |

Current observations: Rust 1.85.0 and stable 1.95.0 are installed; nightly is
installed for the future fuzz control. `cargo-audit 0.22.2` is installed. Other
tools may be installed only at their named verification gate; unavailable
required tooling is a failure, never a waived pass.

## Source and custody decision

WP-001 acquires no external payload. Tests and examples use invented identities
and values labeled synthetic in their fixture names/documentation. No observed,
licensed, restricted, personal, operational, rail, aviation, population,
origin/destination, accessibility, or standards data is admitted. Source
records are represented structurally, but real authentication, encryption,
persistence, redaction, and secure deletion remain prohibited/deferred.

## Authorized product surface

One private-module library may expose validated root-level types and admission
functions for the exact WP-001 contract. Concrete names are pre-1.0 and carry no
public compatibility promise. Admission returns accepted, invalid, unsupported,
or denied—never feasible, infeasible, preferred, safe, approved, or operational.

## Entry review

All eight SWITCHYARD roles reviewed this checkpoint at standard depth. Result:
0 P1, 8 P2 fixed here, and 16 P3 fixed or assigned. The report is
`signals/roles/check/switchyard-wp001-entry-roles-check-2026-08-21.md`.

Decision: `pass_with_risk` for manifest creation and WP-001 implementation only.
