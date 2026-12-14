<#
.SYNOPSIS
  Builds SnaprKaps in release mode and installs it as the everyday copy for this Windows user.

.DESCRIPTION
  A build run straight from target\ is a "dev" copy: it has its own settings folder
  (%APPDATA%\SnaprKaps-dev) and cannot start with Windows. This script makes the installed copy:

    %LOCALAPPDATA%\Programs\SnaprKaps\SnaprKaps.exe

  It stops only a SnaprKaps.exe running from that folder, copies the new build over it and starts
  it. Settings stay in %APPDATA%\SnaprKaps. If "Start with Windows" pointed at a target\ build,
  the installed copy takes that entry over at its first start; otherwise turn it on in Settings.

.EXAMPLE
  powershell -ExecutionPolicy Bypass -File tools\install-local.ps1
#>
[CmdletBinding()]
param(
    # Install the exe already in target\release without building again.
    [switch]$NoBuild
)

$ErrorActionPreference = 'Stop'
$repo = Split-Path -Parent $PSScriptRoot
$built = Join-Path $repo 'target\release\SnaprKaps.exe'
$destDir = Join-Path $env:LOCALAPPDATA 'Programs\SnaprKaps'
$dest = Join-Path $destDir 'SnaprKaps.exe'

if (-not $NoBuild) {
    Write-Host 'Building SnaprKaps (release)...'
    Push-Location $repo
    try {
        cargo build --release -p snaprkaps-app
        if ($LASTEXITCODE -ne 0) { throw "cargo build failed with exit code $LASTEXITCODE" }
    } finally {
        Pop-Location
    }
}
if (-not (Test-Path $built)) { throw "No build at $built; run without -NoBuild." }

# Stop only the installed copy; a dev copy from target\ keeps running.
$running = Get-Process -Name 'SnaprKaps' -ErrorAction SilentlyContinue |
    Where-Object { $_.Path -and ($_.Path -ieq $dest) }
foreach ($p in $running) {
    Write-Host "Stopping the installed SnaprKaps (pid $($p.Id))..."
    Stop-Process -Id $p.Id -Confirm:$false
    $p.WaitForExit(5000) | Out-Null
}

New-Item -ItemType Directory -Force -Path $destDir | Out-Null
Copy-Item -LiteralPath $built -Destination $dest -Force
$updater = Join-Path $repo 'target\release\SnaprKaps-update.exe'
if (Test-Path $updater) { Copy-Item -LiteralPath $updater -Destination $destDir -Force }

Write-Host "Installed: $dest"
Start-Process -FilePath $dest
Write-Host ''
Write-Host 'Start with Windows: if it pointed at a target\ build, this copy took it over at start.'
Write-Host 'Otherwise turn it on: tray icon > Settings > General > Start with Windows.'
Write-Host 'Quit any SnaprKaps (dev) copy from its tray icon if you do not need it.'
