# TrayPad

A bare AMOLED notepad for Windows. One black window. No menus, no
buttons, no status bar. Just text.

Built the TrayVault way: pure Rust, no third-party crates, raw Win32.

## Use

- Type. That is the whole interface.
- **Ctrl + scroll** zooms the text size in or out.
- The text saves itself as you type and comes back on the next run.
  There is no save button and no save prompt, ever.
- Close the window whenever. Nothing is lost.

Text and zoom size live in `%APPDATA%\TrayPad\` (`notes.txt` and
`zoom.txt`, both plain text).

## Build

```
cargo build --release
```

One small exe. No installer, no dependencies, no telemetry.

## License

MIT
