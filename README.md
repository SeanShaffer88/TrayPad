# TrayPad

A bare AMOLED notepad for Windows. One black window. No title bar, menus,
buttons, or status bar. Just text.

Built the TrayVault way: pure Rust, no third-party crates, raw Win32.

## Screenshot

![TrayPad’s black, title-bar-free editor on Windows](docs/traypad-screenshot.jpg)

## Use

- **Ctrl + A** selects all text. **Ctrl + scroll** changes the text size.
- Drag the narrow black strip at the top to move the window. Drag an outer
  edge or corner to resize it.
- **Esc** saves and closes the window. Text also saves as you type.
- TrayPad restores the last window position and size. If a display is gone,
  it fits the window inside a current display.

The note, text size, and window placement are separate plain-text files
(`notes.txt`, `zoom.txt`, and `window.txt`) in `%APPDATA%\TrayPad\`.

If the note is locked or cannot be read in full, TrayPad shows an error
and exits without replacing it. Fix the problem and open TrayPad again.
If saving fails on close, the window stays open. Copy your edits or
release the lock and press **Esc** again to retry.

## Build

```
cargo build --release
```

One small exe. No installer, no dependencies, no telemetry.

## License

MIT
