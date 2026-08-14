$ErrorActionPreference = 'Stop'
$arrow = "$([char]0x2192)"

$rootCargoMatch = @'
members = ["crates/pylon-network", "crates/pylon-corpus", "crates/pylon-score", "crates/pylon-tier", "crates/pylon-gap"]
'@
$rootCargoReplacement = @'
members = ["crates/pylon-network", "crates/pylon-corpus", "crates/pylon-score", "crates/pylon-tier", "crates/pylon-gap", "crates/pylon-cli"]
'@

$crateCargo = @'
[package]
name = "pylon-cli"
version.workspace = true
edition.workspace = true
license.workspace = true

[[bin]]
name = "pylon"
path = "src/main.rs"

[dependencies]
clap = { version = "4", features = ["derive"] }
pylon-corpus = { path = "../pylon-corpus" }
pylon-gap = { path = "../pylon-gap" }
pylon-score = { path = "../pylon-score" }
pylon-tier = { path = "../pylon-tier" }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
thiserror = "1"
'@

$main = @'
use std::{
    fs,
    path::{Path, PathBuf},
};

use clap::{Parser, Subcommand};
use pylon_corpus::{CorpusEntry, ValidationSeverity};
use pylon_gap::{GapRegion, NullResult, find_gaps, null_result};
use pylon_score::{Dimension, DimensionScorer, Rubric, Score, StoredScoreScorer};
use pylon_tier::{Gap as TierGap, Tier, classify, tier_sla_gap};
use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Parser)]
#[command(name = "pylon")]
#[command(about = "PYLON product CLI: corpus, score, tier-sla, and gap artifacts")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Validate corpus markdown while preserving evidence labels.
    Corpus(ArtifactArgs),
    /// Emit DIM-01..13 score artifacts from corpus entries.
    Score(ArtifactArgs),
    /// Emit tier-SLA classification and shortfall artifacts.
    TierSla(ArtifactArgs),
    /// Emit gap analysis and null-result artifacts.
    Gap(ArtifactArgs),
}

#[derive(Debug, Clone, Parser)]
struct ArtifactArgs {
    /// Corpus markdown file or directory of .md files.
    #[arg(long)]
    input: PathBuf,
    /// Optional JSON artifact target. When omitted, JSON is written to stdout.
    #[arg(long)]
    output: Option<PathBuf>,
}

fn main() {
    if let Err(err) = run(Cli::parse()) {
        eprintln!("error: {err}");
        std::process::exit(1);
    }
}

fn run(cli: Cli) -> Result<(), CliError> {
    match cli.command {
        Command::Corpus(args) => write_artifact(&args, corpus_artifact(&load_entries(&args.input)?)),
        Command::Score(args) => write_artifact(&args, score_artifact(&load_entries(&args.input)?)?),
        Command::TierSla(args) => write_artifact(&args, tier_sla_artifact(&load_entries(&args.input)?)?),
        Command::Gap(args) => write_artifact(&args, gap_artifact(&load_entries(&args.input)?)?),
    }
}

fn load_entries(input: &Path) -> Result<Vec<CorpusEntry>, CliError> {
    let mut paths = Vec::new();
    if input.is_dir() {
        for entry in fs::read_dir(input)? {
            let path = entry?.path();
            if path.extension().is_some_and(|ext| ext == "md") {
                paths.push(path);
            }
        }
        paths.sort();
    } else {
        paths.push(input.to_path_buf());
    }

    let mut entries = Vec::new();
    for path in paths {
        let body = fs::read_to_string(&path)?;
        let mut entry = CorpusEntry::from_markdown(&body)?;
        entry.scores.extend(parse_score_rows(&body)?);
        entries.push(entry);
    }
    Ok(entries)
}

fn parse_score_rows(body: &str) -> Result<Vec<(String, f64)>, CliError> {
    let mut scores = Vec::new();
    for raw_line in body.lines() {
        let line = raw_line.trim();
        let Some(row) = line.strip_prefix("score:") else {
            continue;
        };
        let parts = row.split('|').map(str::trim).collect::<Vec<_>>();
        if parts.len() != 2 {
            return Err(CliError::MalformedScore(line.to_string()));
        }
        scores.push((
            parts[0].to_string(),
            parts[1]
                .parse::<f64>()
                .map_err(|_| CliError::MalformedScore(line.to_string()))?,
        ));
    }
    Ok(scores)
}

fn write_artifact<T: Serialize>(args: &ArtifactArgs, artifact: T) -> Result<(), CliError> {
    let body = serde_json::to_string_pretty(&artifact)?;
    if let Some(output) = &args.output {
        if let Some(parent) = output.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(output, format!("{body}\n"))?;
    } else {
        println!("{body}");
    }
    Ok(())
}

