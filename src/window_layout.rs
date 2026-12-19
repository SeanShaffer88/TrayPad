//! Independent, bounded window-placement data. Notes and zoom use their existing files.
use std::fs::{self, OpenOptions};
use std::io::{self, Read, Write};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

const FILE: &str = "window.txt";
const VERSION: &str = "traypad-window-v1";
pub const MIN_WIDTH: i32 = 240;
pub const MIN_HEIGHT: i32 = 160;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bounds {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

impl Bounds {
    fn sane(self) -> bool {
        (-1_000_000..=1_000_000).contains(&self.x)
            && (-1_000_000..=1_000_000).contains(&self.y)
            && (1..=32768).contains(&self.width)
            && (1..=32768).contains(&self.height)
    }
}

fn read_setting(dir: &Path) -> io::Result<String> {
    let mut text = String::new();
    fs::File::open(dir.join(FILE))?
        .take(257)
        .read_to_string(&mut text)?;
    if text.len() > 256 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "window setting too large",
        ));
    }
    Ok(text)
}

pub fn load(dir: &Path) -> Option<Bounds> {
    let text = read_setting(dir).ok()?;
    let mut fields = text.split_whitespace();
    if fields.next()? != VERSION {
        return None;
    }
    let parsed = Bounds {
        x: fields.next()?.parse().ok()?,
        y: fields.next()?.parse().ok()?,
        width: fields.next()?.parse().ok()?,
        height: fields.next()?.parse().ok()?,
    };
    (fields.next().is_none() && parsed.sane()).then_some(parsed)
}

/// Place the whole window inside one current work area; coordinates can be negative.
pub fn fit(saved: Option<Bounds>, work: Bounds) -> Bounds {
    let (width, height) = saved.map(|b| (b.width, b.height)).unwrap_or((760, 540));
    let width = width.clamp(MIN_WIDTH.min(work.width), work.width);
    let height = height.clamp(MIN_HEIGHT.min(work.height), work.height);
    let (x, y) = saved.map(|b| (b.x, b.y)).unwrap_or((
        work.x + (work.width - width) / 2,
        work.y + (work.height - height) / 2,
    ));
    Bounds {
        x: x.clamp(work.x, work.x + work.width - width),
        y: y.clamp(work.y, work.y + work.height - height),
        width,
        height,
    }
}

pub fn save(dir: &Path, bounds: Bounds) -> io::Result<()> {
    if !bounds.sane() {
        return Ok(());
    }
    match read_setting(dir) {
        Ok(text) => {
            // A newer application's format stays intact.
            if text
                .split_whitespace()
                .next()
                .is_some_and(|v| v.starts_with("traypad-window-") && v != VERSION)
            {
                return Ok(());
            }
        }
        Err(e)
            if !matches!(
                e.kind(),
                io::ErrorKind::NotFound | io::ErrorKind::InvalidData
            ) =>
        {
            return Err(e)
        }
        Err(_) => {}
    }
    fs::create_dir_all(dir)?;
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let temp = dir.join(format!(".window-{}-{stamp}.tmp", std::process::id()));
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temp)?;
    let write = writeln!(
        file,
        "{VERSION} {} {} {} {}",
        bounds.x, bounds.y, bounds.width, bounds.height
    )
    .and_then(|_| file.sync_all());
    drop(file);
    let result = write.and_then(|_| fs::rename(&temp, dir.join(FILE)));
    if result.is_err() {
        let _ = fs::remove_file(temp);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_exact_negative_coordinates_on_existing_monitor() {
        let work = Bounds {
            x: -1920,
            y: -100,
            width: 1920,
            height: 1040,
        };
        let saved = Bounds {
            x: -1800,
            y: -24,
            width: 701,
            height: 541,
        };
        assert_eq!(fit(Some(saved), work), saved);
    }

    #[test]
    fn clamps_disconnected_display_and_oversize_to_work_area() {
        let work = Bounds {
            x: 0,
            y: 0,
            width: 800,
            height: 456,
        };
        let saved = Bounds {
            x: 1860,
            y: -1500,
            width: 999,
            height: 659,
        };
        assert_eq!(fit(Some(saved), work), work);
        assert_eq!(
            fit(None, work),
            Bounds {
                x: 20,
                y: 0,
                width: 760,
                height: 456
            }
        );
    }

    #[test]
    fn bounds_round_trip_replace_and_newer_schema_stays_intact() {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("traypad-bounds-test-{stamp}"));
        let bounds = Bounds {
            x: -22,
            y: 32,
            width: 600,
            height: 450,
        };
        assert_eq!(load(&dir), None);
        save(&dir, bounds).unwrap();
        assert_eq!(load(&dir), Some(bounds));
        let smaller = Bounds {
            width: 520,
            ..bounds
        };
        save(&dir, smaller).unwrap();
        assert_eq!(load(&dir), Some(smaller));
        fs::write(dir.join(FILE), "traypad-window-v1 1 nope 240 160").unwrap();
        assert_eq!(load(&dir), None);
        fs::write(dir.join(FILE), "traypad-window-v1 1 1 -5 160").unwrap();
        assert_eq!(load(&dir), None);
        fs::write(dir.join(FILE), "traypad-window-v2 new fields").unwrap();
        assert_eq!(load(&dir), None);
        save(&dir, bounds).unwrap();
        assert_eq!(
            fs::read_to_string(dir.join(FILE)).unwrap(),
            "traypad-window-v2 new fields"
        );
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);
        fs::remove_file(dir.join(FILE)).unwrap();
        fs::remove_dir(dir).unwrap();
    }
}
