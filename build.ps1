<#
.SYNOPSIS
    Builds, tests, documents, and runs the Evolution Strategies Visualization Rust desktop application.

.DESCRIPTION
    PowerShell helper script for building, testing, linting, generating rustdoc, and running
    the native Rust binary via Cargo. Automatically locates Visual Studio Build Tools
    (vcvars64.bat) on Windows if link.exe is not already on PATH.

.PARAMETER Task
    Action to perform:
      - build-and-run (default): Build the release binary and launch the GUI application
      - build:                   Build the release binary
      - run:                     Launch the application (builds release binary first if missing)
      - test:                    Run the Rust unit and integration test suite
      - clippy:                  Run Clippy lints with warnings denied
      - doc:                     Generate HTML API documentation via cargo doc
      - clean:                   Remove Cargo build artifacts (target/)

.PARAMETER DebugBuild
    Build/run the debug profile instead of the optimized release profile.

.PARAMETER Offline
    Pass --offline to Cargo to use only locally cached crates.

.EXAMPLE
    .\build.ps1
    Builds the release binary and launches the GUI.

.EXAMPLE
    .\build.ps1 test
    Runs all unit and integration tests.

.EXAMPLE
    .\build.ps1 clippy
    Runs Clippy across all targets with -D warnings.
#>
[CmdletBinding()]
param(
    [Parameter(Position = 0)]
    [ValidateSet('build-and-run', 'build', 'run', 'test', 'clippy', 'doc', 'clean')]
    [string]$Task = 'build-and-run',

    [switch]$DebugBuild,

    [switch]$Offline
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

function Ensure-Cargo {
    if (-not (Get-Command cargo.exe -ErrorAction SilentlyContinue)) {
        $cargoBin = Join-Path $env:USERPROFILE '.cargo\bin'
        if (Test-Path (Join-Path $cargoBin 'cargo.exe')) {
            $env:PATH = "$cargoBin;$env:PATH"
        } else {
            throw "Cargo not found. Install the Rust toolchain from https://rustup.rs/ and retry."
        }
    }
}

function Find-VcVars64 {
    if (Get-Command link.exe -ErrorAction SilentlyContinue) {
        return $null
    }

    $candidates = @(
        'C:\Program Files\Microsoft Visual Studio\2022\Enterprise\VC\Auxiliary\Build\vcvars64.bat',
        'C:\Program Files\Microsoft Visual Studio\2022\Professional\VC\Auxiliary\Build\vcvars64.bat',
        'C:\Program Files\Microsoft Visual Studio\2022\Community\VC\Auxiliary\Build\vcvars64.bat',
        'C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvars64.bat',
        'C:\Program Files (x86)\Microsoft Visual Studio\2019\BuildTools\VC\Auxiliary\Build\vcvars64.bat'
    )

    foreach ($path in $candidates) {
        if (Test-Path $path) {
            return $path
        }
    }
    return $null
}

function Invoke-Cargo {
    param(
        [Parameter(Mandatory = $true)]
        [string[]]$CargoArgs
    )

    if ($Offline -and ($CargoArgs -notcontains '--offline')) {
        $CargoArgs = @('--offline') + $CargoArgs
    }

    $vcvars = Find-VcVars64
    Write-Host "Running: cargo $($CargoArgs -join ' ')" -ForegroundColor Cyan

    if ($vcvars) {
        $argLine = ($CargoArgs | ForEach-Object {
            if ($_ -match '\s') { "`"$_`"" } else { $_ }
        }) -join ' '
        & cmd.exe /c "`"$vcvars`" >nul && cargo $argLine"
    } else {
        & cargo @CargoArgs
    }

    if ($LASTEXITCODE -ne 0) {
        throw "Cargo command failed with exit code $LASTEXITCODE."
    }
}

function Get-BinaryPath {
    $profileDir = if ($DebugBuild) { 'debug' } else { 'release' }
    return Join-Path $PSScriptRoot "target\$profileDir\evolution-strategies-visualization.exe"
}

function Start-Application {
    $binPath = Get-BinaryPath
    if (-not (Test-Path $binPath)) {
        Write-Host 'Executable not found. Building project first...' -ForegroundColor Yellow
        $buildArgs = @('build')
        if (-not $DebugBuild) {
            $buildArgs += '--release'
        }
        Invoke-Cargo -CargoArgs $buildArgs
    }

    Write-Host "Launching: $binPath" -ForegroundColor Green
    & $binPath
    if ($LASTEXITCODE -ne 0) {
        throw "Application exited with code $LASTEXITCODE."
    }
}

Push-Location $PSScriptRoot
try {
    Ensure-Cargo

    switch ($Task) {
        'clean' {
            Invoke-Cargo -CargoArgs @('clean')
        }
        'test' {
            Invoke-Cargo -CargoArgs @('test')
        }
        'clippy' {
            Invoke-Cargo -CargoArgs @('clippy', '--all-targets', '--', '-D', 'warnings')
        }
        'doc' {
            Invoke-Cargo -CargoArgs @('doc', '--no-deps')
        }
        'build' {
            $args = @('build')
            if (-not $DebugBuild) {
                $args += '--release'
            }
            Invoke-Cargo -CargoArgs $args
            Write-Host "Build complete: $(Get-BinaryPath)" -ForegroundColor Green
        }
        'run' {
            Start-Application
        }
        'build-and-run' {
            $args = @('build')
            if (-not $DebugBuild) {
                $args += '--release'
            }
            Invoke-Cargo -CargoArgs $args
            Start-Application
        }
    }
}
finally {
    Pop-Location
}
