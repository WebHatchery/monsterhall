param(
    [switch]$SkipChecks,
    [switch]$SkipBuild,
    [switch]$SkipSmoke
)

$ErrorActionPreference = "Stop"
$projectRoot = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
$distDir = Join-Path $projectRoot "dist"

Push-Location $projectRoot
try {
    if (-not $SkipChecks) {
        cargo fmt --all -- --check
        if ($LASTEXITCODE -ne 0) { throw "Formatting check failed." }
        cargo clippy --all-targets --all-features -- -D warnings
        if ($LASTEXITCODE -ne 0) { throw "Clippy failed." }
        cargo test --all-targets --all-features
        if ($LASTEXITCODE -ne 0) { throw "Tests failed." }
    }

    $cargo = cargo metadata --no-deps --format-version 1 | ConvertFrom-Json
    if ($LASTEXITCODE -ne 0) { throw "Could not read Cargo package metadata." }
    $package = @($cargo.packages | Where-Object { $_.name -eq "monsterhall" })[0]

    if (-not $SkipBuild) {
        cargo build --release
        if ($LASTEXITCODE -ne 0) { throw "Windows release build failed." }
    }

    $exePath = Join-Path ([string]$cargo.target_directory) "release\monsterhall.exe"
    if (-not (Test-Path -LiteralPath $exePath -PathType Leaf)) {
        throw "Release executable not found: $exePath"
    }
    New-Item -ItemType Directory -Path $distDir -Force | Out-Null
    $archivePath = Join-Path $distDir "monsterhall_windows.zip"
    if (Test-Path -LiteralPath $archivePath) {
        Remove-Item -LiteralPath $archivePath -Force
    }
    Compress-Archive -LiteralPath $exePath -DestinationPath $archivePath -CompressionLevel Optimal

    $archives = @(Get-ChildItem -LiteralPath $distDir -Filter "*_windows.zip" -File)
    if ($archives.Count -ne 1) {
        throw "Expected exactly one Windows package in '$distDir'; found $($archives.Count)."
    }
    $archive = $archives[0]

    Add-Type -AssemblyName System.IO.Compression.FileSystem
    $zip = [System.IO.Compression.ZipFile]::OpenRead($archive.FullName)
    try {
        $entries = @($zip.Entries | Where-Object { -not [string]::IsNullOrEmpty($_.Name) })
        $entryNames = @($entries | ForEach-Object { $_.FullName })
        if ($entryNames.Count -ne 1 -or $entryNames[0] -ne "monsterhall.exe") {
            throw "Package must contain only monsterhall.exe; found: $($entryNames -join ', ')"
        }
        $forbidden = @("save.json", "settings.json", ".pdb", ".env", "secret", "screenshot", "target/")
        foreach ($pattern in $forbidden) {
            if ($entryNames -match [regex]::Escape($pattern)) {
                throw "Package contains forbidden developer/player data matching '$pattern'."
            }
        }
    }
    finally {
        $zip.Dispose()
    }

    $smokeResult = "skipped"
    if (-not $SkipSmoke) {
        $smokeRoot = Join-Path ([System.IO.Path]::GetTempPath()) ("monsterhall_rc_" + [guid]::NewGuid().ToString("N"))
        New-Item -ItemType Directory -Path $smokeRoot | Out-Null
        $resolvedSmokeRoot = (Resolve-Path -LiteralPath $smokeRoot).Path
        if (-not $resolvedSmokeRoot.StartsWith([System.IO.Path]::GetTempPath(), [System.StringComparison]::OrdinalIgnoreCase)) {
            throw "Refusing to use unexpected smoke-test directory '$resolvedSmokeRoot'."
        }
        try {
            [System.IO.Compression.ZipFile]::ExtractToDirectory($archive.FullName, $resolvedSmokeRoot)
            $exePath = Join-Path $resolvedSmokeRoot "monsterhall.exe"
            $process = Start-Process -FilePath $exePath -WorkingDirectory $resolvedSmokeRoot -WindowStyle Hidden -PassThru
            Start-Sleep -Seconds 6
            if ($process.HasExited) {
                throw "Packaged executable exited during the six-second clean-directory smoke launch (exit $($process.ExitCode))."
            }
            if (-not ("MonsterhallWindowProbe" -as [type])) {
                Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class MonsterhallWindowProbe {
    [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr handle, int command);
    [DllImport("user32.dll")] public static extern bool IsIconic(IntPtr handle);
}
"@
            }
            $process.Refresh()
            $windowHandle = $process.MainWindowHandle
            if ($windowHandle -eq [IntPtr]::Zero) {
                throw "Packaged executable did not expose a Windows game window."
            }
            [MonsterhallWindowProbe]::ShowWindow($windowHandle, 6) | Out-Null
            Start-Sleep -Milliseconds 250
            if (-not [MonsterhallWindowProbe]::IsIconic($windowHandle)) {
                throw "Packaged executable did not minimize when Windows requested it."
            }
            [MonsterhallWindowProbe]::ShowWindow($windowHandle, 9) | Out-Null
            Start-Sleep -Milliseconds 250
            if ([MonsterhallWindowProbe]::IsIconic($windowHandle)) {
                throw "Packaged executable did not restore after being minimized."
            }
            Stop-Process -Id $process.Id
            $process.WaitForExit()

            $smokeSavePath = Join-Path $resolvedSmokeRoot "smoke_state\save.json"
            $smokeSettingsPath = Join-Path $resolvedSmokeRoot "smoke_state\settings.json"
            New-Item -ItemType Directory -Path (Split-Path $smokeSavePath -Parent) | Out-Null
            Set-Item Env:MONSTERHALL_RELEASE_SMOKE_SAVE_PATH $smokeSavePath
            Set-Item Env:MONSTERHALL_RELEASE_SMOKE_SETTINGS_PATH $smokeSettingsPath
            try {
                foreach ($stage in @("fresh", "resume", "quit_after_autosave", "verify_quit", "positive_ending", "verify_positive_ending")) {
                    Set-Item Env:MONSTERHALL_RELEASE_SMOKE_STAGE $stage
                    $smokeProcess = Start-Process -FilePath $exePath -WorkingDirectory $resolvedSmokeRoot -WindowStyle Hidden -PassThru
                    if (-not $smokeProcess.WaitForExit(60000)) {
                        Stop-Process -Id $smokeProcess.Id -Force
                        throw "Packaged $stage action smoke timed out."
                    }
                    if ($smokeProcess.ExitCode -ne 0) {
                        throw "Packaged $stage action smoke exited with code $($smokeProcess.ExitCode)."
                    }
                }
            }
            finally {
                Remove-Item Env:MONSTERHALL_RELEASE_SMOKE_STAGE, Env:MONSTERHALL_RELEASE_SMOKE_SAVE_PATH, Env:MONSTERHALL_RELEASE_SMOKE_SETTINGS_PATH -ErrorAction SilentlyContinue
            }
            if (-not (Test-Path -LiteralPath $smokeSavePath -PathType Leaf)) {
                throw "Packaged action smoke did not create its campaign save."
            }
            if (-not (Test-Path -LiteralPath $smokeSettingsPath -PathType Leaf)) {
                throw "Packaged action smoke did not create its settings file."
            }
            if (Test-Path -LiteralPath (Join-Path $resolvedSmokeRoot "save.json")) {
                throw "Packaged action smoke wrote a save beside the executable."
            }

            $scenes = @(
                "town_full",
                "contracts_paged_full",
                "expedition_deep",
                "journal_paged_full",
                "hatchery_replacement_full",
                "settings",
                "dayresults_deep"
                "campaign_ending"
                "campaign_credits"
                "campaign_complete_journal"
                "campaign_complete_menu"
            )
            $captureCount = 0
            # Monsterhall supports only 1920x1080; the hidden window is resized
            # to that exact client (no fullscreen, which flashes the desktop).
            foreach ($resolution in @(
                @{ Width = 1920; Height = 1080 }
            )) {
                $captureDir = Join-Path $resolvedSmokeRoot ("captures_{0}x{1}" -f $resolution.Width, $resolution.Height)
                New-Item -ItemType Directory -Path $captureDir | Out-Null
                $manifestPath = Join-Path $captureDir "manifest.tsv"
                $rows = foreach ($scene in $scenes) {
                    $capturePath = Join-Path $captureDir ("{0}.png" -f $scene)
                    "$scene`t$capturePath"
                }
                Set-Content -LiteralPath $manifestPath -Value $rows -Encoding utf8
                Set-Item Env:MONSTERHALL_CAPTURE_MANIFEST $manifestPath
                Set-Item Env:MONSTERHALL_CAPTURE_FRAMES "30"
                Set-Item Env:MONSTERHALL_WINDOW_WIDTH ([string]$resolution.Width)
                Set-Item Env:MONSTERHALL_WINDOW_HEIGHT ([string]$resolution.Height)
                Set-Item Env:MONSTERHALL_HEADLESS "1"
                Set-Item Env:MONSTERHALL_CAPTURE_SAVE_PATH (Join-Path $captureDir "capture_save.json")
                Set-Item Env:MONSTERHALL_CAPTURE_SETTINGS_PATH (Join-Path $captureDir "capture_settings.json")
                try {
                    $captureProcess = Start-Process -FilePath $exePath -WorkingDirectory $resolvedSmokeRoot -WindowStyle Hidden -PassThru
                    if (-not $captureProcess.WaitForExit(90000)) {
                        Stop-Process -Id $captureProcess.Id -Force
                        throw "Packaged UI capture timed out at $($resolution.Width)x$($resolution.Height)."
                    }
                    if ($captureProcess.ExitCode -ne 0) {
                        throw "Packaged UI capture exited with code $($captureProcess.ExitCode) at $($resolution.Width)x$($resolution.Height)."
                    }
                }
                finally {
                    Remove-Item Env:MONSTERHALL_CAPTURE_MANIFEST, Env:MONSTERHALL_CAPTURE_FRAMES, Env:MONSTERHALL_WINDOW_WIDTH, Env:MONSTERHALL_WINDOW_HEIGHT, Env:MONSTERHALL_HEADLESS, Env:MONSTERHALL_CAPTURE_SAVE_PATH, Env:MONSTERHALL_CAPTURE_SETTINGS_PATH -ErrorAction SilentlyContinue
                }
                foreach ($scene in $scenes) {
                    $capturePath = Join-Path $captureDir ("{0}.png" -f $scene)
                    if (-not (Test-Path -LiteralPath $capturePath)) {
                        throw "Packaged UI capture did not create '$capturePath'."
                    }
                    if ((Get-Item -LiteralPath $capturePath).Length -lt 5000) {
                        throw "Packaged UI capture '$capturePath' is suspiciously small."
                    }
                    $captureCount++
                }
            }
            $smokeResult = "passed: launched/minimized/restored outside repository, completed opening/first assignment/end-day/save/menu, relaunched/continued/cycled display modes, quit after autosave/reloaded, completed/reloaded/continued the positive ending, and rendered $captureCount packaged UI scenes"
        }
        finally {
            if (Test-Path -LiteralPath $resolvedSmokeRoot) {
                Remove-Item -LiteralPath $resolvedSmokeRoot -Recurse -Force
            }
        }
    }

    $config = Get-Content -LiteralPath (Join-Path $projectRoot "assets/data/config.json") -Raw | ConvertFrom-Json
    $hash = (Get-FileHash -LiteralPath $archive.FullName -Algorithm SHA256).Hash.ToLowerInvariant()
    $commit = (git rev-parse HEAD).Trim()
    if ($LASTEXITCODE -ne 0) { throw "Could not identify the source commit." }
    $dirty = -not [string]::IsNullOrWhiteSpace((git status --porcelain))

    $manifest = [ordered]@{
        schemaVersion = 1
        artifact = $archive.Name
        sha256 = $hash
        bytes = $archive.Length
        builtAtUtc = [DateTime]::UtcNow.ToString("o")
        sourceCommit = $commit
        sourceTreeDirty = $dirty
        productVersion = $package.version
        contentVersion = $config.content_version
        saveVersion = $config.save_version
        target = "x86_64-pc-windows-msvc"
        supportPromise = "Proposed pending release-owner approval: Windows 10/11 x64"
        packageContents = @("monsterhall.exe")
        cleanDirectorySmoke = $smokeResult
    }
    $manifestPath = Join-Path $distDir "monsterhall_windows_manifest.json"
    $checksumPath = Join-Path $distDir "monsterhall_windows_sha256.txt"
    $manifest | ConvertTo-Json -Depth 4 | Set-Content -LiteralPath $manifestPath -Encoding utf8
    "$hash  $($archive.Name)" | Set-Content -LiteralPath $checksumPath -Encoding ascii

    Write-Host "Release candidate prepared: $($archive.FullName)"
    Write-Host "SHA-256: $hash"
    Write-Host "Manifest: $manifestPath"
}
finally {
    Pop-Location
}
