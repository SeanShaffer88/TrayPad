# Read-only native guest shortcut state evidence. No shortcut creation/deletion.
param(
 [Parameter(Mandatory)][ValidateSet('DesktopOn','DesktopOff','LegacyForeignOff','NewForeignOn','LegacyCustomizedOn','NewForeignOff')][string]$Case,
 [Parameter(Mandatory)][ValidateSet('Before','After','AfterRemoval')][string]$Phase,
 [Parameter(Mandatory)][string]$Scratch,
 [Parameter(Mandatory)][ValidatePattern('^[0-9a-fA-F]{64}$')][string]$PreviousExeSha256,
 [Parameter(Mandatory)][ValidatePattern('^[0-9a-fA-F]{64}$')][string]$NewExeSha256,
 [Parameter(Mandatory)][string]$ForeignTarget,
 [string]$BeforeReceipt,
 [ValidatePattern('^[0-9a-fA-F]{64}$')][string]$BeforeReceiptSha256
)
Set-StrictMode -Version Latest
$ErrorActionPreference='Stop'
function Need($ok,[string]$why){if(!$ok){throw $why}}
function Ordinary([string]$path,[switch]$Directory){
 $i=Get-Item -LiteralPath $path -Force
 Need ($i.PSIsContainer -eq [bool]$Directory -and !($i.Attributes -band [IO.FileAttributes]::ReparsePoint)) 'Nonordinary fixture path.'
 $d=if($i.PSIsContainer){$i}else{$i.Directory}
 while($null -ne $d){Need (!($d.Attributes -band [IO.FileAttributes]::ReparsePoint)) 'Reparse fixture ancestor.';$d=$d.Parent}
 $i
}
function Sha([string]$path){$i=Ordinary $path;(Get-FileHash -LiteralPath $i.FullName -Algorithm SHA256).Hash.ToLowerInvariant()}
function StableShortcut([string]$Path){
 if(!(Test-Path -LiteralPath $Path)){return [ordered]@{exists=$false}}
 $i=Ordinary $Path;$hash=Sha $i.FullName
 # Read an existing .lnk only. Do not call Save or create a new shortcut.
 $l=(New-Object -ComObject WScript.Shell).CreateShortcut($i.FullName)
 Need ((Sha $i.FullName) -ceq $hash) 'Shortcut changed during inspection.'
 [ordered]@{exists=$true;sha256=$hash;target=[string]$l.TargetPath;arguments=[string]$l.Arguments;workingDirectory=[string]$l.WorkingDirectory;icon=[string]$l.IconLocation}
}
function Same($a,$b){(ConvertTo-Json $a -Depth 5 -Compress) -ceq (ConvertTo-Json $b -Depth 5 -Compress)}
function IsOwned($link){$link.exists -and $link.target -ieq $installed -and !$link.arguments}
function IsForeign($link){$link.exists -and $link.target -ieq $foreign.FullName}
function WriteNew([string]$file,$data){
 $bytes=[Text.UTF8Encoding]::new($false).GetBytes(($data|ConvertTo-Json -Depth 8));$f=[IO.File]::Open($file,[IO.FileMode]::CreateNew,[IO.FileAccess]::Write,[IO.FileShare]::None)
 try{$f.Write($bytes,0,$bytes.Length);$f.Flush()}finally{$f.Dispose()}
}
# R3 strict guest precondition, and only a synthetic explicit scratch.
$bios=Get-ItemProperty HKLM:\HARDWARE\DESCRIPTION\System\BIOS
$win=Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion'
Need ($bios.SystemProductName -ceq 'VirtualBox' -and [int]$win.CurrentBuildNumber -ge 22000 -and [Environment]::UserInteractive) 'Interactive Windows 11 VirtualBox guest only.'
Need (!@([Net.NetworkInformation.NetworkInterface]::GetAllNetworkInterfaces()|Where-Object NetworkInterfaceType -ne 'Loopback').Count) 'Every nonloopback interface must be absent.'
Need ('COM1' -cin [IO.Ports.SerialPort]::GetPortNames()) 'COM1 required.'
$port=[IO.Ports.SerialPort]::new('COM1',115200)
try{$port.WriteTimeout=3000;$port.Open();$port.WriteLine('TRAYPAD_SHORTCUT_ADMISSION '+(@{build=$win.CurrentBuildNumber;nonLoopbackInterfaces=0;com1=$true}|ConvertTo-Json -Compress))}finally{$port.Dispose()}
$dir=Ordinary $Scratch -Directory
$foreign=Ordinary $ForeignTarget
Need ($foreign.FullName.StartsWith($dir.FullName.TrimEnd('\')+'\',[StringComparison]::OrdinalIgnoreCase)) 'Foreign target must be owned synthetic scratch file.'
$installed=Join-Path $env:LOCALAPPDATA 'Programs\TrayPad\TrayPad.exe'
$receiptPath=Join-Path $env:LOCALAPPDATA 'AppWrap\State\traypad\install-receipt.json'
$desktop=Join-Path ([Environment]::GetFolderPath('DesktopDirectory')) 'TrayPad.lnk'
$legacy=Join-Path ([Environment]::GetFolderPath('DesktopDirectory')) 'TrayPad Desktop.lnk'
$start=Join-Path ([Environment]::GetFolderPath('Programs')) 'TrayPad.lnk'
$login=Join-Path ([Environment]::GetFolderPath('Startup')) 'Start TrayPad at login.lnk'
$links=[ordered]@{desktop=StableShortcut $desktop;legacy=StableShortcut $legacy;start=StableShortcut $start;startup=StableShortcut $login}
$entries=@(Get-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*' -ErrorAction SilentlyContinue|Where-Object DisplayName -ceq 'TrayPad')
$before=$null
if($Phase -ne 'Before'){
 Need ($BeforeReceipt -and $BeforeReceiptSha256) 'Before evidence and independently reviewed hash required.'
 $prior=Ordinary $BeforeReceipt;Need ($prior.FullName.StartsWith($dir.FullName.TrimEnd('\')+'\',[StringComparison]::OrdinalIgnoreCase) -and (Sha $prior.FullName) -ceq $BeforeReceiptSha256.ToLowerInvariant()) 'Before evidence path/hash differs.'
 $before=Get-Content -LiteralPath $prior.FullName -Raw|ConvertFrom-Json
 Need ($before.case -ceq $Case -and $before.phase -ceq 'Before' -and $before.foreignTargetSha256 -ceq (Sha $foreign.FullName) -and $before.previousExeSha256 -ceq $PreviousExeSha256.ToLowerInvariant() -and $before.newExeSha256 -ceq $NewExeSha256.ToLowerInvariant()) 'Before evidence identity differs.'
}
$on=$Case -in @('DesktopOn','NewForeignOn','LegacyCustomizedOn')
$refusal=$Case -in @('NewForeignOn','LegacyCustomizedOn')
$receipt=$null;$appHash=$null;$receiptHash=$null
if($Phase -ne 'AfterRemoval'){
 $appHash=Sha $installed;$receiptHash=Sha $receiptPath;$receipt=Get-Content -LiteralPath $receiptPath -Raw|ConvertFrom-Json
 $version=if($Phase -eq 'Before' -or $refusal){'1.5.0'}else{'1.6.0'}
 $expectedExe=if($version -eq '1.5.0'){$PreviousExeSha256}else{$NewExeSha256}
 Need ($appHash -ceq $expectedExe.ToLowerInvariant() -and $receipt.version -ceq $version -and $entries.Count -eq 1 -and $entries[0].DisplayVersion -ceq $version) 'Installed version/payload/registration differs.'
 Need ((IsOwned $links.start) -and $links.startup.exists -and $links.startup.target -ieq $installed -and $links.startup.arguments -ceq '--tray') 'Start Menu or startup link differs.'
 if($version -eq '1.5.0'){
  Need ($receipt.shortcut_choices.'desktop:TrayPad Desktop' -eq $on -and $receipt.shortcut_choices.'start_menu:TrayPad' -eq $true -and $receipt.shortcut_choices.'startup:Start TrayPad at login' -eq $true) 'Exact predecessor stored choices differ.'
 }else{
  Need ($receipt.previous_version -ceq '1.5.0' -and $receipt.shortcut_choices.'desktop:TrayPad' -eq $on -and $receipt.shortcut_choices.'start_menu:TrayPad' -eq $true -and $receipt.shortcut_choices.'startup:Start TrayPad at login' -eq $true -and 'desktop:TrayPad Desktop' -cnotin $receipt.shortcut_choices.PSObject.Properties.Name) 'Stored migrated choices differ.'
 }
}
if($Phase -eq 'Before'){
 switch($Case){
  DesktopOn {Need ((IsOwned $links.legacy) -and !$links.desktop.exists) 'Expected old owned Desktop only.'}
  DesktopOff {Need (!$links.legacy.exists -and !$links.desktop.exists) 'Expected both Desktop paths absent.'}
  LegacyForeignOff {Need ((IsForeign $links.legacy) -and !$links.desktop.exists) 'Expected synthetic foreign legacy link.'}
  NewForeignOn {Need ((IsOwned $links.legacy) -and (IsForeign $links.desktop)) 'Expected new foreign collision and old owned link.'}
  LegacyCustomizedOn {Need ((IsForeign $links.legacy) -and !$links.desktop.exists) 'Expected customized old link.'}
  NewForeignOff {Need (!$links.legacy.exists -and (IsForeign $links.desktop)) 'Expected new foreign link while choice off.'}
 }
}elseif($Phase -eq 'After'){
 if($refusal){Need ($receiptHash -ceq $before.receiptSha256 -and $appHash -ceq $before.appSha256 -and (Same $links $before.links)) 'Refused migration mutated prior bytes or shortcut state.'}
 else{
  Need ($receipt.install_root -ceq $before.installRoot) 'Installed root changed.'
  switch($Case){
   DesktopOn {Need ((IsOwned $links.desktop) -and !$links.legacy.exists) 'Owned old link not migrated exactly.'}
   DesktopOff {Need (!$links.desktop.exists -and !$links.legacy.exists) 'Desktop off not preserved.'}
   LegacyForeignOff {Need (!$links.desktop.exists -and (IsForeign $links.legacy) -and (Same $links.legacy $before.links.legacy)) 'Foreign legacy link changed or new Desktop added.'}
   NewForeignOff {Need (!$links.legacy.exists -and (IsForeign $links.desktop) -and (Same $links.desktop $before.links.desktop)) 'Foreign new link changed.'}
  }
 }
}else{
 Need (!$refusal -and !(Test-Path -LiteralPath $installed) -and $entries.Count -eq 0 -and !$links.start.exists -and !$links.startup.exists) 'Uninstall state differs or refusal scenario not removable.'
 switch($Case){
  LegacyForeignOff {Need (!$links.desktop.exists -and (Same $links.legacy $before.links.legacy)) 'Uninstall removed/changed foreign legacy link.'}
  NewForeignOff {Need (!$links.legacy.exists -and (Same $links.desktop $before.links.desktop)) 'Uninstall removed/changed foreign new link.'}
  default {Need (!$links.desktop.exists -and !$links.legacy.exists) 'Owned links remain after uninstall.'}
 }
}
$result=[ordered]@{case=$Case;phase=$Phase;classification='READ_ONLY_NATIVE_SHORTCUT_STATE_ONLY';previousExeSha256=$PreviousExeSha256.ToLowerInvariant();newExeSha256=$NewExeSha256.ToLowerInvariant();appSha256=$appHash;receiptSha256=$receiptHash;installRoot=if($receipt){$receipt.install_root}else{$null};foreignTargetSha256=Sha $foreign.FullName;links=$links;entryCount=$entries.Count;processExitOrActualInstallerOutcomeVerified=$false}
WriteNew (Join-Path $dir.FullName ("shortcut-{0}-{1}.json" -f $Case,$Phase)) $result