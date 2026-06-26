$ErrorActionPreference = 'Stop'

$contract = [ordered]@{
  intent = "Correct stale PYLON closeout verification command text"
  changes = @(
    @{
      operation = "replace"
      sourceTarget = "docs\vtrace\VERIFICATION.md"
      matchText = "# pylon corpus regenerate ; pylon tier-sla --gate"
      replacement = "# seed corpus artifact regeneration via pylon corpus/score/tier-sla/gap"
    }
  )
}

$contract | ConvertTo-Json -Depth 8
