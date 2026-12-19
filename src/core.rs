//! Pure logic for TrayPad: zoom steps and the on-disk note store.
//! No Win32 in here, so this module is unit-tested on any platform.

use std::fs;
use std::path::{Path, PathBuf};

pub const MIN_FONT_PX: i32 = 10;
pub const MAX_FONT_PX: i32 = 96;
pub const DEFAULT_FONT_PX: i32 = 20;
pub const ZOOM_STEP_PX: i32 = 2;

pub const NOTE_FILE: &str = "notes.txt";
pub const ZOOM_FILE: &str = "zoom.txt";

/// Clamp a font size in pixels to the allowed zoom range.
pub fn clamp_font_px(px: i32) -> i32 {
    px.clamp(MIN_FONT_PX, MAX_FONT_PX)
}

/// Apply one mouse-wheel notch of zoom. `notches` is positive to grow
/// the text and negative to shrink it.
pub fn zoom_by(current_px: i32, notches: i32) -> i32 {
    clamp_font_px(current_px + notches * ZOOM_STEP_PX)
}

/// Save the note text as UTF-8. Creates the directory when missing.
pub fn save_text(dir: &Path, text: &str) -> std::io::Result<()> {
    fs::create_dir_all(dir)?;
    fs::write(dir.join(NOTE_FILE), text.as_bytes())
}

/// Load the note text. A missing note reads as empty.
pub fn load_text(dir: &Path) -> String {
    match fs::read(dir.join(NOTE_FILE)) {
        Ok(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
        Err(_) => String::new(),
    }
}

/// Save the zoom size so the next run opens at the same size.
pub fn save_zoom(dir: &Path, px: i32) -> std::io::Result<()> {
    fs::create_dir_all(dir)?;
    fs::write(dir.join(ZOOM_FILE), clamp_font_px(px).to_string())
}

/// Load the zoom size. A missing or bad value reads as the default.
pub fn load_zoom(dir: &Path) -> i32 {
    match fs::read_to_string(dir.join(ZOOM_FILE)) {
        Ok(text) => text
            .trim()
            .parse::<i32>()
            .map(clamp_font_px)
            .unwrap_or(DEFAULT_FONT_PX),
        Err(_) => DEFAULT_FONT_PX,
    }
}

/// The folder TrayPad keeps its files in, under a base data folder.
pub fn store_dir(base: &Path) -> PathBuf {
    base.join("TrayPad")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_dir(tag: &str) -> PathBuf {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!("traypad-test-{tag}-{stamp}"))
    }

    #[test]
    fn zoom_clamps_at_both_ends() {
        assert_eq!(zoom_by(MAX_FONT_PX, 1), MAX_FONT_PX);
        assert_eq!(zoom_by(MIN_FONT_PX, -1), MIN_FONT_PX);
        assert_eq!(zoom_by(20, 1), 22);
        assert_eq!(zoom_by(20, -2), 16);
    }

    #[test]
    fn text_round_trips() {
        let dir = temp_dir("text");
        save_text(&dir, "hello\nwörld\n").unwrap();
        assert_eq!(load_text(&dir), "hello\nwörld\n");
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn missing_note_is_empty() {
        let dir = temp_dir("missing");
        assert_eq!(load_text(&dir), "");
    }

    #[test]
    fn zoom_round_trips_and_defaults() {
        let dir = temp_dir("zoom");
        assert_eq!(load_zoom(&dir), DEFAULT_FONT_PX);
        save_zoom(&dir, 34).unwrap();
        assert_eq!(load_zoom(&dir), 34);
        save_zoom(&dir, 5000).unwrap();
        assert_eq!(load_zoom(&dir), MAX_FONT_PX);
        fs::remove_dir_all(&dir).unwrap();
    }
}
