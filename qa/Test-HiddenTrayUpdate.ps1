# Focused hidden predecessor upgrade gate. Requires calibrated external
# console and first-visible-render recorders on a disposable synthetic VM.
param(
 [Parameter(Mandatory)][ValidateSet('StartupTray','DismissEditor')][string]$Mode,
 [Parameter(Mandatory)][string]$Setup,
 [Parameter(Mandatory)][ValidatePattern('^[a-fA-F0-9]{64}$')][string]$SetupSha256,
 [Parameter(Mandatory)][ValidatePattern('^[a-fA-F0-9]{64}$')][string]$PreviousExeSha256,
 [Parameter(Mandatory)][ValidatePattern('^[a-fA-F0-9]{64}$')][string]$NewExeSha256,
 [Parameter(Mandatory)][ValidateSet('1.5.0')][string]$PreviousVersion,
 [Parameter(Mandatory)][ValidateSet('1.6.0')][string]$NewVersion,
 [Parameter(Mandatory)][string]$ProfileHashManifest,
 [Parameter(Mandatory)][string]$ConsoleObserver,
 [Parameter(Mandatory)][ValidatePattern('^[a-fA-F0-9]{64}$')][string]$ConsoleObserverSha256,
 [Parameter(Mandatory)][string]$RenderObserver,
 [Parameter(Mandatory)][ValidatePattern('^[a-fA-F0-9]{64}$')][string]$RenderObserverSha256,
 [Parameter(Mandatory)][string]$Scratch
)
$ErrorActionPreference='Stop'
function Need($x,$why){if(!$x){throw $why}}
function Sha($p){(Get-FileHash -LiteralPath $p).Hash.ToLowerInvariant()}
function WaitFor([scriptblock]$check,[string]$why,[int]$seconds=30){
 $end=[DateTime]::UtcNow.AddSeconds($seconds)
 do{$v=& $check;if($v){return $v};Start-Sleep -Milliseconds 100}while([DateTime]::UtcNow -lt $end)
 throw $why
}
$bios=Get-ItemProperty HKLM:\HARDWARE\DESCRIPTION\System\BIOS
$win=Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion'
Need ($bios.SystemProductName -eq 'VirtualBox' -and [int]$win.CurrentBuildNumber -ge 22000 -and [Environment]::UserInteractive -and
 !@([Net.NetworkInformation.NetworkInterface]::GetAllNetworkInterfaces()|Where-Object {$_.NetworkInterfaceType -in @('Ethernet','Wireless80211')}).Count) 'Interactive offline Windows 11 guest only.'
