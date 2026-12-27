param(
    [string]$Compiler = "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe"
)

$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$project = Split-Path -Parent $PSScriptRoot
$targetTriple = 'x86_64-pc-windows-msvc'
if (-not (Test-Path -LiteralPath $Compiler -PathType Leaf)) {
    throw "Inno Setup compiler unavailable at $Compiler. Pass its path with -Compiler."
}

Push-Location -LiteralPath $project
try {
    $originalRustFlags = $env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS
    try {
        $env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS = "$originalRustFlags -C target-feature=+crt-static".Trim()
        cargo build --locked --release --target $targetTriple
        if ($LASTEXITCODE -ne 0) { throw 'Keystone build failed.' }
    }
    finally {
        $env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS = $originalRustFlags
    }

    $packages = (cargo metadata --locked --format-version 1 --filter-platform $targetTriple | ConvertFrom-Json).packages
    if ($LASTEXITCODE -ne 0) { throw 'Cargo metadata failed.' }
    $dependencyIds = @(cargo tree --locked --target $targetTriple --edges normal --prefix none --format '{p}' |
        ForEach-Object { if ($_ -match '^([\w-]+) v([^ ]+)') { "$($Matches[1])-$($Matches[2])" } })
    if ($LASTEXITCODE -ne 0) { throw 'Cargo dependency listing failed.' }

    $licenseRoot = Join-Path $project 'dist/licenses'
    foreach ($package in $packages | Where-Object source -Like 'registry+*') {
        $name = "$($package.name)-$($package.version)"
        if ($name -notin $dependencyIds) { continue }
        $destination = Join-Path $licenseRoot $name
        New-Item -ItemType Directory -Path $destination -Force | Out-Null
        $source = Split-Path -Parent $package.manifest_path
        $notices = @(Get-ChildItem -LiteralPath $source -Force | Where-Object Name -Match '^(licen[cs]e|copying|notice|copyright)')
        foreach ($notice in $notices) {
            Copy-Item -LiteralPath $notice.FullName -Destination $destination -Recurse -Force
        }
        if ($package.license_file) {
            $licenseFile = Join-Path $source $package.license_file
            if (Test-Path -LiteralPath $licenseFile -PathType Leaf) {
                Copy-Item -LiteralPath $licenseFile -Destination $destination -Force
            }
        }
        if (@(Get-ChildItem -LiteralPath $destination | Where-Object Name -ne 'package.txt').Count -eq 0) {
            $family = $package.name -replace '^lyon_.+$', 'lyon'
            $supplement = Join-Path $PSScriptRoot "supplemental-licenses/$family"
            if (-not (Test-Path -LiteralPath $supplement -PathType Container)) {
                throw "No license text found for $name."
            }
            Get-ChildItem -LiteralPath $supplement -File |
                Copy-Item -Destination $destination -Force
        }
        @("Package: $name", "License: $($package.license)", "Repository: $($package.repository)") |
            Set-Content -LiteralPath (Join-Path $destination 'package.txt') -Encoding UTF8
    }

    & $Compiler /Q (Join-Path $PSScriptRoot 'keystone.iss')
    if ($LASTEXITCODE -ne 0) { throw 'Inno Setup build failed.' }
}
finally {
    Pop-Location
}