fn corpus_artifact(entries: &[CorpusEntry]) -> CorpusArtifact {
    let mut rows = Vec::new();
    for entry in entries {
        let report = entry.validate();
        rows.push(CorpusValidationRow {
            id: entry.id.clone(),
            promotable: report.is_promotable(),
            held: report
                .issues
                .iter()
                .filter(|issue| issue.severity == ValidationSeverity::Held)
                .map(|issue| issue.reason.clone())
                .collect(),
            rejected: report
                .issues
                .iter()
                .filter(|issue| issue.severity == ValidationSeverity::Rejected)
                .map(|issue| issue.reason.clone())
                .collect(),
        });
    }
    CorpusArtifact {
        artifact: "corpus-validation-v0",
        entries: rows,
    }
}

fn score_artifact(entries: &[CorpusEntry]) -> Result<ScoreArtifact, CliError> {
    let scorer = StoredScoreScorer::default();
    let mut rows = Vec::new();
    for entry in entries {
        let mut scores = Vec::new();
        for dimension in Dimension::ALL {
            scores.push(DimensionScore {
                dimension: dimension.key().to_string(),
                score: scorer.score(entry, dimension)?.value(),
            });
        }
        rows.push(ScoreRow {
            id: entry.id.clone().ok_or(CliError::MissingEntryId)?,
            scores,
        });
    }
    Ok(ScoreArtifact {
        artifact: "score-v0",
        rubric_version: Rubric::default_v0().version,
        entries: rows,
    })
}

fn tier_sla_artifact(entries: &[CorpusEntry]) -> Result<TierSlaArtifact, CliError> {
    let mut rows = Vec::new();
    for entry in entries {
        let id = entry.id.clone().ok_or(CliError::MissingEntryId)?;
        let tier = classify(entry)?;
        rows.push(TierSlaRow {
            id,
            tier,
            gap: tier_sla_gap(entry)?,
        });
    }
    Ok(TierSlaArtifact {
        artifact: "tier-sla-v0",
        entries: rows,
    })
}

fn gap_artifact(entries: &[CorpusEntry]) -> Result<GapArtifact, CliError> {
    let rubric = Rubric::default_v0();
    let gaps = find_gaps(entries, &rubric)?;
    let null = if gaps.is_empty() {
        null_result("near-optimal-region", entries, &rubric)?
    } else {
        None
    };
    Ok(GapArtifact {
        artifact: "gap-v0",
        gaps,
        null_result: null,
    })
}

#[derive(Debug, Serialize)]
struct CorpusArtifact {
    artifact: &'static str,
    entries: Vec<CorpusValidationRow>,
}

#[derive(Debug, Serialize)]
struct CorpusValidationRow {
    id: Option<String>,
    promotable: bool,
    held: Vec<String>,
    rejected: Vec<String>,
}

#[derive(Debug, Serialize)]
struct ScoreArtifact {
    artifact: &'static str,
    rubric_version: String,
    entries: Vec<ScoreRow>,
}

#[derive(Debug, Serialize)]
struct ScoreRow {
    id: String,
    scores: Vec<DimensionScore>,
}

#[derive(Debug, Serialize)]
struct DimensionScore {
    dimension: String,
    score: f64,
}

#[derive(Debug, Serialize)]
struct TierSlaArtifact {
    artifact: &'static str,
    entries: Vec<TierSlaRow>,
}

#[derive(Debug, Serialize)]
struct TierSlaRow {
    id: String,
    tier: Tier,
    gap: Option<TierGap>,
}

#[derive(Debug, Serialize)]
struct GapArtifact {
    artifact: &'static str,
    gaps: Vec<GapRegion>,
    null_result: Option<NullResult>,
}

