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

Use an independently authorized strict disposable guest and reviewed transient read-only fixture transfer. Verify the exact copied bytes, detach the share, then use an ordinary permitted interactive launch route. Do not mount optical media or change PowerShell execution policy. If the signed fixture or observer script cannot execute under the existing policy, preserve the actual refusal and hold the gate; do not use another route to evade it. Keep the installer visible and calibrate the observer within the authorized guest.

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

## Docking candidate (1.6.0)

Test-WindowFeatures now includes actual native popup selection and inspection,
Left and Center side-strip sizing, default Right, exact no-jump Undock,
top-strip drag, bottom-strip resizing, floating external movement, folded
floating drag/restart, hidden mode selection and minimized selection applied
on restore. The existing anchored and note/format tests still run first. The
guest desktop must have enough usable area for the specified pointer deltas;
do not waive minimum geometry assertions if it does not.

The script uses synthetic profiles and the existing offline guest guard.
Run against the exact staged executable at every supported display scale.
Separate real multi-monitor mixed-DPI qualification is still required.
These are authored assertions, not verified results.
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


### Exact staged-runtime hidden predecessor fixture

`Start-HiddenTrayPredecessor.ps1` and `Test-HiddenTrayUpdate.ps1`
qualify a disposable, offline Windows 11 guest only. Use the unchanged
public 1.5.0 package for the 1.6.0 candidate, exact same publisher pin and literal mixed-separator
installation receipt; preselect desktop-off and startup-on with Start Menu on.
Seed only synthetic note and settings files and provide their exact manifest.
Run each hidden mode (startup tray and dismissal) from a verified predecessor
baseline. Verify exact previous and candidate payload/Setup and the two
calibrated observer hashes, record old/new PID ownership and zero-click
completion, and independently review initial visible frames. The candidate
must preserve legacy profile hashes before deliberate graceful exit; after
exit, only the intended v1-to-v2 placement migration may change, and it must
match the actual anchored physical rectangle and DPI. Re-run installed Windows
Settings removal and registered uninstall separately; no installer is
qualified by source tests alone.

AppWrap 1.16.4 hosted-stage-only provenance permits a private synthetic
qualification build using `-QualificationOnly`. The ordinary build command
fails closed until its exact runtime is independently verified in the public
AppWrap MSI and the pin is updated. The private Setup is not a public release.


## Exact shortcut naming and upgrade migration (1.6 candidate, held)

New Desktop and Start Menu shortcuts are both `TrayPad.lnk`; independent receipt choices are `desktop:TrayPad` and `start_menu:TrayPad`. Startup remains `Start TrayPad at login.lnk`. The public 1.5.0 predecessor uses `TrayPad Desktop.lnk` and `desktop:TrayPad Desktop`. Existing tests deliberately refer to that legacy name only when verifying predecessor or absence/migration. The old explicit desktop-off value must remain off after upgrade. An additional true predecessor desktop-on migration and foreign links at either old/new name require the synthetic native migration assertions documented in `SHORTCUT-MIGRATION-GATE.md`. No manual cleanup or user desktop interaction is an acceptance path. Current pinned AppWrap 1.16.4 supports equal names by location, but its automatic upgrade path refuses removing an enabled previous shortcut key and cannot transfer a renamed false choice. This is a release hold, not a passed test. Do not use old fixture execution-policy override instructions or bypass any policy refusal. Use an independently approved strict guest and ordinary permitted launch path.
