# Docking foundation (implementation in progress)

This is the first source slice for issue #12. It does not change the running
application. The new pure module is included in test targets only until native
integration and validation. Existing right docking and window.txt are unchanged.

## Contract for the native integration

- The default is right docking. Docked geometry uses the selected monitor's
  usable work area, not its raw display area. Left and right keep their edge,
  center uses the work area's actual center each time, and all three keep
  the lower edge fixed.
- Undock returns the exact current visible rectangle and separately remembers
  expanded bounds with the visible origin. Roll-up and hidden/minimized state
  must not replace the expanded size. Rolled floating drag moves that saved
  origin; explicit expansion may recover it to the nearest work area.
- The floating mode has no automatic dock anchor. Apply a successful move
  before recording its actual position. During a drag, translate without
  pinning to the first monitor; select the appropriate monitor and recover
  at a deliberate boundary, using actual window DPI and work area.
- Hit regions and gestures are separate. The top strip moves a floating
  window, or sizes a docked one; only the top supports accent and roll-up.
  Left docking uses a right sizing strip; right docking uses a left strip;
  center sizes symmetrically. Floating supports both horizontal strips and
  a bottom height resize. The native caller identifies the close/button
  region, maintains capture and drag history, obtains system drag thresholds,
  and consumes a gesture only for its intended action.
- Add a small independent docking.txt preference. The strict versioned
  format records mode and optional expanded floating x/y/width/height/DPI.
  Legacy users and invalid/missing preferences default to right, but invalid
  or unknown companion bytes must not be overwritten. Future native code
  reads a bounded byte snapshot (256 bytes maximum), distinguishes a missing
  file from errors, checks the exact generation, then commits with supported
  atomic replacement. Do not treat encode alone as file-write authority.
  Keep the existing window.txt v2 behavior and unrelated user data unchanged.
  An old version ignores the companion; native downgrade-safe persistence
  and recovery still require verification.

## Next integration gates

1. Run the source tests and clippy on an approved resource window; address
   any issues before enabling the module in Windows builds.
2. Integrate the native tray menu (Undock and checked Left/Center/Right Dock
   submenu), preserving Show/Hide, Always On Top and Exit.
3. Integrate mode-aware placement, top/side/bottom drag regions, movement
   thresholds, and successful SetWindowPos readback. Prevent external
   movement only when docked. Handle WM_DPICHANGED's suggested rectangle
   once for floating, monitor/work-area changes, roll-up, restore and
   placement failures without saving transient geometry.
4. Implement and independently test the bounded companion persistence,
   including atomic replacement, failed writes, interrupted saves, changed
   generations, new/invalid schema preservation and downgrade/upgrade.
5. Run native Windows 11 x64 on the exact candidate: all four modes, hide,
   minimize, rolled interactions, restart, tray menu keyboard navigation,
   shortcut behavior, DPI 100/125/150/175/200%, different taskbar/work areas,
   negative origins, disconnected displays and actual mixed-DPI monitors.
   Preserve notes, tabs, colors, zoom, formats and installer state.
6. Requalify exact release files and document only the behavior independently
   verified. Do not claim the pure contract proves actual Windows interaction.

The authored source tests cover each alignment, resizing, no-jump undock,
floating movement/recovery, DPI/monitor bounds, hit-region/gesture separation,
drag thresholds, strict settings and default/no-overwrite status. They require
execution before claiming verification; no native or release results are
established by this document.
