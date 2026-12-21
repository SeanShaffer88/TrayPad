param(
    [Parameter(Mandatory)][string]$AppWrap,
    [Parameter(Mandatory)][string]$TrayPadExe,
    [Parameter(Mandatory)][string]$SigningKey,
    [Parameter(Mandatory)][string]$OutputDirectory
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
$compiler = (Resolve-Path -LiteralPath $AppWrap).Path
$exe = (Resolve-Path -LiteralPath $TrayPadExe).Path
$key = (Resolve-Path -LiteralPath $SigningKey).Path
$out = (Resolve-Path -LiteralPath $OutputDirectory).Path
$manifest = Join-Path $PSScriptRoot 'TrayPad.toml'
$definition = Get-Content -LiteralPath $manifest -Raw
$version = [regex]::Match($definition, '(?m)^version = "([0-9]+\.[0-9]+\.[0-9]+)"\r?$').Groups[1].Value
$public = [regex]::Match($definition, '(?m)^trusted_public_keys = \["([0-9a-f]{64})"\]\r?$').Groups[1].Value
if (!$version -or !$public) { throw 'The version or publisher pin is missing.' }

function Invoke-AppWrap([string[]]$Arguments) {
    # Path characters legal on Windows do not include a double quote.
    $line = (@('--cli') + $Arguments | ForEach-Object { '"' + $_ + '"' }) -join ' '
    $p = Start-Process -FilePath $compiler -ArgumentList $line -Wait -PassThru -WindowStyle Hidden
    if ($p.ExitCode) { throw "AppWrap exited with code $($p.ExitCode)." }
}

$stage = Join-Path $out ('payload-' + [guid]::NewGuid().ToString('N'))
[void](New-Item -ItemType Directory -Path $stage)
Copy-Item -LiteralPath $exe -Destination (Join-Path $stage 'TrayPad.exe')
Copy-Item -LiteralPath (Join-Path (Split-Path $PSScriptRoot) 'LICENSE') -Destination $stage
$setup = Join-Path $out "TrayPad-v$version-x64-Setup.exe"
Invoke-AppWrap @('validate', $manifest)
Invoke-AppWrap @('compile', $manifest, '--root', $stage, '--output', $setup, '--runtime', $compiler, '--signing-key', $key, '--key-id', 'traypad-release')
Invoke-AppWrap @('verify', $setup, '--trusted-key', $public)
Get-FileHash -LiteralPath $setup -Algorithm SHA256
