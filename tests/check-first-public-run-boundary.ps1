$ErrorActionPreference = "Stop"

function Assert-Contains {
    param(
        [string]$Path,
        [string]$Needle
    )

    $text = Get-Content -Raw -Path $Path
    if ($text.IndexOf($Needle, [StringComparison]::Ordinal) -lt 0) {
        throw "$Path is missing required text: $Needle"
    }
}

$root = Split-Path -Parent $PSScriptRoot

$checks = @(
    @{
        Path = "README.md"
        Needles = @(
            "first public run review boundary",
            "PYL-PF-05",
            "seven-voice parliament"
        )
    },
    @{
        Path = "docs/adoption/README.md"
        Needles = @(
            "first public run review boundary",
            "Grid Planner",
            "Citation Auditor"
        )
    },
    @{
        Path = "docs/adoption/first-public-run-worksheet.md"
        Needles = @(
            "Review Boundary",
            "PYL-PF-05",
            "parliament review dispositions"
        )
    },
    @{
        Path = "docs/adoption/first-public-run-review-boundary.md"
        Needles = @(
            'This boundary closes `PYL-PF-05`',
            "artifact path and command used to regenerate it",
            "Grid Planner, Transmission Engineer",
            "If any field is missing"
        )
    },
    @{
        Path = "docs/vtrace/VERIFICATION.md"
        Needles = @(
            "first public run review boundary",
            "PYL-PF-05",
            "REQ-009..011 remain"
        )
    },
    @{
        Path = ".pitfall/pylon-pitfalls.md"
        Needles = @(
            "## PYL-PF-05",
            "**Status:** MITIGATED",
            "tests/check-first-public-run-boundary.ps1"
        )
    },
    @{
        Path = ".pitfall/pylon-invariants.md"
        Needles = @(
            "## PYL-I-06",
            "First Public Run Claims Require Role Dispositions",
            "PYL-PF-05"
        )
    },
    @{
        Path = ".roles/ROLE.md"
        Needles = @(
            "## PITFALL gates",
            '`PYL-PF-05` first public run review',
            "Grid Planner (FERC/national); Transmission Engineer; Reliability Engineer (NERC lens); Energy Economist; Climate Resilience Engineer; Environmental Justice Advocate; Renewable Developer / Queue Advocate; Citation Auditor; Scope Keeper; Numeracy Checker"
        )
    }
)

foreach ($check in $checks) {
    $path = Join-Path $root $check.Path
    if (-not (Test-Path -Path $path)) {
        throw "Missing required file: $($check.Path)"
    }
    foreach ($needle in $check.Needles) {
        Assert-Contains -Path $path -Needle $needle
    }
}

Write-Output "PYLON first public run boundary check passed."
