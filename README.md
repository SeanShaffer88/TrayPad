# TrayPad

A bare AMOLED notepad for Windows: a black editor, a red drag strip,
and unlabeled tabs along the bottom. No menu or status bar.

Built the TrayVault way: pure Rust, no third-party crates, raw Win32.

## Screenshot

![TrayPad’s black, title-bar-free editor on Windows](docs/traypad-screenshot.jpg)

## Use

- Click the notification-area icon once to show or hide TrayPad. Look under
  the hidden-icons arrow if Windows puts it there. Right-click it to exit.
- Click the taskbar button to minimize the active editor or restore it. The
  button stays while minimized, but disappears when TrayPad is hidden in the
  notification area.
- **Ctrl + A** selects all text. **Ctrl + scroll** changes the text size.
  **Ctrl + 0** restores the default 20-pixel size.
- Drag the red strip at the top to move the window. Drag an outer edge or
  corner to resize it.
- The scrollbar appears while the note scrolls and hides again when idle.
- Click **+** or press **Ctrl + T** to add a tab. Click a blank tab to switch.
  The active tab has a red underline; white lines separate the tabs.
  **Ctrl + Tab** and **Ctrl + Shift + Tab** cycle through up to 12 tabs.
  TrayPad reopens the last tab you selected.
- Middle-click a tab to close it. Click the undo arrow beside + or press
  Ctrl + Shift + T to reopen the most recently closed tab. Closed notes are
  saved, including after restart. Closing the only tab opens a blank one.
- **Esc** saves and hides the window. Text also saves as you type.
- TrayPad restores the last window position and size. If a display is gone,
  it fits the window inside a current display.

## Local data

TrayPad stores these plain-text files in `%APPDATA%\TrayPad\`:

| File | Contents |
| --- | --- |
| `notes.txt` | First tab, unchanged from older versions; UTF-8. |
| `note-2.txt` and later | Additional tabs as they are edited. |
| `tabs.txt` | Open tabs, selected tab, and closed-tab history. |
| `zoom.txt` | The text size as an integer in pixels. The default is 20. |
| `window.txt` | `traypad-window-v1` followed by x, y, width, and height in pixels. |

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

Run the AppWrap setup for a per-user install, or extract the standalone ZIP.
Setup offers **Start TrayPad at login** as an unchecked shortcut option.
When enabled, it starts TrayPad in the notification area without showing
the editor. Removing the installation preserves your note and settings.

## Downloads and changes

- [GitHub releases](https://github.com/SeanShaffer88/TrayPad/releases)
- [Changelog](CHANGELOG.md)
- [MIT license](LICENSE)
