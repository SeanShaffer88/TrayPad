# Native Windows qualification

Use a fresh disposable Windows 11 VirtualBox guest with no enabled network
adapters, shared folders, clipboard or drag-and-drop. Never run the installer
lifecycle on the host or in a guest containing real notes.

## Installer console visibility (1.4.1+)

The review gate is external to the application. Collect exact candidate Setup
and exact released predecessor Setup from verified stage/release; give the
fixture media the following names:

- TrayPadFixedSetup.exe
- TrayPadPreviousSetup.exe
- Test-InstallerLifecycle.ps1, Test-SetupWizard.ps1, Test-TaskbarToggle.ps1
- Watch-InstallerConsoles.ps1, Run-ConsoleObserverControl.ps1 (reviewed reusable
  observer and controls; source maintained separately with the validation tools)
- pins.json with exact lowercase SHA-256 values:

```json
{
  "setup": "<candidate setup SHA-256>",
  "exe": "<candidate installed payload SHA-256>",
  "previous": "<previous setup SHA-256>",
  "previous_exe": "<previous installed payload SHA-256>",
  "key": "<public AppWrap publisher key pin>",
  "observer": {
    "Watch-InstallerConsoles.ps1": "<reviewed watcher SHA-256>",
    "Run-ConsoleObserverControl.ps1": "<reviewed control SHA-256>"
  }
}
```

Use fixture-only optical media and a hidden WScript launcher in the guest
so that no unrelated console is visible. The installer UI itself is not hidden.
For example, with optical media at D:, launch this VBS from Win+R:

```vbscript
Set shell = CreateObject("WScript.Shell")
shell.Run """C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe"" -NoProfile -NonInteractive -WindowStyle Hidden -ExecutionPolicy Bypass -File ""D:\Test-InstallerLifecycle.ps1"" -SettingsRemoval", 0, False
```

Require the complete COM1 receipt, including calibrated visible and hidden
controls; zero new visible windows and zero nonbaseline show signals; actual
clean installer Exit and all wizard pages, opt-in startup shortcut and default
off; exact installed native taskbar test; registered removal; ordinary graphical
same-identity upgrade of a running predecessor, one verified replacement process and persisted explicit desktop-off/startup-on choices; and native Windows Installed Apps
removal when the runner reports settings-removal-ready. Complete that final
removal in the isolated guest via the real Settings interface. The eight
synthetic profile files must survive byte-for-byte. Keep the old runtime's
predecessor setup outside the final runtime observation window.

The watcher uses native show/hide/foreground WinEvent hooks plus 15 ms polling.
A positive control must show a detectable console; a hidden control must not.
The window observer certifies its measured guest interval, not every system
configuration. It cannot prove absence of windows on the UAC secure desktop,
windows too brief for event/poll delivery, or unrelated apps with unrecognized
window classes. Native Settings removal is separate from direct registered
command testing; removing the optional SettingsRemoval switch is not equivalent.
Actual window visibility, installation success and source/payload provenance
are separate release gates.

Use Test-WindowFeatures.ps1 for the exact standalone ZIP after extraction and
relocation; this independently tests the note editor's source preservation and
window/tab native behavior rather than inferring it from installer success.

## Anchored editor candidate

The existing guest-only Test-WindowFeatures and Test-TaskbarToggle scripts
exercise real pointer resizing, roll/restore/no free drag, X hides instead of
exit, color wheel preview / cancel / apply / restart, and the v2-to-v3
three-undo migration without rewriting source. Their new assertions require
the anchored candidate, not the 1.4.1 package. The explicit -Baseline taskbar
probe still tests the previous minimize failure. In a qualified guest, repeat
native controls on a small work area, changed taskbar/work area and mixed DPI
monitors, including unplug/reconfigure and negative monitor coordinates.
Capture only the synthetic guest window, including the picker and rolled bar.

The installer lifecycle script's fixed 1.4.1 receipts are historical until a
new exact versioned candidate and runtime are staged. For that candidate,
require all original gates, explicitly qualify hidden running TrayPad update,
and compare all unchanged note/format/zoom/topmost hashes. The expanded
window placement's intentional v1-to-v2 migration must be checked against the
actual window rectangle, work area and DPI; do not waive preservation or
silently accept arbitrary changed metadata. No host installation or real
profile is needed.
