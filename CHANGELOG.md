# Changelog

## [1.0.2] - 2026-12-20

### Added
- None.

### Changed
- None.

### Deprecated
- None.

### Removed
- None.

### Fixed
- Taskbar icon was missing or generic. The window now loads the
  embedded icon with LoadImageW at 32 px and 16 px, sets it as
  WNDCLASSEXW hIcon and hIconSm, sends WM_SETICON ICON_BIG and
  ICON_SMALL after create, and uses WS_EX_APPWINDOW so the taskbar
  button shows the icon.

### Security
- None.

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
  clean llvm-mingw route for the gnullvm target.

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
