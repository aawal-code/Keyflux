param(
    [string]$Installer = (Join-Path $PSScriptRoot '../dist/Keystone-Diagnostics-0.1.0-x64.exe'),
    [switch]$ProbeReceiver
)

$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$registry = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\{65935D55-30EE-4C25-84FF-E79BF1F9669A}_is1'
if (Test-Path -LiteralPath $registry) {
    throw 'A Keystone installation is already registered for this user.'
}
$package = (Resolve-Path -LiteralPath $Installer).Path
$destination = Join-Path ([System.IO.Path]::GetTempPath()) "Keystone-test-$([Guid]::NewGuid())"
$uninstall = Join-Path $destination 'unins000.exe'
$desktop = Join-Path $destination 'Keystone.exe'
$diagnostics = Join-Path $destination 'keystone-diagnostics.exe'

try {
    $process = Start-Process -FilePath $package -ArgumentList '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', '/SP-', "/DIR=""$destination""" -WindowStyle Hidden -Wait -PassThru
    if ($process.ExitCode -ne 0) { throw "Installer exited with code $($process.ExitCode)." }
    foreach ($file in @($desktop, $diagnostics, $uninstall)) {
        if (-not (Test-Path -LiteralPath $file -PathType Leaf)) {
            throw "Expected installed file is missing: $file"
        }
    }
    if (-not (Test-Path -LiteralPath $registry)) { throw 'Per-user uninstall registration missing.' }
    if (-not (Test-Path -LiteralPath (Join-Path $destination 'licenses'))) { throw 'Runtime dependency notices missing.' }

    $inventory = (& $diagnostics inspect | Out-String) | ConvertFrom-Json
    if ($LASTEXITCODE -ne 0) { throw 'Installed diagnostics could not enumerate HID.' }
    Write-Output "Installed diagnostics enumerated $(@($inventory).Count) target HID collections."
    if ($ProbeReceiver) {
        & $diagnostics probe-receiver
        if ($LASTEXITCODE -ne 0) { throw 'Installed diagnostics could not read receiver settings.' }
    }
}
finally {
    if (Test-Path -LiteralPath $uninstall -PathType Leaf) {
        $process = Start-Process -FilePath $uninstall -ArgumentList '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART' -WindowStyle Hidden -Wait -PassThru
        if ($process.ExitCode -ne 0) { throw "Uninstaller exited with code $($process.ExitCode)." }
    }
}

if ((Test-Path -LiteralPath $registry) -or (Test-Path -LiteralPath $desktop) -or (Test-Path -LiteralPath $diagnostics)) {
    throw 'The uninstall left application files or per-user registration.'
}
Write-Output 'Per-user installer and uninstaller checks passed.'
