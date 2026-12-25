<#
.SYNOPSIS
    Install the `passphrase` binary on Windows.

.DESCRIPTION
    Ensures a Rust toolchain (cargo) is available, installing rustup if needed.
    Builds the project in release mode from the repository root and installs
    the resulting executable into a per-user directory, adding it to the user
    PATH if necessary.

.PARAMETER InstallDir
    Destination directory for the binary.
    Defaults to "$env:LOCALAPPDATA\Programs\passphrase".

.PARAMETER SkipPathUpdate
    Do not modify the user PATH even if InstallDir is missing from it.
#>

[CmdletBinding()]
param(
    [string]$InstallDir = (Join-Path $env:LOCALAPPDATA 'Programs\passphrase'),
    [switch]$SkipPathUpdate
)

$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest

$BinName = 'passphrase'
$BinFile = "$BinName.exe"

function Write-Step($msg) { Write-Host "==> $msg" -ForegroundColor Cyan }

# Resolve repo root (parent of this script's directory).
$scriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$repoRoot  = Resolve-Path (Join-Path $scriptDir '..') | Select-Object -ExpandProperty Path

# Ensure cargo is available; install rustup if missing.
function Test-Cargo { [bool](Get-Command cargo -ErrorAction SilentlyContinue) }

if (-not (Test-Cargo)) {
    $cargoBin = Join-Path $env:USERPROFILE '.cargo\bin'
    if (Test-Path (Join-Path $cargoBin 'cargo.exe')) {
        $env:Path = "$cargoBin;$env:Path"
    }
}

if (-not (Test-Cargo)) {
    Write-Step 'cargo not found; installing rustup (stable toolchain)'
    $rustupInit = Join-Path $env:TEMP 'rustup-init.exe'
    $arch = if ([Environment]::Is64BitOperatingSystem) { 'x86_64' } else { 'i686' }
    $url  = "https://win.rustup.rs/$arch"
    Invoke-WebRequest -Uri $url -OutFile $rustupInit -UseBasicParsing
    & $rustupInit -y --default-toolchain stable --profile minimal
    if ($LASTEXITCODE -ne 0) { throw "rustup-init exited with code $LASTEXITCODE" }
    Remove-Item $rustupInit -ErrorAction SilentlyContinue
    $env:Path = (Join-Path $env:USERPROFILE '.cargo\bin') + ";$env:Path"
}

if (-not (Test-Cargo)) {
    throw "cargo still not on PATH after install attempt"
}

Write-Step "building $BinName in release mode"
Push-Location $repoRoot
try {
    & cargo build --release --locked
    if ($LASTEXITCODE -ne 0) { throw "cargo build failed with exit code $LASTEXITCODE" }
}
finally {
    Pop-Location
}

$builtBin = Join-Path $repoRoot "target\release\$BinFile"
if (-not (Test-Path $builtBin)) {
    throw "expected binary not found at $builtBin"
}

if (-not (Test-Path $InstallDir)) {
    New-Item -ItemType Directory -Path $InstallDir -Force | Out-Null
}

$dest = Join-Path $InstallDir $BinFile
Write-Step "installing to $dest"
Copy-Item -Path $builtBin -Destination $dest -Force

# Ensure InstallDir is on the user PATH.
$userPath = [Environment]::GetEnvironmentVariable('Path', 'User')
$pathEntries = @()
if ($userPath) {
    $pathEntries = $userPath.Split(';') | Where-Object { $_ -ne '' }
}
$alreadyOnPath = $pathEntries | Where-Object {
    try { [IO.Path]::GetFullPath($_) -ieq [IO.Path]::GetFullPath($InstallDir) } catch { $false }
}

if ($alreadyOnPath) {
    Write-Step "done. '$BinName' is on your PATH."
}
elseif ($SkipPathUpdate) {
    Write-Warning "'$InstallDir' is not on your user PATH. Re-run without -SkipPathUpdate or add it manually."
}
else {
    $newPath = if ($userPath) { "$userPath;$InstallDir" } else { $InstallDir }
    [Environment]::SetEnvironmentVariable('Path', $newPath, 'User')
    Write-Step "added '$InstallDir' to your user PATH (open a new shell to pick it up)."
}
