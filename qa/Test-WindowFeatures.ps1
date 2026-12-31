# Guest-only UI qualification for anchored TrayPad and editable Markdown changes.
# The test creates a synthetic APPDATA root and sends actual mouse/key events in an
# interactive offline Windows 11 VirtualBox guest. Never run against a live note.
param(
 [Parameter(Mandatory)][string]$Exe,
 [Parameter(Mandatory)][ValidatePattern('^[A-Fa-f0-9]{64}$')][string]$Sha256,
 [Parameter(Mandatory)][string]$Scratch,
 [switch]$Com1
)
$ErrorActionPreference='Stop'; $port=$null; $children=@(); $priorDpi=[IntPtr]::Zero
function Need($ok,[string]$why){if(!$ok){throw $why}}
function WaitFor([scriptblock]$probe,[string]$why,[int]$seconds=14){
 $clock=[Diagnostics.Stopwatch]::StartNew()
 do { $value=& $probe; if($value){return $value}; Start-Sleep -Milliseconds 100 }while($clock.Elapsed.TotalSeconds -lt $seconds)
 throw $why
}
function Emit($row){
 $line='TRAYPAD_FEATURES '+($row|ConvertTo-Json -Depth 5 -Compress)
 Write-Output $line
 if($port -and $port.IsOpen){$port.WriteLine($line)}
}
try {
 $bios=Get-ItemProperty 'HKLM:\HARDWARE\DESCRIPTION\System\BIOS'
 $win=Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion'
 Need ($bios.SystemProductName -ceq 'VirtualBox' -and [int]$win.CurrentBuildNumber -ge 22000 -and [Environment]::UserInteractive) 'Requires a disposable interactive Windows 11 VirtualBox guest.'
 Need (-not ([Net.NetworkInformation.NetworkInterface]::GetAllNetworkInterfaces()|Where-Object {$_.NetworkInterfaceType -in @('Ethernet','Wireless80211')})) 'Remove guest network adapters.'
 if($Com1){$port=[IO.Ports.SerialPort]::new('COM1',115200);$port.WriteTimeout=3000;$port.Open()}
 $exe=(Get-Item -LiteralPath $Exe).FullName
 Need ((Get-FileHash -LiteralPath $exe).Hash -eq $Sha256) 'Executable hash mismatch.'
 Need (!@(Get-Process TrayPad -ErrorAction SilentlyContinue).Count) 'Another TrayPad process is already running.'
 $base=Get-Item -LiteralPath $Scratch
 Need ($base.PSIsContainer -and -not ($base.Attributes -band [IO.FileAttributes]::ReparsePoint)) 'Scratch must be an ordinary guest directory.'
 Add-Type -AssemblyName Accessibility
 Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
using System.Threading;
public static class TrayPadFeaturesNative {
 [StructLayout(LayoutKind.Sequential)] public struct Rect { public int l,t,r,b; }
 [DllImport("user32",CharSet=CharSet.Unicode)] public static extern IntPtr FindWindow(string cls,string title);
 [DllImport("user32",CharSet=CharSet.Unicode)] public static extern IntPtr FindWindowEx(IntPtr parent,IntPtr child,string cls,string title);
 [DllImport("user32")] public static extern IntPtr GetDlgItem(IntPtr h,int id);
 [DllImport("user32")] public static extern bool IsWindowVisible(IntPtr h);
 [DllImport("user32")] public static extern bool IsIconic(IntPtr h);
 [DllImport("user32")] public static extern bool ShowWindow(IntPtr h,int command);
 [DllImport("user32")] public static extern bool SetWindowPos(IntPtr h,IntPtr after,int x,int y,int w,int height,uint flags);
 [DllImport("user32")] static extern uint GetWindowThreadProcessId(IntPtr h,out uint pid);
 [DllImport("user32")] public static extern IntPtr GetForegroundWindow();
 [DllImport("user32")] public static extern bool SetForegroundWindow(IntPtr h);
 [DllImport("user32",EntryPoint="GetWindowLongPtrW")] public static extern IntPtr GetWindowLongPtr(IntPtr h,int index);
 [DllImport("user32")] static extern bool GetWindowRect(IntPtr h,out Rect r);
 [DllImport("user32")] public static extern uint GetDpiForWindow(IntPtr h);
 [DllImport("user32")] public static extern uint GetDoubleClickTime();
 [DllImport("user32")] static extern bool GetClientRect(IntPtr h,out Rect r);
 [DllImport("user32")] static extern bool ClientToScreen(IntPtr h,ref NativePoint p);
 [DllImport("user32")] static extern IntPtr WindowFromPoint(NativePoint p);
 [DllImport("user32",CharSet=CharSet.Unicode)] static extern IntPtr SendMessageTimeout(IntPtr h,uint msg,UIntPtr len,System.Text.StringBuilder text,uint flags,uint timeout,out UIntPtr result);
 public static string Text(IntPtr h){var text=new System.Text.StringBuilder(32);UIntPtr result;if(SendMessageTimeout(h,0x000D,new UIntPtr(32),text,0x0002,1000,out result)==IntPtr.Zero)throw new Exception("RGB read timed out");return text.ToString();}
 public static int[] WheelPoint(IntPtr h){
  Rect r;if(!GetClientRect(h,out r))throw new Exception("No wheel client");
  int dpi=(int)GetDpiForWindow(h);
  Func<int,int> d=n=>Math.Max(1,Math.Min((n*dpi+95)/96,Math.Min(n*r.r/240,n*r.b/286)));
  NativePoint p=new NativePoint{x=d(100),y=d(100)+d(48)};
  if(!ClientToScreen(h,ref p)||WindowFromPoint(p)!=h)throw new Exception("Wheel point is not owned by picker");
  return new int[]{p.x,p.y};
 }

 [DllImport("user32")] public static extern IntPtr SetThreadDpiAwarenessContext(IntPtr context);
 [DllImport("user32")] static extern IntPtr MonitorFromWindow(IntPtr h,uint flags);
 [StructLayout(LayoutKind.Sequential)] struct MonitorInfo {public uint size;public Rect monitor,work;public uint flags;}
 [DllImport("user32",EntryPoint="GetMonitorInfoW")] static extern bool GetMonitorInfo(IntPtr h,ref MonitorInfo info);
 public static Rect Work(IntPtr h){MonitorInfo m=new MonitorInfo{size=(uint)Marshal.SizeOf(typeof(MonitorInfo))};if(!GetMonitorInfo(MonitorFromWindow(h,2),ref m))throw new Exception("No work area");return m.work;}

 [DllImport("user32",EntryPoint="PostMessageW")] public static extern bool PostMessage(IntPtr h,uint m,UIntPtr w,IntPtr l);
 [DllImport("user32")] public static extern bool SetCursorPos(int x,int y);
 [DllImport("user32")] static extern void mouse_event(uint f,uint dx,uint dy,uint d,UIntPtr e);
 [DllImport("user32")] static extern void keybd_event(byte vk,byte scan,uint flags,UIntPtr extra);
 [DllImport("user32")] static extern IntPtr GetDC(IntPtr hwnd);
 [DllImport("user32")] static extern int ReleaseDC(IntPtr hwnd,IntPtr dc);
 [DllImport("gdi32")] static extern uint GetPixel(IntPtr dc,int x,int y);
 [StructLayout(LayoutKind.Sequential)] struct NativePoint {public int x,y;}
 [DllImport("oleacc")] static extern int AccessibleObjectFromPoint(NativePoint pt,[MarshalAs(UnmanagedType.Interface)] out Accessibility.IAccessible acc,[MarshalAs(UnmanagedType.Struct)] out object child);
 public static int[] FindMenuItem(IntPtr menu,string wanted){
   Rect r=Bounds(menu);int x=(r.l+r.r)/2;
   for(int y=r.t+4;y<r.b-3;y+=4){
     Accessibility.IAccessible acc;object child;
     int hr=AccessibleObjectFromPoint(new NativePoint{x=x,y=y},out acc,out child);
     if(hr<0 || acc==null)continue;
     try {
       string name=acc.get_accName(child);
       if(String.Equals(name,wanted,StringComparison.OrdinalIgnoreCase)){
         int state=Convert.ToInt32(acc.get_accState(child));
         return new int[]{x,y,state};
       }
     } catch(COMException) {} finally {Marshal.ReleaseComObject(acc);}
   }
   return null;
 }
 public static bool Owns(IntPtr h,uint want){uint actual;return h!=IntPtr.Zero && GetWindowThreadProcessId(h,out actual)!=0 && actual==want;}
 public static Rect Bounds(IntPtr h){Rect r;if(!GetWindowRect(h,out r))throw new Exception("No bounds");return r;}
 public static bool Topmost(IntPtr h){return (GetWindowLongPtr(h,-20).ToInt64() & 8)!=0;}
 public static void Click(int x,int y){if(!SetCursorPos(x,y))throw new Exception("Pointer move failed");mouse_event(2,0,0,0,UIntPtr.Zero);Thread.Sleep(40);mouse_event(4,0,0,0,UIntPtr.Zero);}
 public static void RightClick(int x,int y){if(!SetCursorPos(x,y))throw new Exception("Pointer move failed");mouse_event(8,0,0,0,UIntPtr.Zero);Thread.Sleep(40);mouse_event(16,0,0,0,UIntPtr.Zero);}
 public static void DoubleClick(int x,int y){Click(x,y);Thread.Sleep(75);Click(x,y);}
 public static void MiddleClick(int x,int y){if(!SetCursorPos(x,y))throw new Exception("Pointer move failed");mouse_event(0x20,0,0,0,UIntPtr.Zero);Thread.Sleep(40);mouse_event(0x40,0,0,0,UIntPtr.Zero);}
 public static void Drag(int x,int y,int ox,int oy){if(!SetCursorPos(x,y))throw new Exception("Pointer move failed");mouse_event(2,0,0,0,UIntPtr.Zero);Thread.Sleep(100);SetCursorPos(x+ox,y+oy);Thread.Sleep(150);mouse_event(4,0,0,0,UIntPtr.Zero);}
 public static void Key(byte key){keybd_event(key,0,0,UIntPtr.Zero);keybd_event(key,0,2,UIntPtr.Zero);}
 public static void ChromeKey(byte key){keybd_event(0x11,0,0,UIntPtr.Zero);keybd_event(0xa4,0,0,UIntPtr.Zero);keybd_event(key,0,0,UIntPtr.Zero);keybd_event(key,0,2,UIntPtr.Zero);keybd_event(0xa4,0,2,UIntPtr.Zero);keybd_event(0x11,0,2,UIntPtr.Zero);}
 public static void AppendX(){keybd_event(0x11,0,0,UIntPtr.Zero);keybd_event(0x23,0,1,UIntPtr.Zero);keybd_event(0x23,0,3,UIntPtr.Zero);keybd_event(0x11,0,2,UIntPtr.Zero);keybd_event(0x58,0,0,UIntPtr.Zero);keybd_event(0x58,0,2,UIntPtr.Zero);}
 public static uint Pixel(int x,int y){IntPtr dc=GetDC(IntPtr.Zero);try {return GetPixel(dc,x,y);} finally{ReleaseDC(IntPtr.Zero,dc);}}
}
"@ -ReferencedAssemblies @([Accessibility.IAccessible].Assembly.Location,'System.dll')
 $priorDpi=[TrayPadFeaturesNative]::SetThreadDpiAwarenessContext([IntPtr]::new(-4));Need ($priorDpi -ne [IntPtr]::Zero) "Cannot inspect physical window coordinates."
 $trial=(New-Item -ItemType Directory -Path (Join-Path $base.FullName ('traypad-features-'+[guid]::NewGuid().ToString('N').Substring(0,12)))).FullName
 $appdata=Join-Path $trial 'appdata';$data=(New-Item -ItemType Directory -Path (Join-Path $appdata 'TrayPad')).FullName
 $note=Join-Path $data 'notes.txt';$place=Join-Path $data 'window.txt';$format=Join-Path $data 'format-1.txt'
 $source="# Heading`n- **bold** "+[char]::ConvertFromUtf32(0x1f600)+"`n*italic*"
 [IO.File]::WriteAllText($note,$source,[Text.UTF8Encoding]::new($false))
 [IO.File]::WriteAllText($place,'traypad-window-v1 119 116 587 369')
 $initialHash=(Get-FileHash $note).Hash
 function OpenApp {
  $si=[Diagnostics.ProcessStartInfo]::new($exe);$si.UseShellExecute=$false;$si.WorkingDirectory=$trial;$si.EnvironmentVariables['APPDATA']=$appdata
  $p=[Diagnostics.Process]::Start($si);$script:children+=@($p);$p
 }
 function OwnedWindow($p){
  WaitFor {
   if($p.HasExited){throw 'Owned app exited.'}
   $h=[TrayPadFeaturesNative]::FindWindow('TrayPadWindow','TrayPad')
   if([TrayPadFeaturesNative]::Owns($h,[uint32]$p.Id) -and [TrayPadFeaturesNative]::IsWindowVisible($h)){$h}
  } 'Editor did not appear.'
 }
 function CloseApp($p,$h){
  Need ([TrayPadFeaturesNative]::Owns($h,[uint32]$p.Id)) 'Not owned.'
  Need ([TrayPadFeaturesNative]::PostMessage($h,0x10,[UIntPtr]::Zero,[IntPtr]::Zero)) 'Close failed.'
  Need ($p.WaitForExit(8000) -and $p.ExitCode -eq 0) 'Editor did not exit cleanly.'
 }
 function Foreground($h){
  [TrayPadFeaturesNative]::SetForegroundWindow($h)|Out-Null
  $null=WaitFor {[TrayPadFeaturesNative]::GetForegroundWindow() -eq $h} 'Cannot safely place input in owned editor.'
 }
 function RedClick($h){
  $r=[TrayPadFeaturesNative]::Bounds($h);$dpi=[TrayPadFeaturesNative]::GetDpiForWindow($h)
  [TrayPadFeaturesNative]::DoubleClick($r.l+60,$r.t+[int][Math]::Ceiling(9*$dpi/96))
 }
 function TabClick($h,[int]$id=100){
  $tab=[TrayPadFeaturesNative]::GetDlgItem($h,$id)
  Need ([TrayPadFeaturesNative]::IsWindowVisible($tab)) 'First tab unavailable.'
  $r=[TrayPadFeaturesNative]::Bounds($tab)
  [TrayPadFeaturesNative]::DoubleClick([int](($r.l+$r.r)/2),[int](($r.t+$r.b)/2))
 }
 function MenuSelect($p,$h,[bool]$checked){
  Need ([TrayPadFeaturesNative]::Owns($h,[uint32]$p.Id)) 'Not owned.'
  [TrayPadFeaturesNative]::SetCursorPos(600,550)|Out-Null
  Need ([TrayPadFeaturesNative]::PostMessage($h,0x8001,[UIntPtr]::new(1),[IntPtr]::new(0x205))) 'Cannot open tray popup.'
  $menu=WaitFor {
   $m=[TrayPadFeaturesNative]::FindWindow('#32768',$null)
   if([TrayPadFeaturesNative]::Owns($m,[uint32]$p.Id)){$m}
  } 'Native TrayPad tray menu did not appear.'
  # Native MSAA recognizes menu item names, including checks, even when
  # the managed UIA wrapper cannot enumerate native popup menu children.
  $item=WaitFor {
   $value=[TrayPadFeaturesNative]::FindMenuItem($menu,'Always On Top')
   if($null -ne $value){$value}
  } 'Always On Top menu item missing from actual popup.' 5
  Need (([bool]($item[2] -band 0x10)) -eq $checked) 'Menu check state differs from window state.'
  [TrayPadFeaturesNative]::Click($item[0],$item[1])
  $null=WaitFor { [TrayPadFeaturesNative]::Topmost($h) -eq !$checked } 'Checking Always On Top did not change window z-order state.'
  $verified=$true
  return $verified
 }
 $p=OpenApp;$h=OwnedWindow $p; Foreground $h
 $dpi=[TrayPadFeaturesNative]::GetDpiForWindow($h)
 Need ($dpi -ge 96) 'Invalid DPI.'
 Need (![TrayPadFeaturesNative]::Topmost($h)) 'First launch should not force topmost.'
 $menuCheck1=MenuSelect $p $h $false
 Emit @{step='menu_on';checked_state=$menuCheck1;topmost=$true}
 function Anchored($h){
  $r=[TrayPadFeaturesNative]::Bounds($h);$w=[TrayPadFeaturesNative]::Work($h)
  ($r.r -eq $w.r -and $r.b -eq $w.b -and $r.l -ge $w.l -and $r.t -ge $w.t)
 }
 Need (Anchored $h) 'Window is not aligned to the monitor work area.'
 $initial=[TrayPadFeaturesNative]::Bounds($h)
 [TrayPadFeaturesNative]::Drag($initial.l+60,$initial.t+[int][Math]::Ceiling(9*$dpi/96),0,-32)
 $null=WaitFor {$r=[TrayPadFeaturesNative]::Bounds($h);$r.t -lt $initial.t} 'Top strip did not resize vertically.'
 $vertical=[TrayPadFeaturesNative]::Bounds($h)
 Need ($vertical.l -eq $initial.l -and (Anchored $h)) 'Top strip moved the bottom/right anchor.'
 [TrayPadFeaturesNative]::Drag($vertical.l+[int][Math]::Ceiling(4*$dpi/96),$vertical.t+[int][Math]::Ceiling(48*$dpi/96),-32,0)
 $null=WaitFor {$r=[TrayPadFeaturesNative]::Bounds($h);$r.l -lt $vertical.l} 'Left strip did not resize horizontally.'
 $before=[TrayPadFeaturesNative]::Bounds($h)
 Need ($before.t -eq $vertical.t -and (Anchored $h)) 'Left strip moved the bottom/right anchor.'
 Foreground $h;[TrayPadFeaturesNative]::ChromeKey(0x27)
 $null=WaitFor {$r=[TrayPadFeaturesNative]::Bounds($h);$r.l -gt $before.l} 'Keyboard resize failed.'
 $keyboard=[TrayPadFeaturesNative]::Bounds($h)
 Need ($keyboard.t -eq $before.t -and (Anchored $h)) 'Keyboard resize broke the anchor.'
 Foreground $h;[TrayPadFeaturesNative]::ChromeKey(0x25)
 $null=WaitFor {$r=[TrayPadFeaturesNative]::Bounds($h);$r.l -eq $before.l} 'Keyboard reverse resize failed.'
 Emit @{step='anchored_resize';vertical=$true;horizontal=$true;keyboard=$true;work_area=$true}
 Start-Sleep -Milliseconds 600
 Foreground $h;RedClick $h
 $null=WaitFor { $r=[TrayPadFeaturesNative]::Bounds($h); ($r.b-$r.t) -le [Math]::Ceiling(24*$dpi/96) } 'Actual red-strip double-click did not roll up.'
 $folded=[TrayPadFeaturesNative]::Bounds($h)
 Need (($folded.r-$folded.l) -eq ($before.r-$before.l)) 'Collapsed width changed.'
 Need (![TrayPadFeaturesNative]::IsWindowVisible([TrayPadFeaturesNative]::GetDlgItem($h,112))) 'Add tab is visible while rolled.'
 $red=[TrayPadFeaturesNative]::Pixel($folded.l+50,$folded.t+4)
 Need ($red -eq 0x003020B0) ('Collapsed strip color differs: '+$red.ToString('X8'))
 Foreground $h
 [TrayPadFeaturesNative]::Drag($folded.l+60,$folded.t+5,24,20)
 Start-Sleep -Milliseconds 150
 $afterDrag=[TrayPadFeaturesNative]::Bounds($h)
 Need ($afterDrag.l -eq $folded.l -and $afterDrag.t -eq $folded.t -and (Anchored $h)) 'Rolled strip moved away from its anchor.'
 $x=[TrayPadFeaturesNative]::Bounds([TrayPadFeaturesNative]::GetDlgItem($h,114))
 [TrayPadFeaturesNative]::Click([int](($x.l+$x.r)/2),[int](($x.t+$x.b)/2))
 $null=WaitFor {![TrayPadFeaturesNative]::IsWindowVisible($h)} 'Rolled X did not hide.'
 Need (!$p.HasExited) 'X exited rather than hiding.'
 Need ([TrayPadFeaturesNative]::PostMessage($h,0x8001,[UIntPtr]::new(1),[IntPtr]::new(0x202))) 'Tray toggle unavailable.'
 $null=WaitFor {[TrayPadFeaturesNative]::IsWindowVisible($h)} 'Rolled window did not show.'
 $rolledAgain=[TrayPadFeaturesNative]::Bounds($h)
 Need (($rolledAgain.b-$rolledAgain.t) -eq ($folded.b-$folded.t) -and [TrayPadFeaturesNative]::Topmost($h)) 'Rolled or topmost state changed through hide/show.'
 Start-Sleep -Milliseconds 600
 Foreground $h
 RedClick $h
 $null=WaitFor { $r=[TrayPadFeaturesNative]::Bounds($h); ($r.b-$r.t) -eq ($before.b-$before.t) -and ($r.r-$r.l) -eq ($before.r-$before.l) } 'Second actual double-click did not restore expanded size.'
 Emit @{step='roll';dpi=$dpi;expanded=($before.b-$before.t);rolled=($folded.b-$folded.t);red=$red.ToString('X8');anchored=$true;x_hides=$true}
 function OpenPicker($p,$h){
  Foreground $h;$r=[TrayPadFeaturesNative]::Bounds($h)
  [TrayPadFeaturesNative]::RightClick($r.l+60,$r.t+[int][Math]::Ceiling(10*$dpi/96))
  WaitFor {$w=[TrayPadFeaturesNative]::FindWindow('TrayPadAccentPicker','TrayPad accent');if([TrayPadFeaturesNative]::Owns($w,[uint32]$p.Id) -and [TrayPadFeaturesNative]::IsWindowVisible($w)){$w}} 'Actual wheel did not open.'
 }
 function ClickButton($h,$id){$r=[TrayPadFeaturesNative]::Bounds([TrayPadFeaturesNative]::GetDlgItem($h,$id));[TrayPadFeaturesNative]::Click([int](($r.l+$r.r)/2),[int](($r.t+$r.b)/2))}
 function AccentPixel($h){$r=[TrayPadFeaturesNative]::Bounds($h);[TrayPadFeaturesNative]::Pixel($r.l+45,$r.t+4)}
 function SelectWheel($picker){
  $null=WaitFor {[TrayPadFeaturesNative]::GetForegroundWindow() -eq $picker} 'Picker did not own foreground.'
  Start-Sleep -Milliseconds 350
  $point=[TrayPadFeaturesNative]::WheelPoint($picker)
  $hex=[TrayPadFeaturesNative]::GetDlgItem($picker,3)
  $old=[TrayPadFeaturesNative]::Text($hex)
  [TrayPadFeaturesNative]::SetCursorPos($point[0],$point[1])|Out-Null
  Start-Sleep -Milliseconds 100
  Need ($old -match '^#[0-9A-Fa-f]{6}$') 'Could not read actual RGB edit.'
  [TrayPadFeaturesNative]::Click($point[0],$point[1])
  Start-Sleep -Milliseconds 500
  $after=[TrayPadFeaturesNative]::Text($hex)
  Emit @{step='wheel_click_once';before=$old;after=$after;x=$point[0];y=$point[1]}
  $null=WaitFor { [TrayPadFeaturesNative]::Text($hex) -ne $old } 'Actual wheel click did not update RGB text.'
  Emit @{step='wheel_point';x=$point[0];y=$point[1];before=$old;after=[TrayPadFeaturesNative]::Text($hex)}
 }
 # Keyboard opens the same picker, Escape cancels without persisting.
 Foreground $h;[TrayPadFeaturesNative]::ChromeKey(0x43)
 $keyWheel=WaitFor {$w=[TrayPadFeaturesNative]::FindWindow('TrayPadAccentPicker','TrayPad accent');if([TrayPadFeaturesNative]::Owns($w,[uint32]$p.Id) -and [TrayPadFeaturesNative]::IsWindowVisible($w)){$w}} 'Keyboard picker failed.'
 $null=WaitFor {[TrayPadFeaturesNative]::GetForegroundWindow() -eq $keyWheel} 'Keyboard picker did not own foreground.'
 [TrayPadFeaturesNative]::Key(27)
 $null=WaitFor {![TrayPadFeaturesNative]::IsWindowVisible($keyWheel)} 'Keyboard-opened picker did not close.'
 $accent=Join-Path $data 'accent.txt'
 $wheel=OpenPicker $p $h;SelectWheel $wheel
 $null=WaitFor {(AccentPixel $h) -ne $red} 'Wheel did not preview a new accent.'
 $selected=AccentPixel $h
 ClickButton $wheel 2
 $null=WaitFor {!(Test-Path $accent) -and (AccentPixel $h) -eq $red} 'Cancel did not revert without saving.'
 $wheel=OpenPicker $p $h;SelectWheel $wheel
 $null=WaitFor {(AccentPixel $h) -ne $red} 'Second wheel selection did not preview.'
 $selected=AccentPixel $h;ClickButton $wheel 1
 $null=WaitFor {(Test-Path $accent) -and !( [TrayPadFeaturesNative]::IsWindowVisible($wheel))} 'Apply did not save and close.'
 Need ((AccentPixel $h) -eq $selected) 'Apply discarded preview.'
 Emit @{step='accent';preview=$true;cancel=$true;apply=$true;selected=$selected.ToString('X8')}
 Foreground $h;TabClick $h
 $rich=WaitFor {
  $e=[TrayPadFeaturesNative]::FindWindowEx($h,[IntPtr]::Zero,'RICHEDIT50W',$null)
  if([TrayPadFeaturesNative]::IsWindowVisible($e)){$e}
 } 'Actual tab double-click did not open editable Markdown.'
 Need ((Get-Content $format -Raw).Trim() -eq 'traypad-format-v1 md') 'Markdown mode not persisted.'
 Need ((Get-FileHash $note).Hash -eq $initialHash) 'Mode toggle rewrote original note.'
 Foreground $h
 [TrayPadFeaturesNative]::AppendX()
 $null=WaitFor { [IO.File]::ReadAllText($note) -ceq ($source+'x') } 'Markdown editor did not save an actual keyboard edit as source.'
 $editedHash=(Get-FileHash $note).Hash
 Emit @{step='markdown_edit';source_preserved=$true;keyboard_saved=$true;hash=$editedHash}
 # Native middle-click closes the only tab; native undo reopens the same note ID.
 $tab=[TrayPadFeaturesNative]::GetDlgItem($h,100);$r=[TrayPadFeaturesNative]::Bounds($tab)
 [TrayPadFeaturesNative]::MiddleClick([int](($r.l+$r.r)/2),[int](($r.t+$r.b)/2))
 $null=WaitFor { [TrayPadFeaturesNative]::IsWindowVisible([TrayPadFeaturesNative]::FindWindowEx($h,[IntPtr]::Zero,'EDIT',$null)) } 'Middle-click did not close Markdown to a new plain tab.'
 $undo=[TrayPadFeaturesNative]::GetDlgItem($h,113);$r=[TrayPadFeaturesNative]::Bounds($undo)
 [TrayPadFeaturesNative]::Click([int](($r.l+$r.r)/2),[int](($r.t+$r.b)/2))
 $null=WaitFor { [TrayPadFeaturesNative]::IsWindowVisible([TrayPadFeaturesNative]::FindWindowEx($h,[IntPtr]::Zero,'RICHEDIT50W',$null)) } 'Undo did not reopen the same Markdown note.'
 Need ((Get-FileHash $note).Hash -eq $editedHash -and (Get-Content $format -Raw).Trim() -eq 'traypad-format-v1 md') 'Closing/reopening changed source or mode.'
 Emit @{step='close_undo';mode_preserved=$true;source_preserved=$true}
 Foreground $h
 $normal=[TrayPadFeaturesNative]::Bounds($h);RedClick $h
 $null=WaitFor { $r=[TrayPadFeaturesNative]::Bounds($h); ($r.b-$r.t) -le [Math]::Ceiling(24*$dpi/96) } 'Could not roll up before restart.'
 CloseApp $p $h
 Need ((Get-Content $place -Raw).Trim() -eq ("traypad-window-v2 {0} {1} {2} {3} {4}" -f $normal.l,$normal.t,($normal.r-$normal.l),($normal.b-$normal.t),$dpi)) 'Exit while rolled stored collapsed geometry.'
 $p=OpenApp;$h=OwnedWindow $p
 $reopened=[TrayPadFeaturesNative]::Bounds($h)
 Need ($reopened.l -eq $normal.l -and $reopened.t -eq $normal.t -and ($reopened.r-$reopened.l) -eq ($normal.r-$normal.l) -and ($reopened.b-$reopened.t) -eq ($normal.b-$normal.t)) 'Restart after rolled exit lost expanded geometry.'
 Emit @{step='rolled_restart';geometry_preserved=$true}
 Need ([TrayPadFeaturesNative]::Topmost($h)) 'Topmost did not survive restart.'
 Need ((AccentPixel $h) -eq $selected) 'Accent did not survive restart.'
 $rich=WaitFor {
  $e=[TrayPadFeaturesNative]::FindWindowEx($h,[IntPtr]::Zero,'RICHEDIT50W',$null)
  if([TrayPadFeaturesNative]::IsWindowVisible($e)){$e}
 } 'Markdown mode did not survive restart.'
 Need ((Get-FileHash $note).Hash -eq $editedHash) 'Restart rewrote source.'
 Foreground $h;TabClick $h 101
 $null=WaitFor {
  $e=[TrayPadFeaturesNative]::FindWindowEx($h,[IntPtr]::Zero,'EDIT',$null)
  [TrayPadFeaturesNative]::IsWindowVisible($e)
 } 'Double-click did not restore plain editable text.'
 Need ((Get-Content $format -Raw).Trim() -eq 'traypad-format-v1 txt' -and (Get-FileHash $note).Hash -eq $editedHash) 'Plain conversion rewrote source.'
 Emit @{step='restart_and_plain';topmost_persisted=$true;markdown_persisted=$true;plain_bytes_preserved=$true}
 $menuCheck2=MenuSelect $p $h $true
 Emit @{step='menu_off';checked_state=$menuCheck2;topmost=$false}
 CloseApp $p $h
 $p=OpenApp;$h=OwnedWindow $p
 Need (![TrayPadFeaturesNative]::Topmost($h)) 'Disabled topmost did not persist.'
 Need ([TrayPadFeaturesNative]::IsWindowVisible([TrayPadFeaturesNative]::FindWindowEx($h,[IntPtr]::Zero,'EDIT',$null))) 'Plain mode did not survive restart.'
 CloseApp $p $h
 # Docking interaction uses the actual native popup, not a direct command ID.
 function FindOwnedItem($p,[string]$name){
  $candidate=[IntPtr]::Zero
  do {
   $candidate=[TrayPadFeaturesNative]::FindWindowEx([IntPtr]::Zero,$candidate,'#32768',$null)
   if([TrayPadFeaturesNative]::Owns($candidate,[uint32]$p.Id)){
    $item=[TrayPadFeaturesNative]::FindMenuItem($candidate,$name)
    if($null -ne $item){return ,$item}
   }
  }while($candidate -ne [IntPtr]::Zero)
 }
 function DockMenu($p,$h,[string]$name){
  Need ([TrayPadFeaturesNative]::Owns($h,[uint32]$p.Id)) 'Dock menu target is not owned.'
  $w=[TrayPadFeaturesNative]::Work($h)
  [TrayPadFeaturesNative]::SetCursorPos([int](($w.l+$w.r)/2),[int](($w.t+$w.b)/2))|Out-Null
  Need ([TrayPadFeaturesNative]::PostMessage($h,0x8001,[UIntPtr]::new(1),[IntPtr]::new(0x205))) 'Cannot open dock menu.'
  if($name -ne 'Undock'){
   $parent=WaitFor { FindOwnedItem $p 'Dock' } 'Dock submenu not accessible.'
   [TrayPadFeaturesNative]::SetCursorPos($parent[0],$parent[1])|Out-Null
  }
  $item=WaitFor { FindOwnedItem $p $name } "Dock menu item $name not accessible."
  [TrayPadFeaturesNative]::Click($item[0],$item[1])
  return [bool]($item[2] -band 0x10)
 }
 function ModeGeometry($h,[string]$mode){
  $r=[TrayPadFeaturesNative]::Bounds($h);$w=[TrayPadFeaturesNative]::Work($h)
  $x=switch($mode){'Left'{$w.l};'Center'{$w.l+[Math]::Floor(($w.r-$w.l-($r.r-$r.l))/2)};'Right'{$w.r-($r.r-$r.l)}}
  ($r.l -eq $x -and $r.b -eq $w.b)
 }
 function IsMode($file,[string]$mode){
  (Test-Path -LiteralPath $file) -and ((Get-Content -LiteralPath $file -Raw) -match "^traypad-docking-v1 $mode ")
 }
 function SameRect($a,$b){$a.l -eq $b.l -and $a.t -eq $b.t -and $a.r -eq $b.r -and $a.b -eq $b.b}
 $p=OpenApp;$h=OwnedWindow $p;Foreground $h
 $dpi=[TrayPadFeaturesNative]::GetDpiForWindow($h)
 $dockFile=Join-Path $data 'docking.txt'
 Need (!(Test-Path -LiteralPath $dockFile)) 'Default right profile unexpectedly created companion.'
 Need (ModeGeometry $h 'Right') 'Legacy profile is not right-docked.'
 Need (!(DockMenu $p $h 'Left')) 'Inactive Left alignment was checked.'
 $null=WaitFor {(ModeGeometry $h 'Left') -and (IsMode $dockFile 'left')} 'Left dock failed.'
 Need (DockMenu $p $h 'Left') 'Active Left alignment was not checked.'
 Foreground $h
 $left=[TrayPadFeaturesNative]::Bounds($h);$work=[TrayPadFeaturesNative]::Work($h)
 $step=if($left.r+32 -le $work.r){32}else{-32}
 [TrayPadFeaturesNative]::Drag($left.r-[int][Math]::Ceiling(4*$dpi/96),$left.t+[int][Math]::Ceiling(48*$dpi/96),$step,0)
 $null=WaitFor {$r=[TrayPadFeaturesNative]::Bounds($h);$r.r-$left.r -eq $step -and (ModeGeometry $h 'Left')} 'Left right-strip resize failed.'
 Need (!(DockMenu $p $h 'Center')) 'Inactive Center alignment was checked.'
 $null=WaitFor {(ModeGeometry $h 'Center') -and (IsMode $dockFile 'center')} 'Center dock failed.'
 Need (DockMenu $p $h 'Center') 'Active Center alignment was not checked.'
 Foreground $h
 $center=[TrayPadFeaturesNative]::Bounds($h)
 $step=if($center.r+32 -le $work.r -and $center.l-32 -ge $work.l){32}else{-32}
 [TrayPadFeaturesNative]::Drag($center.r-[int][Math]::Ceiling(4*$dpi/96),$center.t+[int][Math]::Ceiling(48*$dpi/96),$step,0)
 $null=WaitFor {$r=[TrayPadFeaturesNative]::Bounds($h);($r.r-$r.l)-($center.r-$center.l) -eq 2*$step -and (ModeGeometry $h 'Center')} 'Center symmetric resize failed.'
 Need (!(DockMenu $p $h 'Right')) 'Inactive Right alignment was checked.'
 $null=WaitFor {(ModeGeometry $h 'Right') -and (IsMode $dockFile 'right')} 'Right dock failed.'
 $before=[TrayPadFeaturesNative]::Bounds($h)
 Need ([TrayPadFeaturesNative]::SetWindowPos($h,[IntPtr]::Zero,$before.l-12,$before.t-12,0,0,0x15)) 'External move request failed.'
 $null=WaitFor {SameRect $before ([TrayPadFeaturesNative]::Bounds($h))} 'Docked external move was not refused.'
 $null=DockMenu $p $h 'Undock'
 $null=WaitFor {(IsMode $dockFile 'floating')} 'Undock was not persisted.'
 Need (SameRect $before ([TrayPadFeaturesNative]::Bounds($h))) 'Undock jumped or resized.'
 $keyStep=[int][Math]::Ceiling(16*$dpi/96)
 Need ($before.t-$work.t -ge $keyStep+24) 'Guest work area too small for keyboard growth and drag.'
 Foreground $h
 [TrayPadFeaturesNative]::ChromeKey(0x26)
 $null=WaitFor {$r=[TrayPadFeaturesNative]::Bounds($h);$r.t -eq $before.t-$keyStep -and $r.b -eq $before.b -and $r.l -eq $before.l -and $r.r -eq $before.r} 'Floating keyboard growth failed at the bottom edge.'
 $before=[TrayPadFeaturesNative]::Bounds($h)
 Need ($before.l-$work.l -ge 24 -and $before.t-$work.t -ge 24) 'Guest work area too small for floating drag fixture.'
 Foreground $h
 [TrayPadFeaturesNative]::Drag($before.l+60,$before.t+[int][Math]::Ceiling(9*$dpi/96),-24,-24)
 $null=WaitFor {$r=[TrayPadFeaturesNative]::Bounds($h);$r.l -eq $before.l-24 -and $r.t -eq $before.t-24 -and ($r.r-$r.l) -eq ($before.r-$before.l) -and ($r.b-$r.t) -eq ($before.b-$before.t)} 'Floating top strip did not move.'
 $floating=[TrayPadFeaturesNative]::Bounds($h)
 [TrayPadFeaturesNative]::Drag([int](($floating.l+$floating.r)/2),$floating.b-[int][Math]::Ceiling(4*$dpi/96),0,-16)
 $null=WaitFor {$r=[TrayPadFeaturesNative]::Bounds($h);$r.t -eq $floating.t -and $r.b -eq $floating.b-16} 'Floating bottom strip resize failed.'
 $floating=[TrayPadFeaturesNative]::Bounds($h)
 Need ([TrayPadFeaturesNative]::SetWindowPos($h,[IntPtr]::Zero,$floating.l+8,$floating.t+8,0,0,0x15)) 'External floating move request failed.'
 $null=WaitFor {$r=[TrayPadFeaturesNative]::Bounds($h);$r.l -eq $floating.l+8 -and $r.t -eq $floating.t+8} 'Floating external move was refused.'
 $floating=[TrayPadFeaturesNative]::Bounds($h)
 RedClick $h
 $null=WaitFor {$r=[TrayPadFeaturesNative]::Bounds($h);$r.b-$r.t -le [Math]::Ceiling(24*$dpi/96)} 'Floating roll failed.'
 $rolled=[TrayPadFeaturesNative]::Bounds($h)
 Start-Sleep -Milliseconds ([TrayPadFeaturesNative]::GetDoubleClickTime()+100)
 [TrayPadFeaturesNative]::Drag($rolled.l+60,$rolled.t+[int][Math]::Ceiling(9*$dpi/96),-8,-8)
 $null=WaitFor {$r=[TrayPadFeaturesNative]::Bounds($h);$r.l -eq $rolled.l-8 -and $r.t -eq $rolled.t-8} 'Rolled floating drag failed.'
 CloseApp $p $h
 $p=OpenApp;$h=OwnedWindow $p
 $restored=[TrayPadFeaturesNative]::Bounds($h)
 Need (($restored.r-$restored.l) -eq ($floating.r-$floating.l) -and ($restored.b-$restored.t) -eq ($floating.b-$floating.t)) 'Floating rolled restart lost expanded geometry.'
 Need ((Get-FileHash $note).Hash -eq $editedHash) 'Docking changed note bytes.'
 [TrayPadFeaturesNative]::ShowWindow($h,6)|Out-Null
 $null=WaitFor {[TrayPadFeaturesNative]::IsIconic($h)} 'Unable to create minimized fixture.'
 $null=DockMenu $p $h 'Left'
 Need ([TrayPadFeaturesNative]::IsIconic($h)) 'Selecting dock unexpectedly restored minimized window.'
 [TrayPadFeaturesNative]::ShowWindow($h,9)|Out-Null
 $null=WaitFor {(ModeGeometry $h 'Left') -and (IsMode $dockFile 'left')} 'Minimized dock choice was not applied on restore.'
 Need ([TrayPadFeaturesNative]::PostMessage($h,0x8001,[UIntPtr]::new(1),[IntPtr]::new(0x202))) 'Cannot hide through tray event.'
 $null=WaitFor {![TrayPadFeaturesNative]::IsWindowVisible($h)} 'Editor did not hide.'
 $null=DockMenu $p $h 'Center'
 $null=WaitFor {(ModeGeometry $h 'Center') -and (IsMode $dockFile 'center')} 'Hidden dock choice failed.'
 Need (![TrayPadFeaturesNative]::IsWindowVisible($h)) 'Selecting dock unexpectedly showed a hidden editor.'
 Need ([TrayPadFeaturesNative]::PostMessage($h,0x8001,[UIntPtr]::new(1),[IntPtr]::new(0x202))) 'Cannot restore through tray event.'
 $null=WaitFor {[TrayPadFeaturesNative]::IsWindowVisible($h)} 'Editor did not restore.'
 Need (ModeGeometry $h 'Center') 'Hidden mode did not survive restoration.'
 Emit @{step='docking';left=$true;center=$true;right=$true;floating_move=$true;no_jump=$true;bottom_resize=$true;rolled_move_restart=$true;native_popup_checks=$true;external_move=$true;minimized_pending=$true;hidden_mode=$true}
 CloseApp $p $h
 # Separate synthetic v2 profile with five closed notes; undo must restore 4,3,2 only.
 $appdata=Join-Path $trial 'legacy-appdata';$legacy=(New-Item -ItemType Directory -Path (Join-Path $appdata 'TrayPad')).FullName
 [IO.File]::WriteAllText((Join-Path $legacy 'tabs.txt'),"traypad-tabs-v2 5 1 5 5 0 1 2 3 4")
 $notes=@{}
 for($i=0;$i -lt 6;$i++){ $name=if($i -eq 0){'notes.txt'}else{"note-$($i+1).txt"};$file=Join-Path $legacy $name;[IO.File]::WriteAllText($file,"fixture note $i");$notes[$file]=(Get-FileHash $file).Hash }
 $p=OpenApp;$h=OwnedWindow $p
 foreach($id in @(4,3,2)){
   Start-Sleep -Milliseconds ([TrayPadFeaturesNative]::GetDoubleClickTime()+100)
   Foreground $h;ClickButton $h 113
   $null=WaitFor {$t=(Get-Content (Join-Path $legacy 'tabs.txt') -Raw).Trim() -split '\s+';$t[0] -eq 'traypad-tabs-v3' -and [int]$t[1] -eq $id} "Undo did not restore $id."
   Emit @{step="undo_restored";note_id=$id;double_click_ms=[TrayPadFeaturesNative]::GetDoubleClickTime()}
 }
 $metadata=Get-Content (Join-Path $legacy 'tabs.txt') -Raw
 ClickButton $h 113;Start-Sleep -Milliseconds 150
 Need ((Get-Content (Join-Path $legacy 'tabs.txt') -Raw) -ceq $metadata) 'Fourth undo reopened archived history.'
 CloseApp $p $h;$p=OpenApp;$h=OwnedWindow $p
 ClickButton $h 113;Start-Sleep -Milliseconds 150
 Need ((Get-Content (Join-Path $legacy 'tabs.txt') -Raw) -ceq $metadata) 'Archived history became undoable after restart.'
 foreach($file in $notes.Keys){Need ((Get-FileHash $file).Hash -eq $notes[$file]) 'Legacy note changed.'}
 CloseApp $p $h
 Emit @{step='undo_three_legacy';lifo=$true;archived_bytes_preserved=$true;restart=$true}
 # A separate v2 profile proves a rapid native double-click produces
 # exactly two Undo actions (not one and not three), then rapid Add too.
 $appdata=Join-Path $trial 'rapid-appdata';$rapid=(New-Item -ItemType Directory -Path (Join-Path $appdata 'TrayPad')).FullName
 [IO.File]::WriteAllText((Join-Path $rapid 'tabs.txt'),"traypad-tabs-v2 5 1 5 5 0 1 2 3 4")
 for($i=0;$i -lt 6;$i++){ $name=if($i -eq 0){'notes.txt'}else{"note-$($i+1).txt"};[IO.File]::WriteAllText((Join-Path $rapid $name),"fixture note $i") }
 $p=OpenApp;$h=OwnedWindow $p;Foreground $h
 $button=[TrayPadFeaturesNative]::GetDlgItem($h,113);$r=[TrayPadFeaturesNative]::Bounds($button)
 [TrayPadFeaturesNative]::DoubleClick([int](($r.l+$r.r)/2),[int](($r.t+$r.b)/2))
 Start-Sleep -Milliseconds 350
 $t=(Get-Content (Join-Path $rapid 'tabs.txt') -Raw).Trim() -split '\s+'
 Need ($t[0] -ceq 'traypad-tabs-v3' -and [int]$t[1] -eq 3 -and [int]$t[2] -eq 3) 'Rapid Undo must restore exactly two tabs.'
 Start-Sleep -Milliseconds ([TrayPadFeaturesNative]::GetDoubleClickTime()+100)
 Foreground $h
 $button=[TrayPadFeaturesNative]::GetDlgItem($h,112);$r=[TrayPadFeaturesNative]::Bounds($button)
 [TrayPadFeaturesNative]::DoubleClick([int](($r.l+$r.r)/2),[int](($r.t+$r.b)/2))
 Start-Sleep -Milliseconds 350
 $t=(Get-Content (Join-Path $rapid 'tabs.txt') -Raw).Trim() -split '\s+'
 Need ($t[0] -ceq 'traypad-tabs-v3' -and [int]$t[1] -eq 7 -and [int]$t[2] -eq 5) 'Rapid Add must create exactly two tabs.'
 CloseApp $p $h
 Emit @{step='rapid_double_click_buttons';undo_exactly_two=$true;add_exactly_two=$true}
 Emit @{pass=$true;exe_sha256=$Sha256;build=$win.CurrentBuildNumber;native_pointer_roll_restore=$true;anchored_resize=$true;docking_modes=$true;rolled_no_drag_hide_show_exit_relaunch=$true;accent_preview_cancel_apply_restart=$true;undo_three_legacy_restart=$true;rapid_add_undo=$true;topmost_hide_show=$true;closed_note_format_follows_id=$true;native_pointer_tab_toggle=$true;editable_markdown_keypress_saved=$true;source_preserved=$true;restart_persistence=$true;topmost_menu_check_accessible=($menuCheck1 -and $menuCheck2);physical_mouse=$false}
} catch {Emit @{pass=$false;message=$_.Exception.Message;line=$_.InvocationInfo.ScriptLineNumber};throw}
finally {
 foreach($p in $children){if(!$p.HasExited){$p.Kill();$null=$p.WaitForExit(4000)}}
 if($priorDpi -ne [IntPtr]::Zero){[TrayPadFeaturesNative]::SetThreadDpiAwarenessContext($priorDpi)|Out-Null}
 if($port){$port.Dispose()}
}
