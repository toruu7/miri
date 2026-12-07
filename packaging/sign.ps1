<#
.SYNOPSIS
  Authenticode-sign release binaries with your own code-signing certificate.

.DESCRIPTION
  Reads a base64 .pfx from $env:SIGN_CERT_PFX_BASE64 and its password from
  $env:SIGN_CERT_PASSWORD (or pass -PfxPath / -Password locally), signs every file with
  SHA-256 and an RFC 3161 timestamp, then verifies the signatures. The certificate itself is
  never written anywhere except a temp file that is deleted afterwards.

.EXAMPLE
  ./packaging/sign.ps1 -Files target/release/cat-overlay.exe, target/release/cat-designer.exe -PfxPath C:\certs\me.pfx -Password (Read-Host -AsSecureString)
#>
param(
    [Parameter(Mandatory)] [string[]] $Files,
    [string] $PfxPath,
    [SecureString] $Password,
    [string] $TimestampUrl = 'http://timestamp.digicert.com'
)
$ErrorActionPreference = 'Stop'

$signtool = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\*\x64\signtool.exe" -ErrorAction SilentlyContinue |
    Sort-Object FullName -Descending | Select-Object -First 1
if (-not $signtool) { throw 'signtool.exe not found (install the Windows SDK).' }

$tempPfx = $null
if (-not $PfxPath) {
    if (-not $env:SIGN_CERT_PFX_BASE64) { throw 'Provide -PfxPath or SIGN_CERT_PFX_BASE64.' }
    $tempPfx = Join-Path ([IO.Path]::GetTempPath()) ("sign-" + [Guid]::NewGuid() + '.pfx')
    [IO.File]::WriteAllBytes($tempPfx, [Convert]::FromBase64String($env:SIGN_CERT_PFX_BASE64))
    $PfxPath = $tempPfx
}
$plain = if ($Password) {
    [Runtime.InteropServices.Marshal]::PtrToStringUni([Runtime.InteropServices.Marshal]::SecureStringToGlobalAllocUnicode($Password))
} else { $env:SIGN_CERT_PASSWORD }

try {
    foreach ($f in $Files) {
        & $signtool.FullName sign /fd SHA256 /td SHA256 /tr $TimestampUrl /f $PfxPath /p $plain $f
        if ($LASTEXITCODE -ne 0) { throw "signing failed: $f" }
        & $signtool.FullName verify /pa $f
        if ($LASTEXITCODE -ne 0) { throw "verification failed: $f" }
    }
} finally {
    if ($tempPfx) { Remove-Item $tempPfx -Force -ErrorAction SilentlyContinue }
}
