$ErrorActionPreference = 'Stop'

$importMatch = 'use pylon_score::{Dimension, DimensionScorer, Rubric, Score, StoredScoreScorer};'
$importReplacement = @'
use pylon_score::{Dimension, DimensionScorer, Rubric, StoredScoreScorer};
'@

$loadMatch = '        let body = fs::read_to_string(&path)?;'
$loadReplacement = @'
        let body = fs::read_to_string(&path)?
            .replace("\r\n", "\n")
            .replace('\r', "\n");
'@

$helpMatch = '        let help = Cli::command().render_long_help().to_string();'
$helpReplacement = @'
        let mut command = Cli::command();
        let help = command.render_long_help().to_string();
        let subcommands = command
            .get_subcommands()
            .map(|subcommand| subcommand.get_name().to_string())
            .collect::<Vec<_>>();
'@

$contract = [ordered]@{
  intent = "Correct WP-006 CLI generated source after smoke validation"
  changes = @(
    @{ operation = "replace"; sourceTarget = "crates\pylon-cli\src\main.rs"; matchText = $importMatch; replacement = $importReplacement },
    @{ operation = "replace"; sourceTarget = "crates\pylon-cli\src\main.rs"; matchText = $loadMatch; replacement = $loadReplacement },
    @{ operation = "replace"; sourceTarget = "crates\pylon-cli\src\main.rs"; matchText = $helpMatch; replacement = $helpReplacement },
    @{ operation = "replace"; sourceTarget = "crates\pylon-cli\src\main.rs"; matchText = '        assert!(!help.contains("work-package"));'; replacement = '        assert!(!subcommands.iter().any(|name| name == "work-package"));' },
    @{ operation = "replace"; sourceTarget = "crates\pylon-cli\src\main.rs"; matchText = '        assert!(!help.contains("prove"));'; replacement = '        assert!(!subcommands.iter().any(|name| name == "prove"));' },
    @{ operation = "replace"; sourceTarget = "crates\pylon-cli\src\main.rs"; matchText = '        assert!(!help.contains("evidence"));'; replacement = '        assert!(!subcommands.iter().any(|name| name == "evidence"));' }
  )
}

$contract | ConvertTo-Json -Depth 8
