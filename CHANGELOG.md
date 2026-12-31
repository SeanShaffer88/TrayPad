# Changelog

## 1.6.0 (candidate, qualification pending)

- Add Undock and checked Left, Center and Right docking choices in the tray menu.
- In floating mode, move using the red top bar and resize using the side and bottom strips; keep roll-up and the accent picker.
- Keep right docking for existing profiles and store the selected mode and expanded floating placement in a separate versioned preference.
- Windows native interaction, upgrade and exact package verification are pending.

## 1.5.0

- Anchor the editor to the bottom-right of the monitor work area. Resize from the top and left accent strips; roll up or restore with a double-click.
- Add an X that saves and hides, or minimizes when no tray icon is available. Keep normal graceful Exit TrayPad separate.
- Add a native color wheel with brightness and RGB input, live preview, Apply and Cancel, and readable persisted accents.
- Limit Undo Close to the latest three notes in reverse order, including after restart. Migrate old inventories without deleting note files or reusing their IDs.
- Keep editable Markdown, Always On Top and compact unlabeled tabs; preserve source notes and per-note formatting.
- Use the public AppWrap 1.16.4 runtime and signed exact-class hidden restart flag. Verified compatible upgrades preserve running and visible/hidden state, shortcut choices and user data; a closed app stays closed. A controlled pre-write failure reopened the verified prior hidden application without installation or data changes.

## 1.4.1

- Rebuild the Windows Setup with the pinned AppWrap 1.16.3 runtime to prevent
  installer PowerShell and terminal windows from appearing during installation, and allow verified removal of the existing default folder spelling.
- Leave application behavior, note storage and the existing per-user installation
  identity unchanged. The original publisher pin remains in use.

## 1.4.0

- Add a remembered Always On Top option to the tray menu.
- Double-click the darker red drag strip to roll the window up or restore its
  expanded dimensions; keep the expanded position and size on disk.
- Double-click a tab to toggle editable Markdown styling. Note source, storage
  paths and existing tab inventory remain unchanged.

## 1.3.0

- Color the draggable strip red and hide the vertical scrollbar when idle.
- Add persistent, unlabeled bottom tabs with a fixed **+** button. The original
  note starts in the first tab.
- Middle-click to close tabs. The undo arrow next to **+** reopens the latest
  closed tab without deleting its note.

## 1.2.2

- Let the taskbar button minimize and restore the frameless editor. Keep
  tray show/hide separate and preserve the last normal window position.

## 1.2.1

- Restore the taskbar button and embedded icon while the editor is visible. Tray-only startup and Esc still hide the editor without exiting.
- Keep the existing tray controls, note safeguards, and window placement.


## [1.2.0] - 2026-12-19

- Add a single-click notification-area toggle and remove the normal taskbar button.
- Save and hide the editor with Escape; exit through the notification-area menu.
- Add Ctrl+0 to reset the saved text size.
- Add an AppWrap per-user installer with optional, off-by-default login startup.

- Prevent Windows from redrawing a light border when TrayPad loses or regains focus. Edge resizing remains available.

## [1.1.0] - 2026-12-19

- Remove the native title bar and caption buttons. Drag the top strip to move and the edges to resize. Restore the last bounds within a current display.
- Select all with Ctrl+A and save and close with Esc.
- Refuse incomplete note loads, replace saved text only after writing a temporary file, and keep unsaved edits open when closing fails.

## [1.0.2] - 2026-12-19

### Fixed
- TrayPad now opens without crashing when Windows calls back into the editor while the app applies its font. Both 1.0.0 and 1.0.1 were affected.
- Saving, resizing, focusing, and zooming no longer hold a mutable state borrow when calling Windows.

## [1.0.1] - 2026-12-19

### Added
- App icon, embedded in the exe and shown in the title bar and
  taskbar.

### Changed
- None.

### Deprecated
- None.

### Removed
- None.

### Fixed
- The 1.0.0 exe did not open. It was linked with a forced local
  route that mixed two C runtime starts. 1.0.1 is linked with the
  clean llvm-mingw route for the gnullvm target. This build change did
  not fix the separate Windows callback crash. See 1.0.2.

### Security
- None.

## [1.0.0] - 2026-12-19

### Added
- One AMOLED black text window. No menus, no buttons, no status bar.
- Ctrl + scroll zooms the text size. The size is kept between runs.
- Text saves itself while typing and comes back on the next run.
- Dark title bar and dark scrollbars to match the black window.
- Pure Rust with no third-party crates, raw Win32, one small exe.

### Changed
- None.

### Deprecated
- None.

### Removed
- None.

### Fixed
- None.

### Security
- None. No network use, no telemetry. Notes stay on the local PC in
  `%APPDATA%\TrayPad\`.
