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
const MAX_NOTES: usize = 16_384;
const MAX_TAB_BYTES: usize = 128 * 1024;
const TABS_FILE: &str = "tabs.txt";

fn note_name(index: usize) -> String {
    if index == 0 {
        NOTE_FILE.to_owned()
    } else {
        format!("note-{}.txt", index + 1)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tabs {
    open: Vec<usize>,
    closed: Vec<usize>,
    active: usize,
}

impl Default for Tabs {
    fn default() -> Self {
        Self {
            open: vec![0],
            closed: vec![],
            active: 0,
        }
    }
}

impl Tabs {
    pub fn count(&self) -> usize {
        self.open.len()
    }
    pub fn active_id(&self) -> usize {
        self.active
    }
    pub fn id(&self, position: usize) -> Option<usize> {
        self.open.get(position).copied()
    }
    pub fn active_position(&self) -> usize {
        self.open
            .iter()
            .position(|id| *id == self.active)
            .unwrap_or(0)
    }
    pub fn can_undo(&self) -> bool {
        !self.closed.is_empty() && self.count() < MAX_TABS
    }

    pub fn select(&mut self, position: usize) -> std::io::Result<()> {
        self.active = self
            .id(position)
            .ok_or_else(|| std::io::Error::other("Tab not found."))?;
        Ok(())
    }

    pub fn add(&mut self) -> std::io::Result<()> {
        if self.count() == MAX_TABS {
            return Err(std::io::Error::other(
                "TrayPad supports up to 12 open tabs.",
            ));
        }
        let id = self.open.len() + self.closed.len();
        if id >= MAX_NOTES {
            return Err(std::io::Error::other(
                "The note store is full. Reopen a closed tab.",
            ));
        }
        self.open.push(id);
        self.active = id;
        Ok(())
    }

    pub fn close(&mut self, position: usize) -> std::io::Result<usize> {
        let closing = self
            .id(position)
            .ok_or_else(|| std::io::Error::other("Tab not found."))?;
        // Leave a blank tab, not a dead editor, when the last tab is closed.
        if self.count() == 1 {
            self.add()?;
        }
        self.open.remove(position);
        self.closed.push(closing);
        if self.active == closing {
            self.active = self.open[position.min(self.count() - 1)];
        }
        Ok(closing)
    }

    pub fn undo_close(&mut self) {
        if self.can_undo() {
            if let Some(id) = self.closed.pop() {
                self.open.push(id);
                self.active = id;
            }
        }
    }

    fn valid(&self) -> bool {
        let total = self.open.len() + self.closed.len();
        if self.open.is_empty()
            || self.open.len() > MAX_TABS
            || total > MAX_NOTES
            || !self.open.contains(&self.active)
        {
            return false;
        }
        // Every allocated ID must be represented exactly once. A closed note
        // keeps its filename, and a new note must never reuse that ID.
        let mut used = vec![false; total];
        self.open.iter().chain(&self.closed).all(|&id| {
            used.get_mut(id)
                .is_some_and(|seen| !std::mem::replace(seen, true))
        })
    }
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
            file.take(MAX_TAB_BYTES as u64 + 1)
                .read_to_string(&mut data)?;
        }
        Err(err) if err.kind() == ErrorKind::NotFound => return Ok(Tabs::default()),
        Err(err) => return Err(err),
    }
    if data.len() > MAX_TAB_BYTES {
        return Err(invalid());
    }
    let mut parts = data.split_ascii_whitespace();
    let version = parts.next().ok_or_else(invalid)?;
    let number = |text: Option<&str>| {
        text.and_then(|value| value.parse::<usize>().ok())
            .ok_or_else(invalid)
    };
    let tabs = match version {
        "traypad-tabs-v1" => {
            let count = number(parts.next())?;
            let active = number(parts.next())?;
            if !(1..=MAX_TABS).contains(&count) {
                return Err(invalid());
            }
            Tabs {
                open: (0..count).collect(),
                closed: vec![],
                active,
            }
        }
        "traypad-tabs-v2" => {
            let active = number(parts.next())?;
            let open_count = number(parts.next())?;
            let closed_count = number(parts.next())?;
            if !(1..=MAX_TABS).contains(&open_count) || closed_count > MAX_NOTES - open_count {
                return Err(invalid());
            }
            let open = (0..open_count)
                .map(|_| number(parts.next()))
                .collect::<Result<_, _>>()?;
            let closed = (0..closed_count)
                .map(|_| number(parts.next()))
                .collect::<Result<_, _>>()?;
            Tabs {
                open,
                closed,
                active,
            }
        }
        _ => return Err(invalid()),
    };
    if parts.next().is_some() || !tabs.valid() {
        return Err(invalid());
    }
    Ok(tabs)
}

pub fn save_tabs(dir: &Path, tabs: &Tabs) -> std::io::Result<()> {
    use std::fmt::Write;
    if !tabs.valid() {
        return Err(std::io::Error::other("Invalid tab selection."));
    }
    let mut data = format!(
        "traypad-tabs-v2\n{} {} {}\n",
        tabs.active,
        tabs.open.len(),
        tabs.closed.len()
    );
    for id in tabs.open.iter().chain(&tabs.closed) {
        let _ = write!(data, "{id} ");
    }
    data.push('\n');
    atomic_write(dir, TABS_FILE, data.as_bytes())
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
    fn tabs_keep_legacy_files_when_closed_and_reopened_after_restart() {
        let dir = temp_dir("tabs");
        save_text(&dir, "original first note").unwrap();
        fs::write(dir.join(TABS_FILE), "traypad-tabs-v1 2 1").unwrap();
        let mut tabs = load_tabs(&dir).unwrap();
        assert_eq!(tabs.active_id(), 1);
        save_tab(&dir, 1, "second note").unwrap();
        assert_eq!(tabs.close(0).unwrap(), 0);
        assert_eq!(tabs.active_id(), 1);
        save_tabs(&dir, &tabs).unwrap();
        let mut restored = load_tabs(&dir).unwrap();
        assert_eq!(restored, tabs);
        restored.add().unwrap();
        assert_eq!(restored.active_id(), 2);
        restored.undo_close();
        assert_eq!(restored.active_id(), 0);
        assert_eq!(load_text(&dir).unwrap(), "original first note");
        assert_eq!(load_tab(&dir, 1).unwrap(), "second note");
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn close_selects_neighbor_and_last_tab_opens_blank() {
        let mut tabs = Tabs::default();
        tabs.add().unwrap();
        tabs.add().unwrap();
        tabs.select(1).unwrap();
        assert_eq!(tabs.close(1).unwrap(), 1);
        assert_eq!(tabs.active_id(), 2);
        assert_eq!(tabs.close(1).unwrap(), 2);
        assert_eq!(tabs.active_id(), 0);
        assert_eq!(tabs.close(0).unwrap(), 0);
        assert_eq!(tabs.active_id(), 3);
        assert_eq!(tabs.count(), 1);
        tabs.undo_close();
        assert_eq!(tabs.active_id(), 0);
        tabs.undo_close();
        assert_eq!(tabs.active_id(), 2);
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
            "traypad-tabs-v2 0 1 1 0 0",
            "traypad-tabs-v2 1 1 0 0",
            "traypad-tabs-v2 0 1 2 0 1",
        ] {
            fs::write(dir.join(TABS_FILE), invalid).unwrap();
            assert_eq!(
                load_tabs(&dir).unwrap_err().kind(),
                std::io::ErrorKind::InvalidData
            );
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
