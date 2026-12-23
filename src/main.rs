#![cfg_attr(windows, windows_subsystem = "windows")]

//! TrayPad: a bare AMOLED notepad. Black editor with bottom tabs.
//! Ctrl+scroll zooms. The text saves itself and comes back
//! on the next run. Pure Rust, no third-party crates, raw Win32 —
//! the TrayVault way.

mod core;
#[cfg(any(windows,test))]
mod markdown;
#[cfg(windows)]
mod rich;
#[cfg(any(windows, test))]
mod window_layout;

#[cfg(any(windows,test))]
mod accent;
#[cfg(windows)]
mod app;
#[cfg(windows)]
mod chrome;
#[cfg(windows)]
mod win32;
#[cfg(windows)]
mod tray;

fn main() {
    #[cfg(windows)]
    app::run();
}
