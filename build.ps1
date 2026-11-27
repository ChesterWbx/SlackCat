param(
    [ValidateSet('check', 'debug', 'release')]
    [string]$Mode = 'release',
    [switch]$Run
)

$ErrorActionPreference = 'Stop'

$vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
if (-not (Test-Path -LiteralPath $vswhere)) {
    throw "vswhere.exe not found. Install Visual Studio Build Tools with the C++ workload."
}

$vsPath = & $vswhere -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
if (-not $vsPath) {
    throw "MSVC C++ build tools not found. Install 'Desktop development with C++'."
}

$vcvars = Join-Path $vsPath 'VC\Auxiliary\Build\vcvars64.bat'
if (-not (Test-Path -LiteralPath $vcvars)) {
    throw "vcvars64.bat not found: $vcvars"
}

cmd /c "`"$vcvars`" && set" | ForEach-Object {
    if ($_ -match '^([^=]+)=(.*)$') {
        [System.Environment]::SetEnvironmentVariable($matches[1], $matches[2], 'Process')
    }
}

$cargoBin = Join-Path $env:USERPROFILE '.cargo\bin'
if ($env:Path -notlike "*$cargoBin*") {
    $env:Path = "$cargoBin;$env:Path"
}

$crateDir = Join-Path $PSScriptRoot 'src-tauri'

# Remap build-time paths so the user profile and checkout path
# never get baked into the shipped binary.
# CARGO_ENCODED_RUSTFLAGS uses 0x1f separators, so spaces in paths are safe.
$remapFlags = @(
    "--remap-path-prefix=$env:USERPROFILE=/build/home",
    "--remap-path-prefix=$PSScriptRoot=/build/src"
)
$env:CARGO_ENCODED_RUSTFLAGS = $remapFlags -join ([char]0x1f)

Push-Location $crateDir
$prevEap = $ErrorActionPreference
try {
    $cargoArgs = switch ($Mode) {
        'check' { @('check') }
        'debug' { @('build') }
        'release' { @('build', '--release') }
    }
    # cargo writes progress to stderr; keep Stop mode from treating it as fatal.
    $ErrorActionPreference = 'Continue'
    & cargo @cargoArgs
    $code = $LASTEXITCODE
}
finally {
    $ErrorActionPreference = $prevEap
    Pop-Location
}
if ($code -ne 0) { throw "cargo exited with code $code" }

if ($Mode -ne 'check') {
    $profile = if ($Mode -eq 'debug') { 'debug' } else { 'release' }
    $exe = Join-Path $crateDir "target\$profile\slackcat.exe"

    if (Test-Path -LiteralPath $exe) {
        Write-Host "Built: $exe"
        if ($Run) { Start-Process -FilePath $exe -WindowStyle Hidden }
    }
}
