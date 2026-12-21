<#
.SYNOPSIS
    Builds and runs the Evolution Strategies Visualization desktop application.

.DESCRIPTION
    PowerShell helper script for building, testing, generating Javadoc, and running
    the local executable JAR via the included Apache Maven Wrapper (mvnw.cmd).
    Automatically locates an installed JDK 21+ if JAVA_HOME is not yet configured
    in the current shell session.

.PARAMETER Task
    Action to perform:
      - build-and-run (default): Package the executable JAR and launch the application
      - build:                   Clean and package the executable JAR
      - run:                     Launch the packaged JAR (builds it first if missing)
      - test:                    Run the JUnit 5 test suite
      - clean:                   Remove Maven build output (target/)
      - javadoc:                 Generate HTML API documentation

.PARAMETER SkipTests
    Skip running unit tests during build/package tasks.

.PARAMETER Offline
    Run Maven in offline mode (-o) using the local ~/.m2 cache.

.EXAMPLE
    .\build.ps1
    Builds the executable JAR and launches the application.

.EXAMPLE
    .\build.ps1 build -SkipTests
    Builds the executable JAR without running tests.

.EXAMPLE
    .\build.ps1 run
    Runs the already-packaged executable JAR.

.EXAMPLE
    .\build.ps1 test
    Runs the JUnit 5 test suite.
#>
[CmdletBinding()]
param(
    [Parameter(Position = 0)]
    [ValidateSet('build-and-run', 'build', 'run', 'test', 'clean', 'javadoc')]
    [string]$Task = 'build-and-run',

    [switch]$SkipTests,

    [switch]$Offline
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

function Resolve-JdkHome {
    if ($env:JAVA_HOME -and (Test-Path (Join-Path $env:JAVA_HOME 'bin\javac.exe'))) {
        return $env:JAVA_HOME
    }

    $javacCmd = Get-Command javac.exe -ErrorAction SilentlyContinue
    if ($javacCmd) {
        return (Split-Path (Split-Path $javacCmd.Source -Parent) -Parent)
    }

    $searchRoots = @(
        'C:\Program Files\Eclipse Adoptium',
        'C:\Program Files\Java',
        'C:\Program Files\Microsoft',
        'C:\Program Files\Zulu',
        'C:\Program Files\Amazon Corretto',
        'C:\Program Files\BellSoft',
        (Join-Path $env:USERPROFILE '.jdks')
    )

    $candidates = @()
    foreach ($root in $searchRoots) {
        if (Test-Path $root) {
            $dirs = Get-ChildItem -Path $root -Directory -ErrorAction SilentlyContinue
            foreach ($dir in $dirs) {
                if (Test-Path (Join-Path $dir.FullName 'bin\javac.exe')) {
                    $candidates += $dir.FullName
                }
            }
        }
    }

    if ($candidates.Count -gt 0) {
        return ($candidates | Sort-Object -Descending | Select-Object -First 1)
    }

    return $null
}

function Ensure-Java {
    $jdkHome = Resolve-JdkHome
    if (-not $jdkHome) {
        throw "No JDK (javac.exe) found. Install Java 21+ (e.g., 'winget install --exact --id EclipseAdoptium.Temurin.25.JDK') and retry."
    }

    $env:JAVA_HOME = $jdkHome
    $jdkBin = Join-Path $jdkHome 'bin'
    if ($env:PATH -notlike "*$jdkBin*") {
        $env:PATH = "$jdkBin;$env:PATH"
    }

    Write-Host "Using JDK: $jdkHome" -ForegroundColor Cyan
}

function Invoke-Maven {
    param(
        [Parameter(Mandatory = $true)]
        [string[]]$Goals
    )

    $mvnw = Join-Path $PSScriptRoot 'mvnw.cmd'
    if (-not (Test-Path $mvnw)) {
        throw "Maven Wrapper not found at '$mvnw'."
    }

    $mvnArgs = @()
    if ($Offline) {
        $mvnArgs += '-o'
    }
    $mvnArgs += $Goals
    if ($SkipTests -and ($Goals -contains 'package' -or $Goals -contains 'verify')) {
        $mvnArgs += '-DskipTests'
    }

    Write-Host "Running: .\mvnw.cmd $($mvnArgs -join ' ')" -ForegroundColor Cyan
    & $mvnw @mvnArgs
    if ($LASTEXITCODE -ne 0) {
        throw "Maven command failed with exit code $LASTEXITCODE."
    }
}

function Get-RunnableJarPath {
    $targetDir = Join-Path $PSScriptRoot 'target'
    if (-not (Test-Path $targetDir)) {
        return $null
    }

    $jar = Get-ChildItem -Path $targetDir -Filter 'evolution-strategies-visualization-*.jar' -File -ErrorAction SilentlyContinue |
        Where-Object { $_.Name -notlike 'original-*' } |
        Sort-Object LastWriteTime -Descending |
        Select-Object -First 1

    if ($jar) {
        return $jar.FullName
    }
    return $null
}

function Start-Application {
    $jarPath = Get-RunnableJarPath
    if (-not $jarPath) {
        Write-Host 'Executable JAR not found. Building project first...' -ForegroundColor Yellow
        Invoke-Maven -Goals @('clean', 'package')
        $jarPath = Get-RunnableJarPath
        if (-not $jarPath) {
            throw 'Build succeeded, but no executable JAR was found in target\.'
        }
    }

    $javaExe = Join-Path $env:JAVA_HOME 'bin\java.exe'
    Write-Host "Launching: java -jar `"$jarPath`"" -ForegroundColor Green
    & $javaExe -jar $jarPath
    if ($LASTEXITCODE -ne 0) {
        throw "Application exited with code $LASTEXITCODE."
    }
}

Push-Location $PSScriptRoot
try {
    Ensure-Java

    switch ($Task) {
        'clean' {
            Invoke-Maven -Goals @('clean')
        }
        'test' {
            Invoke-Maven -Goals @('test')
        }
        'javadoc' {
            Invoke-Maven -Goals @('javadoc:javadoc')
        }
        'build' {
            Invoke-Maven -Goals @('clean', 'package')
            $jarPath = Get-RunnableJarPath
            if ($jarPath) {
                Write-Host "Build complete: $jarPath" -ForegroundColor Green
            }
        }
        'run' {
            Start-Application
        }
        'build-and-run' {
            Invoke-Maven -Goals @('clean', 'package')
            Start-Application
        }
    }
}
finally {
    Pop-Location
}
