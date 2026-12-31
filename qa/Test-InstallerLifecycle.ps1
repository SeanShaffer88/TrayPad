# Qualify the exact TrayPad Setup in a disposable, offline Windows 11 guest.
# Run hidden via a WScript launcher, not out of a visible terminal. The external
# observer/control scripts are hash-pinned fixture media, not installed components.
param([switch]$SettingsRemoval)
$ErrorActionPreference='Stop'
$port=$null;$watch=$null;$guestVerified=$false
function Need($ok,$why){if(!$ok){throw $why}}
function Hash($p){(Get-FileHash -LiteralPath $p).Hash.ToLowerInvariant()}
function Report($o){
 $line='TRAYPAD_SETUP '+($o|ConvertTo-Json -Compress -Depth 8)
 if($script:port -and $script:port.IsOpen){$script:port.WriteLine($line)}
 else{Write-Output $line}
}
function OpenPort{$script:port=[IO.Ports.SerialPort]::new('COM1',115200);$script:port.Open()}
function ClosePort{if($script:port){$script:port.Dispose();$script:port=$null}}
function WaitUntil([int]$seconds,[scriptblock]$condition,$why){
 $deadline=[DateTime]::UtcNow.AddSeconds($seconds)
 do{if(& $condition){return};Start-Sleep -Milliseconds 150}while([DateTime]::UtcNow -lt $deadline)
 throw $why
}
function StartWatch([string]$label,[int]$seconds){
 $dir=Join-Path $scratch ('watch-'+$label);New-Item -ItemType Directory -Path $dir|Out-Null
 $psi=[Diagnostics.ProcessStartInfo]::new("$env:SystemRoot\System32\WindowsPowerShell\v1.0\powershell.exe",('-NoProfile -NonInteractive -File "{0}" -Scratch "{1}" -TimeoutSeconds {2}' -f "$scratch\Watch-InstallerConsoles.ps1",$dir,$seconds))
 $psi.UseShellExecute=$false;$psi.CreateNoWindow=$true;$psi.RedirectStandardOutput=$true;$psi.RedirectStandardError=$true
 $p=[Diagnostics.Process]::Start($psi);$stdout=$p.StandardOutput.ReadToEndAsync();$stderr=$p.StandardError.ReadToEndAsync()
 WaitUntil 60 {if($p.HasExited){throw ('Observer exited early: '+$stderr.Result)};try{(Get-Content -LiteralPath "$dir\ready.json" -Raw -ErrorAction Stop|ConvertFrom-Json).hooks}catch{$false}} "Observer not ready: $label"
 $ready=Get-Content -LiteralPath "$dir\ready.json" -Raw|ConvertFrom-Json
 Need ($ready.hooks -and $ready.baseline_visible -eq 0) 'No initially visible console may be present during qualification.'
 Report @{phase='observer-ready';label=$label;baseline=$ready.baseline_visible}
 @{process=$p;stdout=$stdout;stderr=$stderr;dir=$dir;label=$label}
}
function EndWatch($w,[bool]$visibleExpected){
 if(!(Test-Path -LiteralPath "$($w.dir)\stop")){New-Item -ItemType File -Path "$($w.dir)\stop"|Out-Null}
 Need ($w.process.WaitForExit(25000) -and $w.process.ExitCode -eq 0) "Observer failed: $($w.label)"
 $s=Get-Content -LiteralPath "$($w.dir)\summary.json" -Raw|ConvertFrom-Json
 Need ($s.ended -ceq 'stop' -and $s.hooks -and !$s.bounded_out -and $s.callback_failures -eq 0 -and $s.baseline_visible -eq 0) "Invalid observer run: $($w.label)"
 $rows=@(Get-Content -LiteralPath "$($w.dir)\events.jsonl"|ForEach-Object{$_|ConvertFrom-Json}|Where-Object{!$_.baseline -and ($_.visibility -or $_.event -eq 'hook-show')}|Select-Object utc,event,image,class,title,visibility,cloaked,width,height)
 Need ($rows.Count -le 200) 'Console observation volume too large.'
 Report @{phase='observer-result';label=$w.label;summary=$s;detected=$rows}
 if($visibleExpected){
  Need ($s.new_visible -ge 1 -and @($rows|Where-Object visibility).Count -ge 1) 'Visible control not detected.'
 }else{
  Need ($s.new_visible -eq 0 -and $s.nonbaseline_show_signals -eq 0 -and $rows.Count -eq 0) "Unexpected visible console or show event: $($w.label)"
 }
}
function Entry{@(Get-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*' -ErrorAction SilentlyContinue|Where-Object DisplayName -ceq 'TrayPad')}
function Preserved{foreach($p in $expected.Keys){Need ((Test-Path -LiteralPath $p -PathType Leaf) -and (Hash $p) -ceq $expected[$p]) "Profile preservation failure: $(Split-Path $p -Leaf)"}}
function Removed{(!(Test-Path -LiteralPath $installed) -and !(Test-Path -LiteralPath $login) -and !(Test-Path -LiteralPath $desktop) -and !(Test-Path -LiteralPath $legacyDesktop) -and !(Test-Path -LiteralPath $start) -and @(Entry).Count -eq 0)}
function NormalUninstall{
 $entries=@(Entry)
 Need ($entries.Count -eq 1) 'Expected one registered per-user entry.'
 $m=[regex]::Match($entries[0].UninstallString,'^"([^"]+)"\s+(.+)$')
 $state=Join-Path $env:LOCALAPPDATA 'AppWrap\State\traypad'
 Need ($m.Success -and (Test-Path -LiteralPath $m.Groups[1].Value -PathType Leaf) -and
  (Split-Path $m.Groups[1].Value) -ieq $state -and
  (Split-Path $m.Groups[1].Value -Leaf) -match '^uninstall-[0-9a-f]{32}\.exe$' -and
  $m.Groups[2].Value -ceq '--cli uninstall --app-id traypad --silent') 'Unexpected registered uninstaller location or application ID.'
 $u=Get-Item -LiteralPath $m.Groups[1].Value
 Need (!($u.Attributes -band [IO.FileAttributes]::ReparsePoint) -and (Hash $u.FullName) -ceq $pin.setup) 'Registered uninstaller must be the exact candidate Setup image.'
 Report @{phase='registered-uninstaller-verified';image=$u.Name;hash=(Hash $u.FullName);appId='traypad'}
 # Execute the normal registered command, without a hidden window option or
 # APPWRAP_HEADLESS. The observer, not our launcher flags, proves visibility.
 $p=Start-Process -FilePath $m.Groups[1].Value -ArgumentList $m.Groups[2].Value -PassThru
 Need ($p.WaitForExit(90000) -and $p.ExitCode -eq 0) 'Registered uninstall failed.'
 WaitUntil 20 {Removed} 'TrayPad registration, executable or shortcuts remain.'
 Preserved
}
try{
 $bios=Get-ItemProperty HKLM:\HARDWARE\DESCRIPTION\System\BIOS
 $os=Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion'
 Need ($bios.SystemProductName -ceq 'VirtualBox' -and [int]$os.CurrentBuildNumber -ge 22000 -and [Environment]::UserInteractive) 'Interactive Windows 11 guest only.'
 Need (!@([Net.NetworkInformation.NetworkInterface]::GetAllNetworkInterfaces()|Where-Object {$_.NetworkInterfaceType -in @('Ethernet','Wireless80211')}).Count) 'Remove guest network adapters.'
 $guestVerified=$true
 $pin=Get-Content -LiteralPath "$PSScriptRoot\pins.json" -Raw|ConvertFrom-Json
 $new="$PSScriptRoot\TrayPadFixedSetup.exe";$old="$PSScriptRoot\TrayPadPreviousSetup.exe"
 Need ((Hash $new) -ceq $pin.setup -and (Hash $old) -ceq $pin.previous) 'Installer package pin mismatch.'
 $scratch=Join-Path $env:TEMP ('TrayPad141Lifecycle-'+[guid]::NewGuid().ToString('N'));New-Item -ItemType Directory -Path $scratch|Out-Null
 foreach($name in @('Watch-InstallerConsoles.ps1','Run-ConsoleObserverControl.ps1')){
  $expectedScript=$pin.observer.$name;Need ($expectedScript -match '^[0-9a-f]{64}$' -and (Hash "$PSScriptRoot\$name") -ceq $expectedScript) 'Observer script pin mismatch.'
  Copy-Item -LiteralPath "$PSScriptRoot\$name" -Destination $scratch
  Need ((Hash "$scratch\$name") -ceq $expectedScript) 'Observer local copy mismatch.'
 }
 # Setup processes and scripts execute from a private guest-local directory.
 foreach($name in @('TrayPadFixedSetup.exe','TrayPadPreviousSetup.exe','pins.json','Test-SetupWizard.ps1','Test-TaskbarToggle.ps1')){
  Copy-Item -LiteralPath "$PSScriptRoot\$name" -Destination $scratch
 }
 $new="$scratch\TrayPadFixedSetup.exe";$old="$scratch\TrayPadPreviousSetup.exe"
 Need ((Hash $new) -ceq $pin.setup -and (Hash $old) -ceq $pin.previous) 'Guest-local setup pin mismatch.'
 OpenPort
 foreach($mode in @('Visible','Hidden')){
  $watch=StartWatch ('control-'+$mode) 120
  & "$scratch\Run-ConsoleObserverControl.ps1" -Scratch $watch.dir -Mode $mode
  EndWatch $watch ($mode -eq 'Visible');$watch=$null
 }
 $installed=Join-Path $env:LOCALAPPDATA 'Programs\TrayPad\TrayPad.exe'
 $data=Join-Path $env:APPDATA 'TrayPad'
 $desktop=Join-Path ([Environment]::GetFolderPath('DesktopDirectory')) 'TrayPad.lnk'
 $legacyDesktop=Join-Path ([Environment]::GetFolderPath('DesktopDirectory')) 'TrayPad Desktop.lnk'
 $start=Join-Path ([Environment]::GetFolderPath('Programs')) 'TrayPad.lnk'
 $login=Join-Path ([Environment]::GetFolderPath('Startup')) 'Start TrayPad at login.lnk'
 Need ((Removed) -and !(Test-Path -LiteralPath $data) -and !@(Get-Process TrayPad -ErrorAction SilentlyContinue).Count) 'Fresh synthetic guest required; no prior TrayPad install, profile or process may exist.'
 New-Item -ItemType Directory -Path $data|Out-Null
 $fixtures=@{
  'notes.txt'=("# Synthetic note "+[char]0x00e9+[char]10+"**literal Markdown source**"+[char]10)
  'zoom.txt'='28'
  'window.txt'=("traypad-window-v1 154 132 716 455"+[char]10)
  'note-2.txt'='Synthetic closed note'
  'tabs.txt'=("traypad-tabs-v2"+[char]10+"0 1 1"+[char]10+"0 1 "+[char]10)
  'topmost.txt'=("traypad-topmost-v1 off"+[char]10)
  'format-1.txt'=("traypad-format-v1 md"+[char]10)
  'format-2.txt'=("traypad-format-v1 txt"+[char]10)
 }
 $expected=@{}
 foreach($name in $fixtures.Keys){$p=Join-Path $data $name;[IO.File]::WriteAllText($p,$fixtures[$name],[Text.UTF8Encoding]::new($false));$expected[$p]=Hash $p}
 $watch=StartWatch 'clean-install-and-registered-remove' 300
 ClosePort
 # Run child in the same interactive guest desktop; no displayed console is allocated.
 & "$scratch\Test-SetupWizard.ps1"
 OpenPort
 Need ((Hash $installed) -ceq $pin.exe -and @(Entry).Count -eq 1 -and (Test-Path $login) -and (Test-Path $desktop) -and !(Test-Path $legacyDesktop) -and (Test-Path $start)) 'Fresh GUI installation did not match payload, registration and selected shortcuts.'
 $candidateChoices=(Get-Content -LiteralPath (Join-Path $env:LOCALAPPDATA 'AppWrap\State\traypad\install-receipt.json') -Raw|ConvertFrom-Json).shortcut_choices
 Need ($candidateChoices.'desktop:TrayPad' -eq $true -and $candidateChoices.'start_menu:TrayPad' -eq $true -and 'desktop:TrayPad Desktop' -cnotin $candidateChoices.PSObject.Properties.Name) 'New shortcut choices must use exact independent names.'
 foreach($link in @($desktop,$start)){$candidateLink=(New-Object -ComObject WScript.Shell).CreateShortcut($link);Need ($candidateLink.TargetPath -ieq $installed -and !$candidateLink.Arguments) 'Candidate desktop/start-menu shortcut target mismatch.'}
 $shortcut=(New-Object -ComObject WScript.Shell).CreateShortcut($login)
 Need ($shortcut.TargetPath -ieq $installed -and $shortcut.Arguments -ceq '--tray') 'Login shortcut target/arguments mismatch.'
 Preserved
 $appScratch=Join-Path $scratch 'native-app';New-Item -ItemType Directory -Path $appScratch|Out-Null
 ClosePort
 $runtime=@(& "$scratch\Test-TaskbarToggle.ps1" -Exe $installed -Sha256 $pin.exe -Scratch $appScratch)
 OpenPort
 foreach($record in $runtime){if($record -match '^TRAYPAD_TASKBAR '){$port.WriteLine($record)}}
 Need (($runtime -join ' ') -match '"pass":true') 'Exact installed native app taskbar proof failed.'
 NormalUninstall
 EndWatch $watch $false;$watch=$null
 Report @{phase='clean-install-remove';profileHashesPreserved=$true;startupOptIn=$true}
 # Predecessor intentionally runs outside the new-runtime observation window.
 # It is the version the user reported as flashing, and is not a claimed fix.
 $line='--cli install "'+$old+'" --scope user --silent --no-launch --trusted-key '+$pin.key+' --shortcut "TrayPad Desktop=off" --shortcut "Start TrayPad at login=on" --json'
 $psi=[Diagnostics.ProcessStartInfo]::new($old,$line)
 $psi.UseShellExecute=$false;$psi.CreateNoWindow=$true;$psi.RedirectStandardOutput=$true;$psi.RedirectStandardError=$true
 $p=[Diagnostics.Process]::Start($psi);$so=$p.StandardOutput.ReadToEndAsync();$se=$p.StandardError.ReadToEndAsync()
 Need ($p.WaitForExit(90000) -and $p.ExitCode -eq 0) 'Exact predecessor installation failed.'
 Need ((Hash $installed) -ceq $pin.previous_exe -and @(Entry).Count -eq 1 -and (Test-Path $login) -and
  !(Test-Path $desktop) -and !(Test-Path $legacyDesktop) -and (Test-Path $start)) 'Predecessor identity or explicit shortcut choices mismatch.'
 $oldShortcut=(New-Object -ComObject WScript.Shell).CreateShortcut($login)
 Need ($oldShortcut.TargetPath -ieq $installed -and $oldShortcut.Arguments -ceq '--tray') 'Predecessor startup shortcut mismatch.'
 $oldProcess=Start-Process -FilePath $installed -PassThru
 WaitUntil 25 {$oldProcess.Refresh();!$oldProcess.HasExited -and $oldProcess.MainWindowHandle -ne [IntPtr]::Zero} 'Exact predecessor did not open an actual note window.'
 Need ($oldProcess.Path -ieq $installed -and (Hash $oldProcess.Path) -ceq $pin.previous_exe -and @(Get-Process TrayPad -ErrorAction SilentlyContinue).Count -eq 1) 'Unexpected predecessor process.'
 Preserved
 # Allow any old-runtime transient helper to finish before starting the monitored upgrade.
 Start-Sleep -Seconds 3
 $watch=StartWatch 'ordinary-ui-upgrade-and-remove' 420
 ClosePort
 & "$scratch\Test-SetupWizard.ps1" -Upgrade
 OpenPort
 $current=@(Entry)
 Need ((Hash $installed) -ceq $pin.exe -and $current.Count -eq 1 -and $current[0].DisplayVersion -eq '1.6.0' -and
  (Test-Path $login) -and !(Test-Path $desktop) -and !(Test-Path $legacyDesktop) -and (Test-Path $start)) 'Upgrade identity, version or explicit shortcut choices changed unexpectedly.'
 $candidateChoices=(Get-Content -LiteralPath (Join-Path $env:LOCALAPPDATA 'AppWrap\State\traypad\install-receipt.json') -Raw|ConvertFrom-Json).shortcut_choices
 Need ($candidateChoices.'desktop:TrayPad' -eq $false -and $candidateChoices.'start_menu:TrayPad' -eq $true -and 'desktop:TrayPad Desktop' -cnotin $candidateChoices.PSObject.Properties.Name) 'Upgrade must migrate explicit desktop-off without legacy key.'
 $newShortcut=(New-Object -ComObject WScript.Shell).CreateShortcut($login)
 Need ($newShortcut.TargetPath -ieq $installed -and $newShortcut.Arguments -ceq '--tray') 'Updated startup shortcut mismatch.'
 Need ($oldProcess.WaitForExit(15000)) 'The installed predecessor did not shut down.'
 WaitUntil 25 {$p=@(Get-Process TrayPad -ErrorAction SilentlyContinue);$p.Count -eq 1 -and $p[0].MainWindowHandle -ne [IntPtr]::Zero} 'Exactly one restored TrayPad window was not observed.'
 $restored=@(Get-Process TrayPad -ErrorAction SilentlyContinue)
 Need ($restored.Count -eq 1 -and $restored[0].Id -ne $oldProcess.Id -and $restored[0].Path -ieq $installed -and (Hash $restored[0].Path) -ceq $pin.exe) 'Restored process did not match the exact new executable.'
 Need ($restored[0].CloseMainWindow() -and $restored[0].WaitForExit(15000)) 'Restored app did not exit normally.'
 Preserved
 Report @{phase='ordinary-ui-running-upgrade';from='1.5.0';to='1.6.0';profileHashesPreserved=$true;oneEntry=$true;desktopExplicitOff=$true;startupExplicitOn=$true;oldProcessExited=$true;exactSingleNewProcessRestored=$true}
 if($SettingsRemoval){
  Start-Process 'ms-settings:appsfeatures'
  Report @{phase='settings-removal-ready';note='Use native Windows Installed Apps UI to remove TrayPad; observer still active.'}
  WaitUntil 210 {Removed} 'Native Settings removal did not finish.'
  Preserved
  Report @{phase='settings-removal';profileHashesPreserved=$true;registrationAndShortcutsGone=$true}
 }else{NormalUninstall}
 EndWatch $watch $false;$watch=$null
 Report @{phase='PASS';setup=$pin.setup;exe=$pin.exe;build=$os.CurrentBuildNumber;profileFiles=$expected.Count;settingsRemoval=[bool]$SettingsRemoval;observedConsoleWindows=0}
}catch{
 if($guestVerified){if(!$port){OpenPort};Report @{phase='ERROR';detail=$_.Exception.Message;line=$_.InvocationInfo.ScriptLineNumber}}
 throw
}finally{
 if($watch -and !$watch.process.HasExited){
  if(!(Test-Path -LiteralPath "$($watch.dir)\stop")){New-Item -ItemType File -Path "$($watch.dir)\stop"|Out-Null}
  $null=$watch.process.WaitForExit(15000)
 }
 ClosePort
}
