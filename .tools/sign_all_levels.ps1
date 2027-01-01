param([SecureString]$StorePassword, [SecureString]$KeyPassword, [ValidatePattern('^\d+\.\d+\.\d+$')][string]$Version = '3.0.15', [switch]$Production)
$ErrorActionPreference = 'Stop'
if ($null -eq $StorePassword) { throw 'Historical test keystore password required. Certificate rotation forbidden.' }
if ($null -eq $KeyPassword) { $KeyPassword = $StorePassword }
$env:JAVA_HOME = 'C:\Users\Public\SpyMouseReverseTools\jdk-21.0.12.1+1'
$root = Split-Path $PSScriptRoot -Parent
$outputDir = Join-Path $root 'artifacts'
$output = Join-Path $outputDir "spy-mouse-$Version-test.apk"
$candidate = Join-Path $outputDir "spy-mouse-$Version-test-signing-candidate.apk"
$apksigner = 'C:\Android\Sdk\build-tools\34.0.0\apksigner.bat'
$keystore = 'C:\Users\Public\SpyMouseReverseTools\spymouse-test.keystore'
$expected = '556D36ECAECA46AF333E5F558AECDF00C2988627520CC8A4E02123E49FC8351F'
$alias = 'spymouse-test'
$unsigned = Join-Path $outputDir "spy-mouse-$Version-test-unsigned.apk"
if ($Production) {
    $alias = 'spymouse-release'
    $keystore = 'C:/Users/Public/SpyMouseReverseTools/spymouse-release.keystore'
    $expected = '630FA0CABC9EEE7B64F92327D8BACB22AD773666CC398624ECBD4A2654B10ED5'
    $output = Join-Path $outputDir "spy-mouse-$Version.apk"
    $candidate = Join-Path $outputDir "spy-mouse-$Version-signing-candidate.apk"
    $unsigned = Join-Path $outputDir "spy-mouse-$Version-unsigned.apk"
}
if (Test-Path -LiteralPath $output) { throw 'Existing signed release must not be overwritten' }
if (!(Test-Path -LiteralPath $unsigned -PathType Leaf)) { throw 'Unsigned APK is missing; finish building before signing' }
$storePtr = [Runtime.InteropServices.Marshal]::SecureStringToBSTR($StorePassword)
$keyPtr = [Runtime.InteropServices.Marshal]::SecureStringToBSTR($KeyPassword)
try {
    $env:SPYMOUSE_TEST_SIGN_PASSWORD = [Runtime.InteropServices.Marshal]::PtrToStringBSTR($storePtr)
    $env:SPYMOUSE_TEST_KEY_PASSWORD = [Runtime.InteropServices.Marshal]::PtrToStringBSTR($keyPtr)
    $certificate = & "$env:JAVA_HOME\bin\keytool.exe" -exportcert -rfc -alias $alias -keystore $keystore -storepass:env SPYMOUSE_TEST_SIGN_PASSWORD
    if ($LASTEXITCODE -ne 0) { throw 'Cannot open historical test certificate' }
    $base64 = (($certificate -join '') -replace '-----BEGIN CERTIFICATE-----|-----END CERTIFICATE-----|\s', '')
    $sha = [Security.Cryptography.SHA256]::Create()
    try { $digest = ([BitConverter]::ToString($sha.ComputeHash([Convert]::FromBase64String($base64)))).Replace('-', '') } finally { $sha.Dispose() }
    if ($digest -ne $expected) { throw 'Certificate mismatch; signing refused' }
    & $apksigner sign --ks $keystore --ks-key-alias $alias --ks-pass env:SPYMOUSE_TEST_SIGN_PASSWORD --key-pass env:SPYMOUSE_TEST_KEY_PASSWORD --out $candidate $unsigned
    if ($LASTEXITCODE -ne 0) { throw 'Signing failed' }
    $verification = & $apksigner verify --verbose --print-certs $candidate
    if ($LASTEXITCODE -ne 0 -or ($verification -join "`n") -notmatch "(?i)certificate SHA-256 digest: $expected") { throw 'APK certificate verification failed; do not install candidate' }
    Move-Item -LiteralPath $candidate -Destination $output
    $verification
    Get-FileHash -LiteralPath $output -Algorithm SHA256
} finally {
    [Runtime.InteropServices.Marshal]::ZeroFreeBSTR($storePtr)
    [Runtime.InteropServices.Marshal]::ZeroFreeBSTR($keyPtr)
    Remove-Item Env:SPYMOUSE_TEST_SIGN_PASSWORD, Env:SPYMOUSE_TEST_KEY_PASSWORD -ErrorAction SilentlyContinue
}
