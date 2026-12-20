param(
    [string]$Source = "",
    [string]$Dest = ""
)

$ErrorActionPreference = "Stop"

if (-not $Dest) {
    $Dest = Split-Path -Parent $PSScriptRoot
}

if (-not $Source) {
    $candidates = @(
        "P:\TPDP + SoD Installers (with translation patch)\4.0\TPDP-Battle-Helper-CN-Fixed",
        (Join-Path $Dest "assets-source")
    )
    foreach ($candidate in $candidates) {
        if (Test-Path (Join-Path $candidate "Config\Puppets.xml")) {
            $Source = $candidate
            break
        }
    }
}

if (-not $Source -or -not (Test-Path (Join-Path $Source "Config\Puppets.xml"))) {
    Write-Host "Original helper folder not found."
    Write-Host "Usage: powershell -ExecutionPolicy Bypass -File scripts\prepare-assets.ps1 -Source <folder with Config, Resources, Content>"
    exit 1
}

$Source = (Resolve-Path $Source).Path
$Dest = (Resolve-Path $Dest).Path
$count = 0

$files = @(
    "Config\AppSettings.toml",
    "Config\Puppets.xml",
    "Config\Skills.xml"
)

foreach ($rel in $files) {
    $from = Join-Path $Source $rel
    if (Test-Path $from) {
        $to = Join-Path $Dest $rel
        New-Item -ItemType Directory -Force -Path (Split-Path -Parent $to) | Out-Null
        Copy-Item -Force $from $to
        $count++
    }
}

$globs = @(
    "Resources\Types\type_*.png",
    "Resources\Effectiveness\*.png",
    "Resources\UI\background_blue.png",
    "Resources\UI\map_unknown.png",
    "Content\Map\Map*.png"
)

foreach ($g in $globs) {
    $items = Get-ChildItem -Path (Join-Path $Source $g) -File -ErrorAction SilentlyContinue
    foreach ($item in $items) {
        $rel = $item.FullName.Substring($Source.Length).TrimStart('\')
        $to = Join-Path $Dest $rel
        New-Item -ItemType Directory -Force -Path (Split-Path -Parent $to) | Out-Null
        Copy-Item -Force $item.FullName $to
        $count++
    }
}

Write-Host ("Copied {0} asset files into {1}" -f $count, $Dest)
Write-Host "Next: cargo build --release"
