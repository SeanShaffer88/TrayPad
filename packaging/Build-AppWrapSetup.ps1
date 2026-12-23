param(
    [Parameter(Mandatory)][string]$AppWrap,
    [Parameter(Mandatory)][string]$TrayPadExe,
    [Parameter(Mandatory)][string]$SigningKey,
    [Parameter(Mandatory)][string]$OutputDirectory,
    [switch]$QualificationOnly
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
$compiler = (Resolve-Path -LiteralPath $AppWrap).Path
$exe = (Resolve-Path -LiteralPath $TrayPadExe).Path
$key = (Resolve-Path -LiteralPath $SigningKey).Path
$out = (Resolve-Path -LiteralPath $OutputDirectory).Path
$manifest = Join-Path $PSScriptRoot 'TrayPad.toml'
$definition = Get-Content -LiteralPath $manifest -Raw
$runtime = Get-Content -LiteralPath (Join-Path $PSScriptRoot 'AppWrapRuntime.json') -Raw | ConvertFrom-Json
$actualRuntimeHash = (Get-FileHash -LiteralPath $compiler -Algorithm SHA256).Hash.ToLowerInvariant()
if ($runtime.schema_version -ne 1 -or $runtime.runtime_sha256 -notmatch '^[0-9a-f]{64}$' -or
    $runtime.runtime_sha256 -cne $actualRuntimeHash -or
    (Get-Item -LiteralPath $compiler).Length -ne $runtime.runtime_bytes) {
    throw 'AppWrap runtime does not match the reviewed TrayPad packaging pin.'
}
# A not-yet-public runtime pin exists only for the isolated qualification
# package. It must never silently pass through the normal release path.
$source = $runtime.PSObject.Properties['provenance']
$stageOnly = $source -and $source.Value -ceq 'hosted-stage-only'
if ($QualificationOnly) {
    if (!$stageOnly -or $runtime.release_tag -or $runtime.public_msi_url -or $runtime.public_msi_sha256) {
        throw 'QualificationOnly requires a staged-only runtime pin, not a public release record.'
    }
} elseif ($stageOnly -or $runtime.release_tag -cne "v$($runtime.appwrap_version)" -or
    $runtime.public_msi_sha256 -notmatch '^[0-9a-f]{64}$' -or
    $runtime.public_msi_url -cne "https://github.com/SeanShaffer88/AppWrap/releases/download/$($runtime.release_tag)/AppWrap-$($runtime.release_tag)-x64-Setup.msi") {
    throw 'Public AppWrap runtime release provenance is required. Staged bytes are for isolated qualification only.'
}
$sourceExeHash = (Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash.ToLowerInvariant()
$version = [regex]::Match($definition, '(?m)^version = "([0-9]+\.[0-9]+\.[0-9]+)"\r?$').Groups[1].Value
$public = [regex]::Match($definition, '(?m)^trusted_public_keys = \["([0-9a-f]{64})"\]\r?$').Groups[1].Value
if (!$version -or !$public) { throw 'The version or publisher pin is missing.' }

function Invoke-AppWrap([string[]]$Arguments) {
    # Path characters legal on Windows do not include a double quote.
    $line = (@('--cli') + $Arguments | ForEach-Object { '"' + $_ + '"' }) -join ' '
    # The CLI command must not allocate a separate PowerShell/terminal window.
    $psi = [Diagnostics.ProcessStartInfo]::new($compiler, $line)
    $psi.UseShellExecute = $false
    $psi.CreateNoWindow = $true
    $p = [Diagnostics.Process]::Start($psi)
    if (!$p.WaitForExit(120000)) { $p.Kill(); $p.WaitForExit(); throw 'AppWrap timed out.' }
    if ($p.ExitCode) { throw "AppWrap exited with code $($p.ExitCode)." }
}

$setup = Join-Path $out "TrayPad-v$version-x64-Setup.exe"
$buildReceipt = [IO.Path]::ChangeExtension($setup, '.build.json')
if ((Test-Path -LiteralPath $setup) -or (Test-Path -LiteralPath $buildReceipt)) {
    throw 'A Setup or build receipt already exists; use a new output directory.'
}
$stage = Join-Path $out ('payload-' + [guid]::NewGuid().ToString('N'))
[void](New-Item -ItemType Directory -Path $stage)
Copy-Item -LiteralPath $exe -Destination (Join-Path $stage 'TrayPad.exe')
Copy-Item -LiteralPath (Join-Path (Split-Path $PSScriptRoot) 'LICENSE') -Destination $stage
Invoke-AppWrap @('validate', $manifest)
Invoke-AppWrap @('compile', $manifest, '--root', $stage, '--output', $setup, '--runtime', $compiler, '--signing-key', $key, '--key-id', 'traypad-release')
Invoke-AppWrap @('verify', $setup, '--trusted-key', $public)
# AppWrap uses the runtime as an executable prefix and appends its signed payload.
# Verify the exact runtime bytes again in the generated Setup, not just the path given to compile.
$setupHash = (Get-FileHash -LiteralPath $setup -Algorithm SHA256).Hash.ToLowerInvariant()
$bytes = [IO.File]::ReadAllBytes($setup)
if ($bytes.Length -le $runtime.runtime_bytes) { throw 'Setup is missing its signed payload.' }
$sha = [Security.Cryptography.SHA256]::Create()
try {
    $prefixHash = [BitConverter]::ToString($sha.ComputeHash($bytes, 0, [int]$runtime.runtime_bytes)).Replace('-', '').ToLowerInvariant()
} finally { $sha.Dispose() }
if ($prefixHash -cne $runtime.runtime_sha256) { throw 'Setup runtime prefix does not match the reviewed AppWrap bytes.' }
$receipt = Get-Content -LiteralPath $buildReceipt -Raw | ConvertFrom-Json
$payload = @($receipt.inputs | Where-Object { $_.destination -ceq '{app}/TrayPad.exe' })
if ($receipt.app_id -cne 'traypad' -or $receipt.version -cne $version -or
    $receipt.output_sha256 -cne $setupHash -or $receipt.public_key -cne $public -or
    $receipt.key_id -cne 'traypad-release' -or $payload.Count -ne 1 -or
    $payload[0].sha256 -cne $sourceExeHash) {
    throw 'AppWrap receipt does not identify the exact TrayPad payload and publisher.'
}
Get-FileHash -LiteralPath $setup -Algorithm SHA256
