# Docking storage successor (source only)

> Source successor: the 1.6.0 candidate now activates the placement and
> persistence modules in Windows. The original storage-slice design below is
> retained as a record of the tested parent. Native compilation and behavior
> still require qualification on the exact successor. Minimized selections
> are queued until normal-window restoration; the popup identifies a pending
> selection and does not report it checked as active before placement succeeds.
> The expanded floating position is retained in the companion, not inferred
> from the legacy window file on restart.


Issue #12 remains open. The existing right-anchored native application is
unchanged. The new test-only storage adapter uses the foundation parser and
encoder; it does not initialize or alter a user's live profile.

## Storage contract

- Take a bounded snapshot (257 bytes to detect any input over 256 bytes).
  A missing companion means legacy right mode. Read errors are not missing.
  Invalid, oversized and future-format files are not writable through the adapter.
- Match exact original bytes before staging and again before committing. A
  missing companion is published by creating a same-directory hard link
  without replacing a competing creator. A recognized companion is replaced
  with a same-directory rename after the temporary file has been flushed.
  Filesystems without the required operations must fail closed.
- Native activation must remain under the existing single-instance ownership
  and use only the application's profile directory. The comparison and rename
  are not a transaction against uncooperative external edits between the final
  reread and rename. Symlink metadata checks are not held-handle authorization.
  Power-loss durability and cleanup of a temporary file left by a crashed
  writer are not established.
- The previous companion snapshot remains the caller's source of authority
  on a failed save. Do not fall back to an unconditional write. Keep
  window.txt separate. A write refusal must not overwrite notes or
  silently claim the change was made persistent.

Four new fixture tests are authored, not executed: all modes plus legacy
window bytes, malformed/future/oversized data, stale exact bytes (including
equivalent parsed content), and a nonfile/invalid preference. The nine
foundation tests are also unrun here. Compile, clippy, NTFS native replacement
and interruption tests remain required.

## Native integration sequence, after source tests and clippy

1. Add a mode preference and separately retained expanded floating rectangle
   to State. Read the companion after acquiring the existing instance mutex;
   keep missing/valid/invalid/read-error states distinct. Do not write on
   loading legacy or unreadable preferences. Read the existing window.txt
   for legacy compatibility. Defer normalization until a real placement
   succeeds, and keep the last-known expanded size on hide, minimize or roll.
2. In tray.rs, create a checked Left/Center/Right Dock submenu (no check while
   floating), and an Undock action. Use a distinct command/message for each;
   own submenu handles until transferred to the parent menu. Preserve
   Always On Top, Exit, click-to-toggle and keyboard focus return.
   Do not mutate State during TrackPopupMenu. Post the command to window_proc
   so its transition is centralized after the popup closes.
3. Split anchor_target/position_anchor into explicit dock positioning and
   floating placement/recovery. Route show, restore, Explorer restart and
   WM_SETTINGCHANGE/WM_DISPLAYCHANGE through the active mode. Only docked
   WM_WINDOWPOSCHANGED may force an anchor. Floating movement must not simply
   call the old right-anchoring routine. Separate intentional positioning
   from external moves, do not save from reentrant size messages, and validate
   SetWindowPos/readback. When minimized, do not use iconic bounds; defer
   applying placement until restore. Undock while visible must preserve the
   exact rectangle. For rolled floating mode, store expanded height and
   current strip origin; recover on explicit expansion if needed.
4. Replace ResizeDrag.vertical and strip_at's Boolean with the foundation's
   Action and Region, respecting close button and child-control geometry.
   WM_LBUTTONDOWN/MOUSEMOVE/UP and capture/cancel paths own the gesture.
   Use both DPI-scaled drag thresholds for moving, relevant axis for sizing,
   and retain drag history for double-click suppression. Paint only active
   resize strips; top-bar right click still opens accent and top double-click
   still rolls. Floating bottom strip must remain reachable under the tab bar.
   Docked side resize keeps anchor; center doubles edge displacement.
5. During floating drag, permit crossing monitor boundaries without clamping
   to the start monitor. WM_DPICHANGED currently cancels drag and reanchors;
   instead apply the suggested floating rectangle once, update actual DPI
   and rebase any active movement origin only after successful readback.
   Recover on explicit drag end, restore or changed work area. Reconcile
   rolled and expanded coordinates, and never persist iconic or partial
   transition bounds. Keep shortcut and native system command behavior
   coherent with explicit territory of docked versus floating.
6. Save the chosen mode and verified expanded placement through Snapshot
   only after valid geometry. For native failure, do not commit preference;
   for storage failure, surface a clear failure and restore prior state
   when possible, or explain that the change is session-only. Preserve
   existing notes, tabs and unrelated profile files. Add deterministic
   failed-placement, failed-save, stale-generation and interruption tests
   before enabling the mode in a candidate.
7. Extend the existing guest-only Test-WindowFeatures, Test-TaskbarToggle,
   and Test-HiddenTrayUpdate checks rather than creating a second native
   harness. Require exact payload checks for all menu modes, hidden/minimized/
   rolled transitions, actual strip gestures, shortcut and tray navigation,
   restart/downgrade/upgrade, failed saves and state preservation. Exercise
   100/125/150/175/200% scales, small work areas and negative coordinates.
   Synthetic geometry tests cannot qualify monitor switching or native
   mixed-DPI behavior. Do not release before all applicable gates pass.

Current blockers are deliberate: the pure foundation has not been compiled
or tested; the running application still reanchors on every position change.
Activating only the new tray item would immediately redock a floating window,
and activating settings alone would persist a mode the native application
cannot yet honor. In particular, the current DPI handler cancels capture and
applies legacy anchor geometry instead of using the floating suggested rect.
This adapter remains test-only until those connected routes are reviewed.
