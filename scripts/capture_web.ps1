<#
.SYNOPSIS
    Truly headless Monsterhall screenshots through headless Chrome.

.DESCRIPTION
    Builds the wasm32 release through the shared Cargo pool, then runs
    scripts/capture_web.mjs, which loads the WebGL build in headless Chrome
    at 1920x1080 and writes docs\verification\ui_<scene>.png. No OS window is
    created at any point. Run from PowerShell 7 (pwsh).

.EXAMPLE
    ./scripts/capture_web.ps1 -Scenes town
    ./scripts/capture_web.ps1            # every verification scene
#>
param(
    [string[]]$Scenes = @(),
    [switch]$SkipBuild
)

$ErrorActionPreference = "Stop"
$gameDir = Split-Path -Parent $PSScriptRoot
$cargo = Join-Path (Split-Path -Parent $gameDir) "rust_management\cargo.ps1"

Push-Location $gameDir
try {
    if (-not $SkipBuild) {
        & $cargo build --release --target wasm32-unknown-unknown --bin monsterhall
        if ($LASTEXITCODE -ne 0) { throw "wasm32 build failed." }
    }
    & node (Join-Path $PSScriptRoot "capture_web.mjs") @Scenes
    if ($LASTEXITCODE -ne 0) { throw "Headless web capture failed." }
}
finally {
    Pop-Location
}
