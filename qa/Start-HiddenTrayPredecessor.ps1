# Guest-only helper: launch an exact installed TrayPad predecessor and establish
# the hidden tray condition without guessing from Process.MainWindowHandle.
# The caller owns a disposable synthetic profile and tests the actual upgrade.
param(
 [Parameter(Mandatory)][ValidateSet('StartupTray','DismissEditor')][string]$Mode,
 [Parameter(Mandatory)][string]$Exe,
 [Parameter(Mandatory)][ValidatePattern('^[a-fA-F0-9]{64}$')][string]$ExpectedSha256,
 [Parameter(Mandatory)][string]$ProfileHashManifest
)
$ErrorActionPreference='Stop'
$bios=Get-ItemProperty HKLM:\HARDWARE\DESCRIPTION\System\BIOS
$os=Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion'
if($bios.SystemProductName -ne 'VirtualBox' -or [int]$os.CurrentBuildNumber -lt 22000 -or
 ![Environment]::UserInteractive -or @([Net.NetworkInformation.NetworkInterface]::GetAllNetworkInterfaces()|Where-Object {$_.NetworkInterfaceType -in @('Ethernet','Wireless80211')}).Count){throw 'Requires a fresh, interactive offline Windows 11 VirtualBox guest.'}
function Need($ok,$why){if(!$ok){throw $why}}
function Hash($p){(Get-FileHash -LiteralPath $p).Hash.ToLowerInvariant()}
function WaitFor([scriptblock]$probe,[string]$why,[int]$seconds=20){
 $deadline=[DateTime]::UtcNow.AddSeconds($seconds)
 do{$r=& $probe;if($r){return $r};Start-Sleep -Milliseconds 100}while([DateTime]::UtcNow -lt $deadline)
 throw $why
}
$path=(Get-Item -LiteralPath $Exe).FullName
Need ($path -ieq (Join-Path $env:LOCALAPPDATA 'Programs\TrayPad\TrayPad.exe') -and (Hash $path) -eq $ExpectedSha256) 'Exact installed predecessor required.'
Need (!@(Get-Process TrayPad -ErrorAction SilentlyContinue).Count) 'Close unrelated fixture processes before test.'
$data=Join-Path $env:APPDATA 'TrayPad'
$expected=Get-Content -LiteralPath $ProfileHashManifest -Raw|ConvertFrom-Json
$folder=Get-Item -LiteralPath $data
Need ($folder.PSIsContainer -and !($folder.Attributes -band [IO.FileAttributes]::ReparsePoint)) 'Ordinary synthetic profile required.'
$allowed=@('notes.txt','note-2.txt','tabs.txt','zoom.txt','window.txt','topmost.txt','format-1.txt','format-2.txt')
function CheckProfile{
 $rows=@(Get-ChildItem -LiteralPath $data -Force);Need ($rows.Count -eq $allowed.Count) 'Unexpected profile file count.'
 foreach($name in $allowed){
  $entry=Get-Item -LiteralPath (Join-Path $data $name)
  $hash=$expected.$name
  Need ($hash -match '^[a-f0-9]{64}$' -and !$entry.PSIsContainer -and !($entry.Attributes -band [IO.FileAttributes]::ReparsePoint) -and (Hash $entry.FullName) -ceq $hash) "Synthetic file hash mismatch: $name"
 }
}
CheckProfile
if(!('TrayPadFixtureWindows' -as [type])){
Add-Type -TypeDefinition @"
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using System.Text;
public static class TrayPadFixtureWindows {
 delegate bool EnumProc(IntPtr h,IntPtr data);
 [StructLayout(LayoutKind.Sequential)] public struct R {public int Left,Top,Right,Bottom;}
 [DllImport("user32.dll")] static extern bool EnumWindows(EnumProc cb,IntPtr data);
 [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h,out uint pid);
 [DllImport("user32.dll")] static extern IntPtr GetAncestor(IntPtr h,uint flag);
 [DllImport("user32.dll")] static extern IntPtr GetWindow(IntPtr h,uint flag);
 [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
 [DllImport("user32.dll",CharSet=CharSet.Unicode)] static extern int GetClassName(IntPtr h,StringBuilder b,int n);
 [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h,out R r);
 [StructLayout(LayoutKind.Sequential)] struct MonitorInfo {public uint size;public R monitor,work;public uint flags;}
 [DllImport("user32.dll")] static extern IntPtr MonitorFromWindow(IntPtr h,uint flags);
 [DllImport("user32.dll",EntryPoint="GetMonitorInfoW")] static extern bool GetMonitorInfo(IntPtr h,ref MonitorInfo i);
 [DllImport("user32.dll")] static extern uint GetDpiForWindow(IntPtr h);
 [DllImport("user32.dll")] public static extern IntPtr SetThreadDpiAwarenessContext(IntPtr context);
 [DllImport("user32.dll",EntryPoint="PostMessageW")] public static extern bool PostMessage(IntPtr h,uint msg,UIntPtr w,IntPtr l);
 public static string Anchor(IntPtr h){
  R r;MonitorInfo m=new MonitorInfo{size=(uint)Marshal.SizeOf(typeof(MonitorInfo))};
  if(!GetWindowRect(h,out r)||!GetMonitorInfo(MonitorFromWindow(h,2),ref m)||r.Right!=m.work.Right||r.Bottom!=m.work.Bottom||r.Left<m.work.Left||r.Top<m.work.Top) return null;
  return String.Format("traypad-window-v2 {0} {1} {2} {3} {4}",r.Left,r.Top,r.Right-r.Left,r.Bottom-r.Top,GetDpiForWindow(h));
 }

 [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
 [DllImport("user32.dll")] static extern bool SetCursorPos(int x,int y);
 [DllImport("user32.dll")] static extern void mouse_event(uint f,uint x,uint y,uint data,UIntPtr extra);
 [DllImport("user32.dll")] static extern void keybd_event(byte key,byte scan,uint flags,UIntPtr extra);
 public static IntPtr[] RootWindows(uint target){
  List<IntPtr> found=new List<IntPtr>();
  EnumProc cb=(h,data)=>{
   uint pid;GetWindowThreadProcessId(h,out pid);if(pid!=target)return true;
   StringBuilder c=new StringBuilder(128);GetClassName(h,c,c.Capacity);
   if(c.ToString()=="TrayPadWindow"&&GetAncestor(h,2)==h&&GetWindow(h,4)==IntPtr.Zero)found.Add(h);
   return true;
  };
  EnumWindows(cb,IntPtr.Zero);return found.ToArray();
 }
 public static bool DismissVisible(IntPtr h){
  R r;if(!IsWindowVisible(h)||!GetWindowRect(h,out r)||r.Right-r.Left<100||r.Bottom-r.Top<100)return false;
  // Activate the synthetic editor via native input; then check foreground
  // ownership before Escape. Do not post WM_CLOSE or terminate anything.
  int x=r.Left+(r.Right-r.Left)/2,y=r.Top+50;
  SetCursorPos(x,y);mouse_event(2,0,0,0,UIntPtr.Zero);mouse_event(4,0,0,0,UIntPtr.Zero);
  System.Threading.Thread.Sleep(100);
  if(GetForegroundWindow()!=h)return false;
  keybd_event(0x1b,0,0,UIntPtr.Zero);keybd_event(0x1b,0,2,UIntPtr.Zero);
  return true;
 }
}
"@
}
if($Mode -eq 'StartupTray'){$proc=Start-Process -FilePath $path -ArgumentList '--tray' -PassThru}else{$proc=Start-Process -FilePath $path -PassThru}
$root=WaitFor {if($proc.HasExited){throw 'Predecessor exited before tray fixture was established'};$windows=@([TrayPadFixtureWindows]::RootWindows([uint32]$proc.Id));if($windows.Count -gt 1){throw 'Ambiguous exact-class root windows'};if($windows.Count -eq 1){$windows[0]}} 'TrayPad root window was not created.'
if($Mode -eq 'DismissEditor'){
 Need ([TrayPadFixtureWindows]::IsWindowVisible($root)) 'Expected visible editor before Escape.'
 Need ([TrayPadFixtureWindows]::DismissVisible($root)) 'Foreground ownership could not be established for Escape.'
}
$null=WaitFor { !$proc.HasExited -and ![TrayPadFixtureWindows]::IsWindowVisible($root) } 'Exact predecessor did not remain running in hidden tray state.'
Need ($proc.Path -ieq $path -and (Hash $proc.Path) -eq $ExpectedSha256 -and @(Get-Process TrayPad -ErrorAction SilentlyContinue).Count -eq 1) 'Predecessor process identity changed.'
CheckProfile
[pscustomobject]@{phase='hidden-tray-predecessor-ready';mode=$Mode;pid=$proc.Id;rootHwnd=$root.ToInt64();class='TrayPadWindow';rootUnowned=$true;visible=$false;appSha256=(Hash $proc.Path);profileHashesPreserved=$true}
