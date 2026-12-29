//! Companion persistence adapter; caller owns the single instance and actual placement.
//! One TrayPad writer owns this setting; noncooperating external editors can
//! race the final existing-file generation check and rename.
use super::docking::{self, Preference, Stored, FILE, MAX_SETTING_BYTES};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Snapshot(Option<Vec<u8>>);

impl Snapshot {
    pub fn read(dir: &Path) -> io::Result<Self> {
        let path = dir.join(FILE);
        // Do not interpret a dangling symlink as a missing setting.
        match fs::symlink_metadata(&path) {
            Ok(meta) if !meta.file_type().is_file() => {
                return Err(io::Error::new(io::ErrorKind::InvalidData, "not a regular docking setting"));
            }
            Ok(_) => {}
            Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(Self(None)),
            Err(err) => return Err(err),
        }
        let mut bytes = Vec::new();
        File::open(path)?.take((MAX_SETTING_BYTES + 1) as u64).read_to_end(&mut bytes)?;
        Ok(Self(Some(bytes)))
    }

    pub fn stored(&self) -> Stored {
        docking::decode(self.0.as_deref())
    }

    pub fn effective(&self) -> Preference {
        self.stored().effective()
    }

    /// Reject invalid, unknown, oversized or stale settings. Return a fresh
    /// snapshot only after commit. A missing file is published with a hard
    /// link, so a concurrent creator cannot be overwritten. Recognized files
    /// use same-directory atomic rename after rereading exact bytes.
    pub fn save(&self, dir: &Path, value: Preference) -> io::Result<Self> {
        let text = docking::encode(self.stored(), value)
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "docking preference cannot be saved"))?;
        let stale = || io::Error::other("docking setting changed since it was read");
        if Self::read(dir)? != *self {
            return Err(stale());
        }
        let result = Self(Some(text.as_bytes().to_vec()));
        if result == *self {
            return Ok(result);
        }
        fs::create_dir_all(dir)?;
        let stamp = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
        let temp = dir.join(format!(".docking-{}-{stamp}.tmp", std::process::id()));
        let mut file = OpenOptions::new().write(true).create_new(true).open(&temp)?;
        let written = file.write_all(text.as_bytes()).and_then(|_| file.sync_all());
        drop(file);
        let committed = written.and_then(|_| {
            if Self::read(dir)? != *self {
                return Err(stale());
            }
            if self.0.is_none() {
                fs::hard_link(&temp, dir.join(FILE))
            } else {
                fs::rename(&temp, dir.join(FILE))
            }
        });
        // A failed cleanup must not turn an already committed preference into
        // an apparent failed write. Only our create_new scratch name is removed.
        let _ = fs::remove_file(&temp);
        committed.map(|_| result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::window_layout::{Bounds, docking::{Mode, FloatingPlacement}};
    use std::path::PathBuf;

    struct Fixture(PathBuf);
    impl Fixture {
        fn new(name: &str) -> Self {
            let stamp = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
            let dir = std::env::temp_dir().join(format!("traypad-dock-{name}-{}-{stamp}", std::process::id()));
            fs::create_dir(&dir).unwrap();
            Self(dir)
        }
        fn path(&self) -> &Path { &self.0 }
    }
    impl Drop for Fixture {
        fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
    }

    #[test]
    fn missing_companion_keeps_legacy_right_and_persists_all_modes_independently() {
        let f = Fixture::new("modes");
        let legacy = b"traypad-window-v2 -88 10 600 400 96\n";
        fs::write(f.path().join("window.txt"), legacy).unwrap();
        let mut snapshot = Snapshot::read(f.path()).unwrap();
        assert_eq!(snapshot.stored(), Stored::Missing);
        assert_eq!(snapshot.effective().mode, Mode::Right);
        let floating = Some(FloatingPlacement {
            expanded: Bounds { x: -700, y: -100, width: 500, height: 300 }, dpi: 144,
        });
        for mode in [Mode::Left, Mode::Center, Mode::Right, Mode::Floating, Mode::Right] {
            let value = Preference { mode, floating };
            snapshot = snapshot.save(f.path(), value).unwrap();
            assert_eq!(Snapshot::read(f.path()).unwrap().effective(), value);
            assert_eq!(fs::read(f.path().join("window.txt")).unwrap().as_slice(), legacy);
            assert_eq!(fs::read_dir(f.path()).unwrap().count(), 2);
        }
    }

    #[test]
    fn malformed_oversized_and_future_bytes_are_never_replaced() {
        let f = Fixture::new("blocked");
        let variants = [b"invalid".to_vec(), b"traypad-docking-v2 unknown".to_vec(),
            vec![b' '; MAX_SETTING_BYTES + 1024], vec![0xff, 0xfe]];
        for bytes in variants {
            fs::write(f.path().join(FILE), &bytes).unwrap();
            let snapshot = Snapshot::read(f.path()).unwrap();
            assert_eq!(snapshot.effective().mode, Mode::Right);
            assert!(snapshot.save(f.path(), Preference::default()).is_err());
            assert_eq!(fs::read(f.path().join(FILE)).unwrap(), bytes);
            assert_eq!(fs::read_dir(f.path()).unwrap().count(), 1);
        }
    }

    #[test]
    fn stale_generation_does_not_replace_even_equivalent_parsed_values() {
        let f = Fixture::new("stale");
        let missing = Snapshot::read(f.path()).unwrap();
        let before = missing.save(f.path(), Preference::default()).unwrap();
        let changed = b"traypad-docking-v1  right none\n";
        fs::write(f.path().join(FILE), changed).unwrap();
        assert!(missing.save(f.path(), Preference::default()).is_err());
        assert_eq!(Snapshot::read(f.path()).unwrap().effective(), before.effective());
        assert!(before.save(f.path(), Preference::default()).is_err());
        assert_eq!(fs::read(f.path().join(FILE)).unwrap().as_slice(), changed);
        assert_eq!(fs::read_dir(f.path()).unwrap().count(), 1);
    }

    #[test]
    fn nonfile_and_invalid_target_are_not_treated_as_write_authority() {
        let f = Fixture::new("nonfile");
        let initial = Snapshot::read(f.path()).unwrap();
        let invalid = Preference { mode: Mode::Floating, floating: None };
        assert!(initial.save(f.path(), invalid).is_err());
        assert!(!f.path().join(FILE).exists());
        fs::create_dir(f.path().join(FILE)).unwrap();
        assert!(Snapshot::read(f.path()).is_err());
        assert!(initial.save(f.path(), Preference::default()).is_err());
        assert!(f.path().join(FILE).is_dir());
        assert_eq!(fs::read_dir(f.path()).unwrap().count(), 1);
    }
}