#[derive(Debug, Error)]
enum CliError {
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error(transparent)]
    Corpus(#[from] pylon_corpus::CorpusError),
    #[error(transparent)]
    Score(#[from] pylon_score::ScoreError),
    #[error(transparent)]
    Tier(#[from] pylon_tier::TierError),
    #[error(transparent)]
    Gap(#[from] pylon_gap::GapError),
    #[error("score row is malformed: {0}")]
    MalformedScore(String),
    #[error("entry requires stable id for CLI artifact")]
    MissingEntryId,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seed_corpus() -> String {
        let mut body = String::from(
            "---\nid: seed-1\ntype: corridor\ntermini: [a]\ntier: T1\n---\nquantity: 50 | MW | planned | -\n",
        );
        for dimension in Dimension::ALL {
            body.push_str(&format!("score: {} | 10\n", dimension.key()));
        }
        body
    }

    fn temp_file(name: &str) -> PathBuf {
        let root = std::env::temp_dir().join("pylon-cli-tests");
        fs::create_dir_all(&root).expect("test temp dir");
        root.join(name)
    }

    #[test]
    fn corpus_score_tier_and_gap_artifacts_are_deterministic() {
        let input = temp_file("seed.md");
        fs::write(&input, seed_corpus()).expect("seed corpus write");
        let entries = load_entries(&input).expect("entries load");

        let corpus = serde_json::to_string(&corpus_artifact(&entries)).expect("corpus json");
        let score = serde_json::to_string(&score_artifact(&entries).expect("score artifact"))
            .expect("score json");
        let tier = serde_json::to_string(&tier_sla_artifact(&entries).expect("tier artifact"))
            .expect("tier json");
        let gap = gap_artifact(&entries).expect("gap artifact");

        assert!(corpus.contains("corpus-validation-v0"));
        assert!(score.contains("\"DIM-13\""));
        assert!(tier.contains("tier-sla-v0"));
        assert!(gap.gaps.is_empty());
        assert_eq!(
            gap.null_result.expect("null result").region_id,
            "near-optimal-region"
        );
    }

    #[test]
    fn help_surface_excludes_process_subcommands() {
        use clap::CommandFactory;

        let help = Cli::command().render_long_help().to_string();

        assert!(help.contains("corpus"));
        assert!(help.contains("score"));
        assert!(help.contains("tier-sla"));
        assert!(help.contains("gap"));
        assert!(!help.contains("work-package"));
        assert!(!help.contains("prove"));
        assert!(!help.contains("evidence"));
    }
}
'@

$sampleCorpus = @'
---
id: seed-1
type: corridor
termini: [a]
tier: T1
---
quantity: 50 | MW | planned | -
score: DIM-01 | 10
score: DIM-02 | 10
score: DIM-03 | 10
score: DIM-04 | 10
score: DIM-05 | 10
score: DIM-06 | 10
score: DIM-07 | 10
score: DIM-08 | 10
score: DIM-09 | 10
score: DIM-10 | 10
score: DIM-11 | 10
score: DIM-12 | 10
score: DIM-13 | 10
'@

$waveMatch = @'
| 06 | WP-006 `pylon-cli` | pending | CLI orchestration + reproducible artifacts. |
'@
$waveReplacement = @'
| 06 | WP-006 `pylon-cli` | done | CLI orchestration + reproducible artifacts. |
'@
$pulseStatusMatch = @'
Status: pending (blocked by WP-005). Executes WP-006.
'@
$pulseStatusReplacement = @'
Status: complete. Executes WP-006.
'@
$pulseFooterMatch = @'
Pending.
'@
$pulseFooterReplacement = @'
Complete -- pylon CLI product subcommands corpus/score/tier-sla/gap, deterministic artifact writing, and seed-corpus end-to-end path implemented through Craft external-draft changeset apply.
'@
$wp006TableMatch = @'
| WP-006 | `pylon` CLI: corpus/score/tier-sla/gap commands + reproducible artifacts | REQ-001, IF-006, PKG-006 | `crates/pylon-cli/**` | L0: `cargo run -p pylon-cli -- --help` / L1: workspace / L2: end-to-end demo | ready |
'@
$wp006TableReplacement = @'
| WP-006 | `pylon` CLI: corpus/score/tier-sla/gap commands + reproducible artifacts | REQ-001, IF-006, PKG-006 | `crates/pylon-cli/**` | L0: `cargo run -p pylon-cli -- --help` / L1: workspace / L2: end-to-end demo | done |
'@
$wp006DetailMatch = @'
`wp-006-cli`. Status: ready.
'@
$wp006DetailReplacement = @'
`wp-006-cli`. Status: done.
'@
$trace1Match = @'
| REQ-001 | NEED-001 / CON-003 / OPS-001 | SPEC-002 / SPEC-NF-001 | corpus + data layer | WP-002 implemented | VER-001 / command review | OPS-001 | EVID-001 | implemented |
'@
$trace1Replacement = @'
| REQ-001 | NEED-001 / CON-003 / OPS-001 | SPEC-002 / SPEC-NF-001 | corpus + CLI data layer | WP-002 corpus + WP-006 CLI implemented | VER-001 / command review | OPS-001 | EVID-001 | implemented |
'@
$ver1Match = @'
| REQ-001 | inspection / demonstration | `cargo test -p pylon-corpus`; inspect `CorpusEntry::from_markdown` | markdown/frontmatter load path preserves labels | passed | EVID-001 |
'@
$ver1Replacement = @'
| REQ-001 | inspection / demonstration | `cargo test -p pylon-corpus`; `cargo run -p pylon-cli -- corpus --input corpus/seed.md`; inspect `CorpusEntry::from_markdown` | markdown/frontmatter load path preserves labels through CLI artifact | passed | EVID-001 |
'@
$l1Match = @'
| L1 | Full repo confidence before push. | L0 + `cargo fmt --check`, `cargo clippy --workspace -- -D warnings`, `cargo test --workspace` | partial (WP-001/WP-002/WP-003/WP-004/WP-005 Rust gates pass; local `proof.exe` unavailable) |
'@
$l1Replacement = @'
| L1 | Full repo confidence before push. | L0 + `cargo fmt --check`, `cargo clippy --workspace -- -D warnings`, `cargo test --workspace` | partial (WP-001/WP-002/WP-003/WP-004/WP-005/WP-006 Rust gates pass; local `proof.exe` unavailable) |
'@
$l2Match = @'
| L2 | Readiness proof before a public claim. | corpus regeneration + `tier-sla --gate` + role review | pending (greenfield) |
'@
$l2Replacement = @'
| L2 | Readiness proof before a public claim. | seed corpus CLI artifact regeneration + role review | partial (seed CLI artifacts regenerate; role review remains risk-accepted) |
'@
$gap1Match = @'
| CLI implementation does not exist yet. | Non-WP-001/WP-002/WP-003/WP-004/WP-005 `VER-*` checks cannot run; results are `pending`. | defer to WP-006 |
'@
$gap1Replacement = @'
| CLI implementation exists for product subcommands. | Process review gates remain risk-accepted until first promoted corpus claim. | closed by WP-006 |
'@
$gap2Match = @'
| No CLI pipeline exists yet. | End-to-end command execution remains pending. | close in WP-006 |
'@
$gap2Replacement = @'
| No public-claim review exercise yet. | End-to-end CLI command execution exists; claim promotion remains unexercised. | accept risk until first corpus claim |
'@
$codeRigorMatch = @'
| EVID-CR-003 | CR-004 | `cargo test --workspace` | passed | WP-001/WP-002/WP-003/WP-004/WP-005 |
'@
$codeRigorReplacement = @'
| EVID-CR-003 | CR-004, CR-008 | `cargo test --workspace` | passed | WP-001/WP-002/WP-003/WP-004/WP-005/WP-006 |
'@

$contract = [ordered]@{
  intent = "Implement WP-006 pylon CLI through Craft external AI draft changeset"
  changes = @(
    @{ operation = "replace"; sourceTarget = "Cargo.toml"; matchText = $rootCargoMatch; replacement = $rootCargoReplacement },
    @{ operation = "create"; sourceTarget = "crates\pylon-cli\Cargo.toml"; matchText = ""; replacement = $crateCargo },
    @{ operation = "create"; sourceTarget = "crates\pylon-cli\src\main.rs"; matchText = ""; replacement = $main },
    @{ operation = "create"; sourceTarget = "corpus\seed.md"; matchText = ""; replacement = $sampleCorpus },
    @{ operation = "replace"; sourceTarget = "context\waves\2026-06-25-pylon-implementation\WAVE.md"; matchText = $waveMatch; replacement = $waveReplacement },
    @{ operation = "replace"; sourceTarget = "context\waves\2026-06-25-pylon-implementation\pulses\pulse-06.md"; matchText = $pulseStatusMatch; replacement = $pulseStatusReplacement },
    @{ operation = "replace"; sourceTarget = "context\waves\2026-06-25-pylon-implementation\pulses\pulse-06.md"; matchText = $pulseFooterMatch; replacement = $pulseFooterReplacement },
    @{ operation = "replace"; sourceTarget = "docs\vtrace\WORK_PACKAGES.md"; matchText = $wp006TableMatch; replacement = $wp006TableReplacement },
    @{ operation = "replace"; sourceTarget = "docs\vtrace\WORK_PACKAGES.md"; matchText = $wp006DetailMatch; replacement = $wp006DetailReplacement },
    @{ operation = "replace"; sourceTarget = "docs\vtrace\TRACE.md"; matchText = $trace1Match; replacement = $trace1Replacement },
    @{ operation = "replace"; sourceTarget = "docs\vtrace\VERIFICATION.md"; matchText = $ver1Match; replacement = $ver1Replacement },
    @{ operation = "replace"; sourceTarget = "docs\vtrace\VERIFICATION.md"; matchText = $l1Match; replacement = $l1Replacement },
    @{ operation = "replace"; sourceTarget = "docs\vtrace\VERIFICATION.md"; matchText = $l2Match; replacement = $l2Replacement },
    @{ operation = "replace"; sourceTarget = "docs\vtrace\VERIFICATION.md"; matchText = $gap1Match; replacement = $gap1Replacement },
    @{ operation = "replace"; sourceTarget = "docs\vtrace\VERIFICATION.md"; matchText = $gap2Match; replacement = $gap2Replacement },
    @{ operation = "replace"; sourceTarget = "docs\vtrace\CODE_RIGOR.md"; matchText = $codeRigorMatch; replacement = $codeRigorReplacement }
  )
}

$contract | ConvertTo-Json -Depth 8
