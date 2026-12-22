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

/// Save UTF-8 without truncating the previous note on failure.
#[cfg(test)]
pub fn save_text(dir: &Path, text: &str) -> std::io::Result<()> {
    save_tab(dir, 0, text)
}

pub fn save_tab(dir: &Path, index: usize, text: &str) -> std::io::Result<()> {
    atomic_write(dir, &note_name(index), text.as_bytes())
}

fn atomic_write(dir: &Path, name: &str, bytes: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(0);
    fs::create_dir_all(dir)?;
    let target = dir.join(name);
    let (temp, mut file) = loop {
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        let temp = dir.join(format!(".note-{}-{id}.tmp", std::process::id()));
        match fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temp)
        {
            Ok(file) => break (temp, file),
            Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(err) => return Err(err),
        }
    };
    let result = file.write_all(bytes).and_then(|()| file.sync_all());
    drop(file);
    let result = result.and_then(|()| fs::rename(&temp, &target));
    if result.is_err() {
        let _ = fs::remove_file(temp);
    }
    result
}

/// A missing note is distinct from a note that exists but cannot be read.
#[cfg(test)]
pub fn load_text(dir: &Path) -> std::io::Result<String> {
    load_tab(dir, 0)
}

pub fn load_tab(dir: &Path, index: usize) -> std::io::Result<String> {
    match fs::read_to_string(dir.join(note_name(index))) {
        Ok(text) => Ok(text),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
        Err(err) => Err(err),
    }
}

pub const MAX_TABS: usize = 12;
const TABS_FILE: &str = "tabs.txt";

fn note_name(index: usize) -> String {
    if index == 0 {
        NOTE_FILE.to_owned()
    } else {
        format!("note-{}.txt", index + 1)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tabs {
    pub count: usize,
    pub active: usize,
}

pub fn load_tabs(dir: &Path) -> std::io::Result<Tabs> {
    use std::io::{Error, ErrorKind, Read};
    let invalid = || {
        Error::new(
            ErrorKind::InvalidData,
            "Invalid tab settings. No note was changed.",
        )
    };
    let mut data = String::new();
    match fs::File::open(dir.join(TABS_FILE)) {
        Ok(file) => {
            file.take(65).read_to_string(&mut data)?;
        }
        Err(err) if err.kind() == ErrorKind::NotFound => {
            return Ok(Tabs {
                count: 1,
                active: 0,
            });
        }
        Err(err) => return Err(err),
    }
    let mut parts = data.split_ascii_whitespace();
    if data.len() > 64 || parts.next() != Some("traypad-tabs-v1") {
        return Err(invalid());
    }
    let count: usize = parts
        .next()
        .and_then(|v| v.parse().ok())
        .ok_or_else(invalid)?;
    let active: usize = parts
        .next()
        .and_then(|v| v.parse().ok())
        .ok_or_else(invalid)?;
    if !(1..=MAX_TABS).contains(&count) || active >= count || parts.next().is_some() {
        return Err(invalid());
    }
    Ok(Tabs { count, active })
}

pub fn save_tabs(dir: &Path, tabs: Tabs) -> std::io::Result<()> {
    if !(1..=MAX_TABS).contains(&tabs.count) || tabs.active >= tabs.count {
        return Err(std::io::Error::other("Invalid tab selection."));
    }
    atomic_write(
        dir,
        TABS_FILE,
        format!("traypad-tabs-v1\n{} {}\n", tabs.count, tabs.active).as_bytes(),
    )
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
        assert_eq!(load_text(&dir).unwrap(), "hello\nwörld\n");
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn missing_note_is_empty() {
        let dir = temp_dir("missing");
        assert_eq!(load_text(&dir).unwrap(), "");
    }

    #[test]
    fn invalid_utf8_is_not_first_run() {
        let dir = temp_dir("invalid");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join(NOTE_FILE), [0xff]).unwrap();
        assert_eq!(
            load_text(&dir).unwrap_err().kind(),
            std::io::ErrorKind::InvalidData
        );
        assert_eq!(fs::read(dir.join(NOTE_FILE)).unwrap(), [0xff]);
        fs::remove_dir_all(&dir).unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn failed_replace_preserves_note_and_allows_retry() {
        use std::os::windows::fs::OpenOptionsExt;
        let dir = temp_dir("retry");
        save_text(&dir, "original").unwrap();
        let lock = fs::OpenOptions::new()
            .read(true)
            .share_mode(1)
            .open(dir.join(NOTE_FILE))
            .unwrap();
        assert!(save_text(&dir, "new").is_err());
        assert_eq!(load_text(&dir).unwrap(), "original");
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);
        drop(lock);
        save_text(&dir, "new").unwrap();
        assert_eq!(load_text(&dir).unwrap(), "new");
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn tabs_keep_legacy_note_and_restore_selection() {
        let dir = temp_dir("tabs");
        save_text(&dir, "original first note").unwrap();
        assert_eq!(
            load_tabs(&dir).unwrap(),
            Tabs {
                count: 1,
                active: 0
            }
        );
        save_tabs(
            &dir,
            Tabs {
                count: 2,
                active: 1,
            },
        )
        .unwrap();
        assert_eq!(load_tab(&dir, 1).unwrap(), "");
        save_tab(&dir, 1, "second note").unwrap();
        assert_eq!(
            load_tabs(&dir).unwrap(),
            Tabs {
                count: 2,
                active: 1
            }
        );
        assert_eq!(load_text(&dir).unwrap(), "original first note");
        assert_eq!(load_tab(&dir, 1).unwrap(), "second note");
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn invalid_inventory_never_overwrites_notes() {
        let dir = temp_dir("tab-metadata");
        save_text(&dir, "keep first").unwrap();
        save_tab(&dir, 1, "keep second").unwrap();
        for invalid in [
            "future 2 1",
            "traypad-tabs-v1 2 2",
            "traypad-tabs-v1 13 0",
            "traypad-tabs-v1 0 0",
        ] {
            fs::write(dir.join(TABS_FILE), invalid).unwrap();
            assert_eq!(
                load_tabs(&dir).unwrap_err().kind(),
                std::io::ErrorKind::InvalidData
            );
            assert!(save_tabs(
                &dir,
                Tabs {
                    count: 1,
                    active: 1
                }
            )
            .is_err());
            assert_eq!(fs::read_to_string(dir.join(TABS_FILE)).unwrap(), invalid);
            assert_eq!(load_text(&dir).unwrap(), "keep first");
            assert_eq!(load_tab(&dir, 1).unwrap(), "keep second");
        }
        fs::remove_dir_all(dir).unwrap();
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
