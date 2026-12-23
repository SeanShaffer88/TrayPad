param(
 [Parameter(Mandatory)][string]$Exe,
 [Parameter(Mandatory)][ValidatePattern('^[A-Fa-f0-9]{64}$')][string]$Sha256,
 [Parameter(Mandatory)][string]$Scratch,
 [switch]$Com1,
 [switch]$Baseline
)
$ErrorActionPreference='Stop'
$port=$null
$priorDpi=[IntPtr]::Zero
$children=@()
function Need($ok,[string]$why){if(!$ok){throw $why}}
function WaitFor([scriptblock]$probe,[string]$why,[int]$seconds=14){
 $clock=[Diagnostics.Stopwatch]::StartNew()
 do{ $value=& $probe; if($value){return $value}; Start-Sleep -Milliseconds 140 }while($clock.Elapsed.TotalSeconds -lt $seconds)
 throw $why
}
function Emit($data){
 $line='TRAYPAD_TASKBAR '+($data|ConvertTo-Json -Depth 7 -Compress)
 Write-Output $line
 if($port -and $port.IsOpen){$port.WriteLine($line)}
}
try{
 $bios=Get-ItemProperty -LiteralPath 'HKLM:\HARDWARE\DESCRIPTION\System\BIOS'
 $win=Get-ItemProperty -LiteralPath 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion'
 Need ($bios.SystemProductName -ceq 'VirtualBox' -and [int]$win.CurrentBuildNumber -ge 22000 -and [Environment]::UserInteractive) 'Requires a disposable interactive Windows 11 VirtualBox guest.'
 Need (-not ([Net.NetworkInformation.NetworkInterface]::GetAllNetworkInterfaces()|Where-Object {$_.NetworkInterfaceType -in @('Ethernet','Wireless80211')})) 'Remove guest network adapters.'
 if($Com1){$port=[IO.Ports.SerialPort]::new('COM1',115200);$port.WriteTimeout=3000;$port.Open()}
 $exe=(Get-Item -LiteralPath $Exe).FullName
 Need ((Get-FileHash -LiteralPath $exe).Hash -eq $Sha256) 'Executable bytes do not match the requested build.'
 Need (!@(Get-Process -Name TrayPad -ErrorAction SilentlyContinue).Count) 'Another TrayPad process is already running.'
 $base=Get-Item -LiteralPath $Scratch
 Need ($base.PSIsContainer -and -not ($base.Attributes -band [IO.FileAttributes]::ReparsePoint)) 'Scratch must be an ordinary guest directory.'
 Add-Type -AssemblyName UIAutomationClient,UIAutomationTypes
 Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class TrayPadTaskbarNative {
 [StructLayout(LayoutKind.Sequential)] public struct Rect { public int l,t,r,b; }
 [DllImport("user32",CharSet=CharSet.Unicode)] public static extern IntPtr FindWindow(string cls,string title);
 [DllImport("user32")] static extern uint GetWindowThreadProcessId(IntPtr h,out uint pid);
 [DllImport("user32")] public static extern bool IsIconic(IntPtr h);
 [DllImport("user32")] public static extern bool IsWindowVisible(IntPtr h);
 [DllImport("user32")] public static extern IntPtr GetForegroundWindow();
 [DllImport("user32",EntryPoint="GetWindowLongPtrW")] public static extern IntPtr GetWindowLongPtr(IntPtr h,int index);
 [DllImport("user32")] static extern bool GetWindowRect(IntPtr h,out Rect r);
 [DllImport("user32")] public static extern uint GetDpiForWindow(IntPtr h);
 [DllImport("user32")] public static extern IntPtr SetThreadDpiAwarenessContext(IntPtr context);
 [DllImport("user32")] static extern IntPtr MonitorFromWindow(IntPtr h,uint flags);
 [StructLayout(LayoutKind.Sequential)] struct MonitorInfo {public uint size;public Rect monitor,work;public uint flags;}
 [DllImport("user32",EntryPoint="GetMonitorInfoW")] static extern bool GetMonitorInfo(IntPtr h,ref MonitorInfo info);
 public static bool Anchored(IntPtr h){Rect r;MonitorInfo m=new MonitorInfo{size=(uint)Marshal.SizeOf(typeof(MonitorInfo))};return GetWindowRect(h,out r)&&GetMonitorInfo(MonitorFromWindow(h,2),ref m)&&r.r==m.work.r&&r.b==m.work.b&&r.l>=m.work.l&&r.t>=m.work.t;}

 [DllImport("user32")] public static extern bool SetWindowPos(IntPtr h,IntPtr insert,int x,int y,int w,int height,uint flags);
 [DllImport("user32",EntryPoint="PostMessageW")] public static extern bool PostMessage(IntPtr h,uint m,UIntPtr w,IntPtr l);
 [DllImport("user32")] static extern bool SetCursorPos(int x,int y);
 [DllImport("user32")] static extern void mouse_event(uint f,uint dx,uint dy,uint data,UIntPtr extra);
 public static bool Owns(IntPtr h,uint want){uint actual;return h!=IntPtr.Zero && GetWindowThreadProcessId(h,out actual)!=0 && actual==want;}
 public static string Bounds(IntPtr h){Rect r;if(!GetWindowRect(h,out r))throw new Exception("Window bounds unavailable");return String.Format("{0},{1},{2},{3}",r.l,r.t,r.r-r.l,r.b-r.t);}
 public static void Click(int x,int y){if(!SetCursorPos(x,y))throw new Exception("Cannot position guest pointer");mouse_event(2,0,0,0,UIntPtr.Zero);mouse_event(4,0,0,0,UIntPtr.Zero);}
}
'@
 if(!$Baseline){$priorDpi=[TrayPadTaskbarNative]::SetThreadDpiAwarenessContext([IntPtr]::new(-4));Need ($priorDpi -ne [IntPtr]::Zero) 'Cannot inspect physical window coordinates.'}
 $trial=(New-Item -ItemType Directory -Path (Join-Path $base.FullName ('traypad-taskbar-'+[guid]::NewGuid().ToString('N').Substring(0,12)))).FullName
 $appdata=Join-Path $trial 'appdata'
 $data=(New-Item -ItemType Directory -Path (Join-Path $appdata 'TrayPad')).FullName
 $note=Join-Path $data 'notes.txt'
 [IO.File]::WriteAllText($note,'Synthetic TrayPad handoff',[Text.UTF8Encoding]::new($false))
 $noteHash=(Get-FileHash -LiteralPath $note).Hash
 $place=Join-Path $data 'window.txt'
 [IO.File]::WriteAllText($place,"traypad-window-v1 64 70 490 330"+[Environment]::NewLine)
 function OpenApp([string]$arguments){
  $si=[Diagnostics.ProcessStartInfo]::new($exe,$arguments)
  $si.UseShellExecute=$false
  $si.WorkingDirectory=$trial
  $si.EnvironmentVariables['APPDATA']=$appdata
  $child=[Diagnostics.Process]::Start($si)
  $script:children+=@($child)
  $child
 }
 function OwnedWindow($child){
  WaitFor {
   if($child.HasExited){throw 'Owned TrayPad exited unexpectedly.'}
   $owned=[TrayPadTaskbarNative]::FindWindow('TrayPadWindow','TrayPad')
   if([TrayPadTaskbarNative]::Owns($owned,[uint32]$child.Id)){$owned}
  } 'Owned editor not found.'
 }
 function TaskButtons {
  $shell=[TrayPadTaskbarNative]::FindWindow('Shell_TrayWnd',$null)
  Need ($shell -ne [IntPtr]::Zero) 'Explorer taskbar unavailable.'
  $tree=[Windows.Automation.AutomationElement]::FromHandle($shell)
  $tree.FindAll([Windows.Automation.TreeScope]::Descendants,[Windows.Automation.Condition]::TrueCondition)|Where-Object{
   $a=$_.Current
   !$a.IsOffscreen -and !$a.BoundingRectangle.IsEmpty -and $a.Name -match '(?i)^TrayPad(?:$|[ \-:,])' -and
     $a.ControlType -in @([Windows.Automation.ControlType]::Button,[Windows.Automation.ControlType]::ListItem)
  }
 }
 function TaskClick {
  $b=@(WaitFor {TaskButtons} 'Explorer has no TrayPad taskbar button.')
  Need ($b.Count -eq 1) 'Ambiguous Explorer entry; refusing to click.'
  $r=$b[0].Current.BoundingRectangle
  Need ($r.Width -ge 12 -and $r.Height -ge 12) 'Taskbar button bounds invalid.'
  [TrayPadTaskbarNative]::Click([int]($r.X+$r.Width/2),[int]($r.Y+$r.Height/2))
 }
 function OwnPost($child,[IntPtr]$hwnd,[uint32]$message,[uint32]$w,[int]$l){
  Need ([TrayPadTaskbarNative]::Owns($hwnd,[uint32]$child.Id)) 'Refusing to message an unrelated window.'
  Need ([TrayPadTaskbarNative]::PostMessage($hwnd,$message,[UIntPtr]::new($w),[IntPtr]::new($l))) 'Owned window command failed.'
 }
 function Chrome([IntPtr]$hwnd){
  $style=[TrayPadTaskbarNative]::GetWindowLongPtr($hwnd,-16).ToInt64()
  Need (($style -band 0x00C10000) -eq 0) 'Caption or maximize style appeared.'
  if(!$Baseline){Need (($style -band 0x000A0000) -eq 0x000A0000) 'Missing native minimize/system styles.'}
 }
 function Foreground([IntPtr]$hwnd){
  if([TrayPadTaskbarNative]::GetForegroundWindow() -ne $hwnd){TaskClick}
  $null=WaitFor {[TrayPadTaskbarNative]::GetForegroundWindow() -eq $hwnd} 'Taskbar did not foreground the editor.'
 }
 Need (@(TaskButtons).Count -eq 0) 'TrayPad is already pinned or running in guest.'
 $p=OpenApp '--tray'; $h=OwnedWindow $p
 Need (![TrayPadTaskbarNative]::IsWindowVisible($h) -and @(TaskButtons).Count -eq 0) 'Tray-only startup must stay off the taskbar.'
 OwnPost $p $h 0x8001 1 0x202
 $null=WaitFor {[TrayPadTaskbarNative]::IsWindowVisible($h) -and @(TaskButtons).Count -eq 1} 'Tray did not show the editor.'
 Chrome $h
 if($Baseline){
  $geometry='119,116,587,369'
  Need ([TrayPadTaskbarNative]::SetWindowPos($h,[IntPtr]::Zero,119,116,587,369,0x0014)) 'Could not set test geometry.'
  Need ([TrayPadTaskbarNative]::Bounds($h) -ceq $geometry) 'Wrong starting geometry.'
 }else{
  $geometry=[TrayPadTaskbarNative]::Bounds($h);$dpi=[TrayPadTaskbarNative]::GetDpiForWindow($h)
  Need ([TrayPadTaskbarNative]::Anchored($h)) 'Candidate not anchored before minimize.'
  $expectedPlacement='traypad-window-v2 '+($geometry.Replace(',',' '))+' '+$dpi
  $g=$geometry -split ','
  Need ([TrayPadTaskbarNative]::SetWindowPos($h,[IntPtr]::Zero,([int]$g[0]-20),([int]$g[1]-20),0,0,0x0015)) 'External move probe failed.'
  $null=WaitFor {[TrayPadTaskbarNative]::Bounds($h) -ceq $geometry -and [TrayPadTaskbarNative]::Anchored($h)} 'Arbitrary move escaped the fixed anchor.'
 }
 Foreground $h
 TaskClick
 if($Baseline){
   Start-Sleep -Milliseconds 1000
   Need (![TrayPadTaskbarNative]::IsIconic($h)) 'Baseline already minimizes; re-evaluate the regression.'
   OwnPost $p $h 0x10 0 0
   Need ($p.WaitForExit(8000) -and $p.ExitCode -eq 0) 'Baseline exit failed.'
   Emit @{pass=$true;baseline_click_did_not_minimize=$true;exe_sha256=$Sha256;build=$win.CurrentBuildNumber}
   return
 }
 $null=WaitFor {[TrayPadTaskbarNative]::IsIconic($h)} 'Actual Explorer taskbar click did not minimize active TrayPad.'
 Need (@(TaskButtons).Count -eq 1) 'Minimizing removed the taskbar button.'
 TaskClick
 $null=WaitFor {![TrayPadTaskbarNative]::IsIconic($h) -and [TrayPadTaskbarNative]::GetForegroundWindow() -eq $h} 'Actual Explorer taskbar click did not restore TrayPad.'
 Need ([TrayPadTaskbarNative]::Bounds($h) -ceq $geometry) 'Taskbar restore changed geometry.'
 Chrome $h
 TaskClick
 $null=WaitFor {[TrayPadTaskbarNative]::IsIconic($h)} 'Second actual minimize failed.'
 OwnPost $p $h 0x8001 1 0x202
 $null=WaitFor {![TrayPadTaskbarNative]::IsIconic($h) -and [TrayPadTaskbarNative]::IsWindowVisible($h)} 'Tray toggle did not restore minimized editor.'
 OwnPost $p $h 0x8001 1 0x202
 $null=WaitFor {![TrayPadTaskbarNative]::IsWindowVisible($h) -and @(TaskButtons).Count -eq 0} 'Tray toggle did not hide and remove the taskbar entry.'
 OwnPost $p $h 0x8001 1 0x202
 $null=WaitFor {[TrayPadTaskbarNative]::IsWindowVisible($h) -and @(TaskButtons).Count -eq 1} 'Tray toggle could not reopen hidden editor.'
 Foreground $h
 TaskClick
 $null=WaitFor {[TrayPadTaskbarNative]::IsIconic($h)} 'Minimize before exit failed.'
 OwnPost $p $h 0x10 0 0
 Need ($p.WaitForExit(8000) -and $p.ExitCode -eq 0) 'Minimized editor did not exit cleanly.'
 Need ((Get-Content -LiteralPath $place -Raw).Trim() -ceq $expectedPlacement) 'Exited while minimized but saved icon bounds.'
 $p2=OpenApp ''; $h2=OwnedWindow $p2
 $null=WaitFor {[TrayPadTaskbarNative]::IsWindowVisible($h2)} 'Editor did not reopen on full launch.'
 Need ([TrayPadTaskbarNative]::Bounds($h2) -ceq $geometry -and (Get-FileHash -LiteralPath $note).Hash -eq $noteHash) 'Restart did not preserve note or position.'
 Chrome $h2
 OwnPost $p2 $h2 0x10 0 0
 Need ($p2.WaitForExit(8000) -and $p2.ExitCode -eq 0) 'Restarted editor did not exit cleanly.'
 Emit @{pass=$true;exe_sha256=$Sha256;build=$win.CurrentBuildNumber;native_explorer_click_minimize_and_restore=$true;taskbar_visible_while_minimized=$true;notification_toggle_restores_then_hides=$true;note_and_normal_bounds_preserved=$true;frameless_style_preserved=$true;work_area_anchor=$true}
}catch{Emit @{pass=$false;message=$_.Exception.Message;line=$_.InvocationInfo.ScriptLineNumber};throw}
finally{foreach($p in $children){if(!$p.HasExited){$p.Kill();$null=$p.WaitForExit(4000)}};if($priorDpi -ne [IntPtr]::Zero){[TrayPadTaskbarNative]::SetThreadDpiAwarenessContext($priorDpi)|Out-Null};if($port){$port.Dispose()}}
