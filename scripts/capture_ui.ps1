<#
.SYNOPSIS
    Native screenshot harness for Monsterhall (not truly headless).

.DESCRIPTION
    Thin wrapper around the shared macroquad-toolkit capture script. Builds the
    debug exe and drives it through the env-var capture hook
    (MONSTERHALL_CAPTURE_*) provided by macroquad_toolkit::capture in
    src/main.rs. Scenes are seeded by Game::seed_capture_scene. Monsterhall
    supports only 1920x1080, so captures always request an exact 1920x1080
    client: the toolkit resizes the hidden window past the desktop work area
    (without it a 1920x1080 window clamps to 1920x1061). Never capture with
    -Fullscreen: a hidden fullscreen window makes the desktop flash.

    The native window is created by miniquad and hidden afterwards, so it can
    still appear briefly. For verification screenshots use the truly headless
    scripts/capture_web.ps1 (headless Chrome on the WebGL build).

.EXAMPLE
    ./scripts/capture_ui.ps1
    ./scripts/capture_ui.ps1 -Frames 60 -SkipBuild
#>
param(
    [string[]]$Scenes = @("mainmenu"),
    [int]$Frames = 150,
    [string]$OutputDir = "docs\verification",
    [switch]$SkipBuild
)

$ErrorActionPreference = "Stop"
$gameDir = Split-Path -Parent $PSScriptRoot
$shared = Join-Path (Split-Path -Parent $gameDir) "macroquad-toolkit\scripts\capture_ui.ps1"

& $shared -GameDir $gameDir -Scenes $Scenes -Frames $Frames -OutputDir $OutputDir -SkipBuild:$SkipBuild -WindowWidth 1920 -WindowHeight 1080