$base=Get-Item -LiteralPath $Scratch
Need ($base.PSIsContainer -and !($base.Attributes -band [IO.FileAttributes]::ReparsePoint) -and !@(Get-ChildItem -LiteralPath $base.FullName -Force).Count) 'New empty synthetic scratch folder required.'
$setup=(Get-Item -LiteralPath $Setup).FullName
Need ((Sha $setup) -eq $SetupSha256 -and (Sha $ConsoleObserver) -eq $ConsoleObserverSha256 -and (Sha $RenderObserver) -eq $RenderObserverSha256) 'Fixture hash mismatch.'
$app=Join-Path $env:LOCALAPPDATA 'Programs\TrayPad\TrayPad.exe'
$data=Join-Path $env:APPDATA 'TrayPad'
$receiptPath=Join-Path $env:LOCALAPPDATA 'AppWrap\State\traypad\install-receipt.json'
$receipt=Get-Content -LiteralPath $receiptPath -Raw|ConvertFrom-Json
Need ($receipt.version -eq $PreviousVersion -and $receipt.install_root -ceq ($env:LOCALAPPDATA+'/Programs/TrayPad')) 'Exact historical mixed path/version required.'
$desktop=Join-Path ([Environment]::GetFolderPath('DesktopDirectory')) 'TrayPad.lnk'
$legacyDesktop=Join-Path ([Environment]::GetFolderPath('DesktopDirectory')) 'TrayPad Desktop.lnk'
$start=Join-Path ([Environment]::GetFolderPath('Programs')) 'TrayPad.lnk'
$login=Join-Path ([Environment]::GetFolderPath('Startup')) 'Start TrayPad at login.lnk'
Need (!(Test-Path $desktop) -and !(Test-Path $legacyDesktop) -and (Test-Path $start) -and (Test-Path $login) -and $receipt.shortcut_choices.'desktop:TrayPad Desktop' -eq $false) 'Expected explicit legacy desktop-off/startup-on prior choices.'
$expected=Get-Content -LiteralPath $ProfileHashManifest -Raw|ConvertFrom-Json
function Preserved{
 $names=@('notes.txt','note-2.txt','tabs.txt','zoom.txt','window.txt','topmost.txt','format-1.txt','format-2.txt')
 Need (@(Get-ChildItem -LiteralPath $data -Force).Count -eq $names.Count) 'Unexpected synthetic profile file count.'
 foreach($name in $names){Need ((Sha (Join-Path $data $name)) -eq $expected.$name) "Profile changed: $name"}
}
function StartObserver([string]$script,[string]$label,[string]$extra){
 $folder=Join-Path $base.FullName $label;New-Item -ItemType Directory $folder|Out-Null
 $line='-NoProfile -NonInteractive -File "{0}" -Scratch "{1}" {2}' -f $script,$folder,$extra
 $psi=[Diagnostics.ProcessStartInfo]::new("$env:SystemRoot\System32\WindowsPowerShell\v1.0\powershell.exe",$line);$psi.UseShellExecute=$false;$psi.CreateNoWindow=$true;$psi.RedirectStandardOutput=$true;$psi.RedirectStandardError=$true
 $p=[Diagnostics.Process]::Start($psi);$stdout=$p.StandardOutput.ReadToEndAsync();$stderr=$p.StandardError.ReadToEndAsync()
 $null=WaitFor {if($p.HasExited){throw "$label observer exited before readiness: $($stderr.Result)"};Test-Path -LiteralPath "$folder\ready.json"} "$label observer not ready" 60
 @{process=$p;dir=$folder;label=$label;stdout=$stdout;stderr=$stderr}
}
function StopObserver($o){
 if(!$o.process.HasExited){New-Item -ItemType File -Path "$($o.dir)\stop" -Force|Out-Null}
 Need ($o.process.WaitForExit(60000) -and $o.process.ExitCode -eq 0) "$($o.label) observer failed."
 Get-Content -LiteralPath "$($o.dir)\summary.json" -Raw|ConvertFrom-Json
}
$console=$null;$render=$null
try{
 Preserved
 $prior=& "$PSScriptRoot\Start-HiddenTrayPredecessor.ps1" -Mode $Mode -Exe $app -ExpectedSha256 $PreviousExeSha256 -ProfileHashManifest $ProfileHashManifest
 $oldProc=Get-Process -Id $prior.pid -ErrorAction Stop;$null=$oldProc.Handle
 $console=StartObserver $ConsoleObserver 'console' '-TimeoutSeconds 300'
 $ready=Get-Content -LiteralPath "$($console.dir)\ready.json" -Raw|ConvertFrom-Json
 Need ($ready.hooks -and $ready.baseline_visible -eq 0) 'Console observer not calibrated to clean desktop.'
 $render=StartObserver $RenderObserver 'render' ('-Setup "{0}" -Sha256 {1} -TimeoutSeconds 60 -VisibleSeconds 3' -f $setup,$SetupSha256)
 $clock=[Diagnostics.Stopwatch]::StartNew();$p=Start-Process -FilePath $setup -PassThru;$null=$p.Handle
 Need ($p.WaitForExit(120000) -and $p.ExitCode -eq 0) 'Hidden compatible upgrade failed to auto-close with zero clicks.'
 $clock.Stop()
 Need ($oldProc.WaitForExit(15000)) 'Hidden predecessor did not exit gracefully.'
 $restored=WaitFor {
  $items=@(Get-Process TrayPad -ErrorAction SilentlyContinue)
  if($items.Count -eq 1 -and @([TrayPadFixtureWindows]::RootWindows([uint32]$items[0].Id)).Count -eq 1){$items[0]}
 } 'Exactly one restored application root was not observed.'
 Need ($restored.Id -ne $oldProc.Id -and $restored.Path -ieq $app -and (Sha $restored.Path) -eq $NewExeSha256) 'Restored exact image identity failed.'
 $root=@([TrayPadFixtureWindows]::RootWindows([uint32]$restored.Id))[0];$null=$restored.Handle
 $nextReceipt=Get-Content -LiteralPath $receiptPath -Raw|ConvertFrom-Json
 Need ($nextReceipt.version -eq $NewVersion -and $nextReceipt.previous_version -eq $PreviousVersion -and $nextReceipt.install_root -ceq $receipt.install_root) 'Upgrade version or raw mixed-path receipt changed.'
 Need (!(Test-Path $desktop) -and !(Test-Path $legacyDesktop) -and (Test-Path $start) -and (Test-Path $login) -and $nextReceipt.shortcut_choices.'desktop:TrayPad' -eq $false -and $nextReceipt.shortcut_choices.'start_menu:TrayPad' -eq $true -and 'desktop:TrayPad Desktop' -cnotin $nextReceipt.shortcut_choices.PSObject.Properties.Name -and $nextReceipt.shortcut_choices.'startup:Start TrayPad at login') 'Explicit shortcut choices changed.'
 $entries=@(Get-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*' -ErrorAction SilentlyContinue|Where-Object DisplayName -ceq 'TrayPad')
 Need ($entries.Count -eq 1 -and $entries[0].DisplayVersion -eq $NewVersion) 'Exactly one upgraded registration required.'
 Preserved
 $c=StopObserver $console;$console=$null
 Need ($c.ended -eq 'stop' -and $c.hooks -and !$c.bounded_out -and $c.callback_failures -eq 0 -and $c.baseline_visible -eq 0 -and $c.new_visible -eq 0 -and $c.nonbaseline_show_signals -eq 0) 'Hidden upgrade exposed console/show event or observer incomplete.'
 $r=StopObserver $render;$render=$null
 Need ($r.ended -in @('stop','visible-interval-complete') -and $r.hooks -and !$r.bounded_out -and $r.errors -eq 0 -and $r.process_count -eq 1 -and $r.first_visible_ms -ge 0 -and $r.foreground_samples -gt 0 -and $r.changed_frames -gt 0) 'First-visible renderer observation incomplete.'
 # Verify the new app's actual PMv2 window geometry before the deliberate
 # WM_CLOSE writes the v2 placement. All seven other legacy files remain
 # byte-for-byte unchanged; the legacy placement was unchanged until now.
 $restoredWasVisible=[TrayPadFixtureWindows]::IsWindowVisible($root)
 $profileBeforeClose=@{}
 foreach($name in @('notes.txt','note-2.txt','tabs.txt','zoom.txt','window.txt','topmost.txt','format-1.txt','format-2.txt')){$profileBeforeClose[$name]=Sha (Join-Path $data $name)}
 $priorDpi=[TrayPadFixtureWindows]::SetThreadDpiAwarenessContext([IntPtr]::new(-4))
 Need ($priorDpi -ne [IntPtr]::Zero) 'Cannot inspect physical placement.'
 try{
  $placement=[TrayPadFixtureWindows]::Anchor($root)
  Need ($placement -match '^traypad-window-v2 -?\d+ -?\d+ \d+ \d+ \d+$') 'Restored application is not anchored to current monitor work area.'
  Need ([TrayPadFixtureWindows]::PostMessage($root,0x10,[UIntPtr]::Zero,[IntPtr]::Zero)) 'Exact owned app did not receive normal WM_CLOSE.'
  Need ($restored.WaitForExit(15000) -and $restored.ExitCode -eq 0) 'New app did not exit gracefully.'
  $savedPlacement=(Get-Content -LiteralPath (Join-Path $data 'window.txt') -Raw).Trim()
  Need ($savedPlacement -ceq $placement) 'Intentional placement migration does not match observed anchored geometry.'
  foreach($name in $profileBeforeClose.Keys){if($name -ne 'window.txt'){Need ((Sha (Join-Path $data $name)) -ceq $profileBeforeClose[$name]) "Profile changed on close: $name"}}
  Need (@(Get-ChildItem -LiteralPath $data -Force).Count -eq $profileBeforeClose.Count) 'Unexpected app profile file after graceful close.'
 }finally{[TrayPadFixtureWindows]::SetThreadDpiAwarenessContext($priorDpi)|Out-Null}
 $result=[ordered]@{phase='hidden-upgrade-native-candidate';mode=$Mode;prior=$prior;setup=$SetupSha256;setupPid=$p.Id;setupExit=$p.ExitCode;elapsedMs=$clock.ElapsedMilliseconds;clicks=0;oldPid=$oldProc.Id;oldExited=$true;newPid=$restored.Id;newExe=(Sha $restored.Path);restoredVisible=$restoredWasVisible;profileHashesPreservedBeforeClose=$true;noteAndOtherProfileHashesPreservedAfterClose=$true;placementMigration=$savedPlacement;newAppGracefulExit=$true;explicitShortcutsPreserved=$true;oneEntry=$true;rawInstallRootPreserved=$true;console=$c;render=$r;renderVisualReview='required';settingsRemoval='separate native gate'}
 $result|ConvertTo-Json -Depth 8|Set-Content -LiteralPath "$($base.FullName)\hidden-upgrade-result.json" -Encoding utf8
 $result|ConvertTo-Json -Depth 8
}finally{
 foreach($o in @($console,$render)){
  if($o -and !$o.process.HasExited){if(!(Test-Path "$($o.dir)\stop")){New-Item -ItemType File -Path "$($o.dir)\stop"|Out-Null};$null=$o.process.WaitForExit(20000)}
 }
}
