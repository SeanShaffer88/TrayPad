<div align="center">

<img src="docs/traypad-icon.png" alt="TrayPad application icon" width="112">

# TrayPad

**A notepad that lives in your notification area.**

A black AMOLED editor, customizable accent strips, unlabeled tabs, and instant access to your own notes on Windows 11 x64.

**Documentation:** **English** · [Español](docs/i18n/README.es.md) · [Français](docs/i18n/README.fr.md) · [Deutsch](docs/i18n/README.de.md) · [Italiano](docs/i18n/README.it.md) · [Português (Brasil)](docs/i18n/README.pt-BR.md) · [Polski](docs/i18n/README.pl.md) · [日本語](docs/i18n/README.ja.md) · [简体中文](docs/i18n/README.zh-Hans.md)

[Download](#start-here) · [Quick start](#quick-start) · [Use](#use) · [Local data](#local-data) · [Changelog](CHANGELOG.md)

[![Latest release](https://img.shields.io/github/v/release/SeanShaffer88/TrayPad?label=Stable)](https://github.com/SeanShaffer88/TrayPad/releases/latest)
[![CI on main](https://github.com/SeanShaffer88/TrayPad/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/SeanShaffer88/TrayPad/actions/workflows/ci.yml?query=branch%3Amain)
[![Windows 11 x64](https://img.shields.io/badge/Windows-11%20x64-0078d4)](#start-here)
[![MIT license](https://img.shields.io/badge/license-MIT-green)](LICENSE)

</div>

TrayPad keeps notes close at hand without an editor menu or status bar. Built the
TrayVault way: pure Rust, no third-party crates, raw Win32. The standalone app
is local-only, has no telemetry and needs no internet connection.

## Start here

**[Latest stable release](https://github.com/SeanShaffer88/TrayPad/releases/latest) · [All releases](https://github.com/SeanShaffer88/TrayPad/releases)**

The verified release below is [TrayPad 1.5.0](https://github.com/SeanShaffer88/TrayPad/releases/tag/v1.5.0), for Windows 11 x64.

| Choose a package | Download 1.5.0 | What you get |
| --- | --- | --- |
| Windows Setup (.exe) | [Download Setup](https://github.com/SeanShaffer88/TrayPad/releases/download/v1.5.0/TrayPad-v1.5.0-x64-Setup.exe) | Current-user installation and optional login shortcut |
| Standalone ZIP (.zip) | [Download ZIP](https://github.com/SeanShaffer88/TrayPad/releases/download/v1.5.0/TrayPad-v1.5.0-windows-x64.zip) | Extract and run; notes still use your account's local TrayPad profile |
| File integrity | [SHA256SUMS.txt](https://github.com/SeanShaffer88/TrayPad/releases/download/v1.5.0/SHA256SUMS.txt) | Compare the downloaded file with its published SHA-256 |

**Download safely:** use the official GitHub release page and compare the
downloaded file's SHA-256 with the published checksum. The Setup payload is
AppWrap-signed, not Windows Authenticode-signed, and Windows may show a warning.
Do not bypass warnings automatically; stop if the source or file cannot be
verified. A matching checksum checks file integrity, not independent publisher
authentication.

1.5.0 anchors the editor to the bottom-right of the monitor's work area,
adds customizable accent colors and restores the last three closed notes.
Setup uses the public AppWrap 1.16.4 runtime to preserve the previous running
and visible state during verified upgrades, including a hidden tray-only editor.
See [installation and upgrade safeguards](#install-or-run-without-setup).

The localized documentation links are machine-translated quick guides awaiting
review. The detailed manual below remains canonical English; translations of
documentation do not imply localized application UI.

## Quick start

1. Install Windows Setup or extract the standalone ZIP and open `TrayPad.exe`.
2. Click the notification-area icon to show or hide the editor.
3. Click **+** to make a tab; double-click a tab to switch plain text/Markdown.
4. Resize from the upper or left accent strip; double-click the upper strip
   to roll up or restore. Right-click it to pick your accent.
5. Press **Esc** or the window X to save and hide. Your plain UTF-8 notes stay
   in `%APPDATA%\TrayPad\`, whether using Setup or the ZIP.

## Screenshot

![TrayPad 1.5.0 black editor with red top and left resize strips, close button, three unlabeled tabs with active underline, and bottom undo and add-tab buttons](docs/traypad-1.5.0-screenshot.png)

*Current TrayPad 1.5.0 window showing tabs, cropped from an owner-provided screenshot to remove surrounding desktop. The image contains no note content.*

## Use

- Click the notification-area icon once to show or hide TrayPad. Look under
  the hidden-icons arrow if Windows puts it there. Right-click for **Always On Top**
  (remembered across restarts) or **Exit TrayPad**.
- Click the taskbar button to minimize the active editor or restore it. The
  button stays while minimized but disappears when TrayPad is hidden in the tray.
- **Ctrl + A** selects all text. **Ctrl + scroll** changes the text size.
  **Ctrl + 0** restores the default 20-pixel size.
- The editor is fixed to the bottom-right of the selected monitor's usable
  work area. Resize vertically using the top accent strip and horizontally
  using the left strip. Neither strip moves the window. Double-click the top
  strip to roll up or restore the previous expanded size.
- The X saves and hides TrayPad, or minimizes it if the tray icon is unavailable.
  **Esc** saves and hides. **Exit TrayPad** closes it normally. Text also saves
  as you type. Restart opens the remembered expanded size.
- Right-click the top strip to choose an accent using a color wheel, brightness
  rail, or RGB hex input. Changes preview immediately. Apply saves; Cancel
  restores the previous accent. Very dark shades are lifted enough to remain
  visible against black. The active-tab underline follows the shared accent.
- Keyboard alternatives: **Ctrl + left Alt + R** rolls or restores;
  **Ctrl + left Alt + C** opens the accent picker; **Ctrl + left Alt + arrows**
  adjust width or height in 16-DIP steps. Right Alt (AltGr) stays available for
  international text input.
- The scrollbar appears while the note scrolls and hides again when idle.
- Click **+** or press **Ctrl + T** to add a tab. Click a blank tab to switch.
  The active tab has the accent underline; white lines separate the tabs.
  **Ctrl + Tab** and **Ctrl + Shift + Tab** cycle through up to 12 tabs.
  TrayPad reopens the last tab you selected. Double-click a tab to toggle plain
  text or editable Markdown. A small white dot identifies Markdown tabs.
  Markdown styles headings, lists, quotes, emphasis, strong text and code,
  and keeps delimiters editable. It is a deliberately small native syntax
  formatter, not a full Markdown renderer; all source stays plain UTF-8.
- Middle-click a tab to close it. Click the undo arrow beside + or press
  **Ctrl + Shift + T** to restore the last three closed tabs in reverse order,
  including after restart. Older closed notes remain on disk and note IDs
  are never reused. Closing the only tab opens a blank one.
- Expanded width, height and DPI are saved. The previous location converts
  to the anchored layout. If a display is gone, TrayPad uses a current display.

## Local data

TrayPad stores these plain-text files in `%APPDATA%\TrayPad\`:

| File | Contents |
| --- | --- |
| `notes.txt` | First tab, unchanged from older versions; UTF-8. |
| `note-2.txt` and later | Additional tabs as they are edited. |
| `tabs.txt` | Open tabs, selected tab, and closed-tab history; reads v1/v2 and writes v3 after a tab change. |
| `zoom.txt` | Text size as an integer in pixels. Default: 20. |
| `window.txt` | `traypad-window-v2` anchored expanded placement and DPI; reads the former v1 format. |
| `topmost.txt` | Always On Top preference. |
| `format-1.txt` and later | Per-note text/Markdown preference, using existing note filenames. |
| `accent.txt` | Persisted accent preference. |

Back up the profile before downgrading; older executables cannot read v3 tab
inventories and refuse them rather than overwrite notes. If a note is locked
or cannot be read in full, TrayPad shows an error and exits without replacing
it. Fix the problem and reopen TrayPad. If saving fails on close, the window
stays open. Copy your edits or release the lock and press **Esc** to retry.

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
and save notes under the current user's `%APPDATA%\TrayPad\` folder.

- A fresh setup offers **Start TrayPad at login**, unchecked by default.
  When enabled, it starts TrayPad in the notification area without opening
  the editor.
- On a verified compatible current-user upgrade, Setup shows only progress
  and closes automatically. It remembers the desktop, Start menu, and login
  shortcut selections. If TrayPad was running, Setup closes it normally so
  it can save, then reopens it once in the previous visible or hidden state.
  If it was closed, Setup leaves it closed. Incompatible or unverified
  installations require review instead of silently replacing files.
- If a verified running upgrade fails before installation writes begin, Setup
  can reopen the verified previous app in its prior state. It reports the
  failure; do not force-close the process or assume an update completed.
- Removing TrayPad via Windows Installed Apps preserves all note files,
  including closed tabs, Markdown preferences, zoom, Always On Top, accent,
  and window placement. A new installation can reuse that data.

Native Windows 11 tests of the exact 1.5.0 Setup checked upgrades from
1.4.1 with the editor visible, startup-hidden, hidden after dismissal, and
closed. All restored the intended state and retained synthetic notes and
shortcut choices. A controlled pre-write backup lock also verified reopening
of the previous hidden application without changing its installation or data.
No terminal or PowerShell windows were observed during the qualified upgrades
or registered removals. First-render recording observed the progress window
rather than AppWrap Studio. This is measured guest evidence, not a guarantee
about every Windows configuration, sub-sample-duration flashes, or third-party
process. Physical mixed-DPI monitors remain separate from single-display scale
tests. The Setup payload is AppWrap-signed; it is not Windows Authenticode-signed.

Maintainers: the public Setup compiler/runtime is pinned by
[packaging/AppWrapRuntime.json](packaging/AppWrapRuntime.json). Use the exact
reviewed runtime with `packaging/Build-AppWrapSetup.ps1`; it refuses different
or privately staged runtime bytes in the normal release path, verifies the
signed payload and compares the executable prefix and build receipt before
accepting Setup. The standalone executable does not depend on AppWrap.

## Release history and license

- [GitHub releases](https://github.com/SeanShaffer88/TrayPad/releases)
- [Changelog](CHANGELOG.md)
- [MIT license](LICENSE)
