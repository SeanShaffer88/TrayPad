# Guest-only exact Setup wizard qualification. The caller starts a calibrated native
# console observer and checks the receipt separately; this script drives real GUI controls.
param([switch]$Upgrade)
$ErrorActionPreference='Stop'
$bios=Get-ItemProperty 'HKLM:\HARDWARE\DESCRIPTION\System\BIOS'
$win=Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion'
if($bios.SystemProductName -cne 'VirtualBox' -or [int]$win.CurrentBuildNumber -lt 22000 -or
   ![Environment]::UserInteractive -or
   @([Net.NetworkInformation.NetworkInterface]::GetAllNetworkInterfaces()|Where-Object {$_.NetworkInterfaceType -in @('Ethernet','Wireless80211')}).Count){throw 'Interactive offline Windows 11 VirtualBox guest only.'}
$port=[IO.Ports.SerialPort]::new('COM1',115200);$port.Open()
function Report($x){$port.WriteLine('WIZARD '+($x|ConvertTo-Json -Compress -Depth 5))}
function Check($condition,$message){if(!$condition){throw $message}}
function WaitFor([scriptblock]$work,$message){
 for($i=0;$i-lt 125;$i++){$result=& $work;if($result){return $result};Start-Sleep -Milliseconds 350}
 throw $message
}
try {
 Add-Type -AssemblyName UIAutomationClient,UIAutomationTypes
 if(!('WizardMouse' -as [type])){Add-Type @'
using System;
using System.Runtime.InteropServices;
public static class WizardMouse {
 [DllImport("user32")] public static extern bool SetCursorPos(int x,int y);
 [DllImport("user32")] public static extern void mouse_event(uint f,uint x,uint y,uint data,UIntPtr extra);
 public static void Click(int x,int y) {
  SetCursorPos(x,y); System.Threading.Thread.Sleep(85); mouse_event(2,0,0,0,UIntPtr.Zero); System.Threading.Thread.Sleep(75); mouse_event(4,0,0,0,UIntPtr.Zero);
 }
}
'@
 }
 $bios=Get-ItemProperty 'HKLM:\HARDWARE\DESCRIPTION\System\BIOS'
 $win=Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion'
 Check ($bios.SystemProductName-ceq'VirtualBox' -and [int]$win.CurrentBuildNumber-ge22000) 'Not a Windows 11 guest'
 Check (-not ([Net.NetworkInformation.NetworkInterface]::GetAllNetworkInterfaces()|Where-Object {$_.NetworkInterfaceType-ne'Loopback' -and $_.OperationalStatus-eq'Up'})) 'Guest unexpectedly has network'
 $pin=Get-Content "$PSScriptRoot\pins.json" -Raw | ConvertFrom-Json
 $setup="$PSScriptRoot\TrayPadFixedSetup.exe"
 Check ((Get-FileHash $setup).Hash-ieq$pin.setup) 'EXE hash mismatch'
 $root="$env:LOCALAPPDATA\Programs\TrayPad"
 $startup=Join-Path ([Environment]::GetFolderPath('Startup')) 'Start TrayPad at login.lnk'
 if($Upgrade){
  Check ((Get-FileHash "$root\TrayPad.exe").Hash -ieq $pin.previous_exe) 'Upgrade requires the exact predecessor.'
 }else{Check (!(Test-Path $root) -and !(Test-Path $startup)) 'Guest is not clean'}
 function StartWizard{
  $script:p=Start-Process -FilePath $setup -PassThru
  $script:window=WaitFor {
    $condition=New-Object System.Windows.Automation.PropertyCondition([System.Windows.Automation.AutomationElement]::ProcessIdProperty,[int]$p.Id)
    [System.Windows.Automation.AutomationElement]::RootElement.FindFirst([System.Windows.Automation.TreeScope]::Children,$condition)
  } 'Setup native window not found'
 }
 function Find($name,[string]$kind){
  $condition=New-Object System.Windows.Automation.PropertyCondition([System.Windows.Automation.AutomationElement]::ControlTypeProperty,[System.Windows.Automation.ControlType]::$kind)
  $nodes=$window.FindAll([System.Windows.Automation.TreeScope]::Descendants,$condition)
  foreach($e in $nodes){if($e.Current.Name -like $name -and !$e.Current.IsOffscreen){return $e}}
 }
 function Ctl($name,[string]$kind){ WaitFor { Find $name $kind } "Missing visible $kind $name" }
 function Press($e){
   $r=$e.Current.BoundingRectangle;$b=$window.Current.BoundingRectangle
   Check ($r.Width-gt 0 -and $r.Height-gt 0 -and $r.Left-ge$b.Left -and $r.Top-ge$b.Top -and $r.Right-le$b.Right -and $r.Bottom-le$b.Bottom) 'Control falls outside window bounds'
   [WizardMouse]::Click([int]($r.Left+$r.Width/2),[int]($r.Top+$r.Height/2))
   Start-Sleep -Milliseconds 230
 }
 function Stage($name,$button) {
   $e=Ctl $button 'Button'; $r=$e.Current.BoundingRectangle; $b=$window.Current.BoundingRectangle
   $exit=Ctl 'Exit Setup' 'Button';$er=$exit.Current.BoundingRectangle
   Check ($er.Top -lt ($b.Top+60) -and $er.Right -ge ($b.Right-45)) 'Exit is not top right'
   Check ([Math]::Abs($r.Bottom-$base.ButtonBottom)-le2 -and [Math]::Abs($r.Right-$base.ButtonRight)-le2) 'Action moved across stages'
   Check ([Math]::Abs($b.Width-$base.Width)-le1 -and [Math]::Abs($b.Height-$base.Height)-le1 -and [Math]::Abs($b.Left-$base.Left)-le1 -and [Math]::Abs($b.Top-$base.Top)-le1) 'Window moved or resized across stages'
   Report @{phase=$name;window=@([int]$b.Left,[int]$b.Top,[int]$b.Width,[int]$b.Height);action=@([int]$r.Right,[int]$r.Bottom);exitVisible=$true}
   $e
 }
 if($Upgrade){
  StartWizard
  # Ordinary same-identity upgrade moves directly to progress.
  # A review/error screen cannot satisfy the Finish and exact payload gate.
  $finish=Ctl 'Finish' 'Button'
  Press $finish
  Check ($p.WaitForExit(15000) -and $p.ExitCode -eq 0) 'Upgrade Finish did not close successfully'
  Check ((Get-FileHash "$root\TrayPad.exe").Hash -ieq $pin.exe) 'Native UI upgrade did not install exact payload'
  Report @{phase='upgrade-ui-success';verifiedExecutable=$true;os=$win.CurrentBuildNumber}
  return
 }
 StartWizard
 $exit=Ctl 'Exit Setup' 'Button'
 Press $exit
 Check ($p.WaitForExit(5000) -and !(Test-Path $root)) 'Exit failed or modified the install path'
 Report @{phase='top-right-exit';closed=$true;untouched=$true}
 StartWizard
 $e=Ctl 'Next' 'Button';$r=$e.Current.BoundingRectangle;$b=$window.Current.BoundingRectangle
 $base=@{ButtonBottom=$r.Bottom;ButtonRight=$r.Right;Width=$b.Width;Height=$b.Height;Left=$b.Left;Top=$b.Top}
 Press (Stage 'welcome' 'Next')
 Press (Stage 'license' 'Continue')
 Press (Stage 'components' 'Next')
 $null=Ctl '*Start TrayPad at login*' 'CheckBox'
 $loc=Stage 'location' 'Next'
 $launch=Ctl 'Launch TrayPad after installation' 'CheckBox'
 $check=Ctl '*Start TrayPad at login*' 'CheckBox'
 $toggle=[System.Windows.Automation.TogglePattern]::Pattern
 Check ($check.GetCurrentPattern($toggle).Current.ToggleState -eq [System.Windows.Automation.ToggleState]::Off) 'Startup default was not off'
 Press $check
 Press $launch
 Check ($check.GetCurrentPattern($toggle).Current.ToggleState -eq [System.Windows.Automation.ToggleState]::On) 'Startup could not be selected by mouse'
 Check ($launch.GetCurrentPattern($toggle).Current.ToggleState -eq [System.Windows.Automation.ToggleState]::Off) 'Launch checkbox was clipped or inaccessible'
 Press $loc
 Press (Stage 'ready' 'Install')
 Press (Stage 'finish' 'Finish')
 Check ($p.WaitForExit(10000)) 'Finish did not close'
 Check ((Get-FileHash "$root\TrayPad.exe").Hash-ieq$pin.exe -and (Test-Path $startup)) 'GUI did not install exact payload or apply selected startup'
 Report @{phase='success';os=$win.CurrentBuildNumber;startupOffByDefault=$true;startupSelectionApplied=$true;verifiedExecutable=$true}
}catch{Report @{phase='failure';message=$_.Exception.Message;line=$_.InvocationInfo.ScriptLineNumber};throw}finally{$port.Close()}
