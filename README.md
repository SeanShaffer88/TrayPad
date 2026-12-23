# TrayPad

A bare AMOLED notepad for Windows: a black editor, a dark red drag strip,
and unlabeled tabs along the bottom. No editor menus or status bar; the
notification icon has a small right-click menu.

Built the TrayVault way: pure Rust, no third-party crates, raw Win32.
The standalone app is local-only and does not need an internet connection.

## Current stable release

**[TrayPad 1.4.1](https://github.com/SeanShaffer88/TrayPad/releases/tag/v1.4.1)** — Windows 11 x64.

- [Windows Setup](https://github.com/SeanShaffer88/TrayPad/releases/download/v1.4.1/TrayPad-v1.4.1-x64-Setup.exe)
- [Standalone ZIP](https://github.com/SeanShaffer88/TrayPad/releases/download/v1.4.1/TrayPad-v1.4.1-windows-x64.zip)
- [SHA-256 checksums](https://github.com/SeanShaffer88/TrayPad/releases/download/v1.4.1/SHA256SUMS.txt)

1.4.1 addresses installer terminal flashes with AppWrap 1.16.3 and preserves
existing notes and preferences. The editor features from 1.4.0 are unchanged.

## Screenshot

![TrayPad’s black, title-bar-free editor on Windows](docs/traypad-screenshot.jpg)

## Use (current stable 1.4.1)

- Click the notification-area icon once to show or hide TrayPad. Look under
  the hidden-icons arrow if Windows puts it there. Right-click for **Always On Top**
  (remembered across restarts) or **Exit TrayPad**.
- Click the taskbar button to minimize the active editor or restore it. The
  button stays while minimized, but disappears when TrayPad is hidden in the
  notification area.
- **Ctrl + A** selects all text. **Ctrl + scroll** changes the text size.
  **Ctrl + 0** restores the default 20-pixel size.
- Drag the red strip at the top to move the window. Drag an outer edge or
  corner to resize it. Double-click the red strip to roll the window up to
  just the strip; double-click again to restore the previous expanded size.
  The rolled strip stays movable. Restart opens the remembered expanded size.
- The scrollbar appears while the note scrolls and hides again when idle.
- Click **+** or press **Ctrl + T** to add a tab. Click a blank tab to switch.
  The active tab has a red underline; white lines separate the tabs.
  **Ctrl + Tab** and **Ctrl + Shift + Tab** cycle through up to 12 tabs.
  TrayPad reopens the last tab you selected. Double-click a tab to toggle plain
  text or editable Markdown. A small white dot identifies Markdown tabs; the
  red selection line still identifies the active tab. Markdown styles headings,
  lists, quotes, emphasis, strong text and code, and keeps delimiters editable.
  It is a deliberately small native syntax formatter, not a full Markdown
  renderer; all source stays plain UTF-8 and large notes remain editable.
- Middle-click a tab to close it. Click the undo arrow beside + or press
  Ctrl + Shift + T to reopen the most recently closed tab. Closed notes are
  saved, including after restart. Closing the only tab opens a blank one.
- **Esc** saves and hides the window. Text also saves as you type.
- TrayPad restores the last window position and size. If a display is gone,
  it fits the window inside a current display.

## 1.5.0 candidate — anchored editor (in development)

- The editor is fixed to the bottom-right corner of the selected monitor’s
  usable work area. The top accent strip resizes vertically; the left strip
  resizes horizontally. Double-click the top strip to roll up or restore.
  Neither strip moves the window. The X hides TrayPad after saving, or
  minimizes to the taskbar if the tray icon is unavailable. Exit TrayPad
  still closes it normally.
- Right-click the top strip to choose an accent using a color wheel, brightness
  rail, or RGB hex input. Changes preview immediately. Apply saves; Cancel
  restores the previous accent. Very dark shades are lifted enough to remain
  visible against black. The active-tab underline uses the shared accent.
- Keyboard alternatives: Ctrl+left Alt+R rolls/restores; Ctrl+left Alt+C opens the accent
  picker; Ctrl+left Alt+arrow adjusts width or height in 16-DIP steps. Esc hides.
  Right Alt (AltGr) remains available for international text input.
- Undo restores the last three closed tabs in reverse order, including after
  restart. Older closed notes and format preferences remain on disk and IDs
  are never reused. The new tab inventory reads legacy v1/v2 and saves v3 after
  a tab change; older executables cannot read v3 and will refuse it rather
  than overwrite notes. Back up the profile before a downgrade.
- Expanded width/height and DPI are saved in window format v2. The old v1
  placement is read and anchored; after restart, TrayPad opens expanded.
  The new accent preference is stored separately in `accent.txt`. Changing
  the display or work area while the picker is open cancels its unsaved preview.

This section describes source in development, not the 1.4.1 downloads above.
The signed AppWrap 1.16.4 exact-class upgrade contract is in a staged-only qualification pin; normal packaging refuses it until the public runtime is verified. Native final candidate, installer and upgrade qualification must pass before release. Physical mixed-DPI monitors remain a separate test from changing one monitor’s scale.

## Local data (stable 1.4.1)

TrayPad stores these plain-text files in `%APPDATA%\TrayPad\`:

| File | Contents |
| --- | --- |
| `notes.txt` | First tab, unchanged from older versions; UTF-8. |
| `note-2.txt` and later | Additional tabs as they are edited. |
| `tabs.txt` | Open tabs, selected tab, and closed-tab history. |
| `zoom.txt` | The text size as an integer in pixels. The default is 20. |
| `window.txt` | `traypad-window-v1` followed by expanded x, y, width, and height in pixels. |
| `topmost.txt` | Always On Top preference. |
| `format-1.txt` and later | Per-note text/Markdown presentation preference; existing note filenames and the tab inventory are unchanged. |

If the note is locked or cannot be read in full, TrayPad shows an error
and exits without replacing it. Fix the problem and open TrayPad again.
If saving fails on close, the window stays open. Copy your edits or
release the lock and press **Esc** again to retry.

## Build from source

On 64-bit Windows, install Rust with the `x86_64-pc-windows-msvc` toolchain
and Visual Studio Build Tools with **Desktop development with C++**.
Open the x64 Developer Command Prompt so the linker and Windows SDK
resource compiler (`rc.exe`) are on your path.

```text
cargo test --locked
cargo build --release --locked
```

With the MSVC toolchain selected as the default, the output is
`target/release/traypad.exe`. The resource compiler embeds the app icon.
TrayPad has no third-party Rust crates or telemetry.

## Install or run without setup

Run Windows Setup for a current-user installation, or extract the standalone
ZIP and launch `TrayPad.exe` without installing it. Both use the same executable
and save notes under the current user's %APPDATA%\TrayPad folder.

- A fresh setup offers **Start TrayPad at login**, unchecked by default.
  When enabled, it starts TrayPad in the notification area without opening
  the editor.
- On a verified compatible current-user upgrade, Setup shows only progress
  and closes automatically. It remembers the existing desktop, Start menu
  and login shortcut selections. If TrayPad was running, Setup closes it
  normally so it can save its state, then relaunches TrayPad once.
  If it was closed, Setup leaves it closed. Incompatible or unverified
  installations require review instead of silently replacing files.
- **Known 1.4.1 upgrade limitation:** If TrayPad is running only in the
  notification area with its editor hidden, Setup may report that the
  application is still running and stop before changing installation files.
  Open the editor from the tray icon and retry, or right-click the tray icon,
  choose **Exit TrayPad**, and rerun Setup. If you exit TrayPad first, open it
  again after the upgrade. Do not use Task Manager to force it closed.
- Removing TrayPad via Windows Installed Apps preserves all note files,
  including closed tabs, Markdown preferences, zoom, Always On Top, and
  window placement. A new installation can reuse that data.

AppWrap 1.16.3 uses console-free installation helpers. Native Windows 11
qualification of the exact 1.4.1 Setup observed no terminal or PowerShell
windows during clean installation, a running 1.4.0 upgrade, registered
uninstall, or Windows Settings removal. This is measured guest evidence,
not a guarantee about every Windows configuration or third-party process.
The Setup payload is AppWrap-signed; it is not Windows Authenticode-signed.

Maintainers: the Setup compiler/runtime is pinned by
[packaging/AppWrapRuntime.json](packaging/AppWrapRuntime.json). Use the exact
reviewed runtime with `packaging/Build-AppWrapSetup.ps1`; it refuses a different
runtime, verifies the signed payload and compares the resulting executable
prefix and build receipt before accepting the Setup. The standalone executable
does not depend on AppWrap.

## Release history and license

- [GitHub releases](https://github.com/SeanShaffer88/TrayPad/releases)
- [Changelog](CHANGELOG.md)
- [MIT license](LICENSE)
