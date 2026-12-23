//! TrayPad accent color is a separate, atomic preference; no note bytes are touched.
use std::path::Path;
const FILE: &str = "accent.txt";
const DEFAULT: u32 = 0x003020b0;
fn rgb(r: u32, g: u32, b: u32) -> u32 {
    r | (g << 8) | (b << 16)
}
fn channel(c: u32) -> f64 {
    let s = c as f64 / 255.;
    if s <= 0.04045 {
        s / 12.92
    } else {
        ((s + 0.055) / 1.055).powf(2.4)
    }
}
fn luminance(c: u32) -> f64 {
    0.2126 * channel(c & 255) + 0.7152 * channel((c >> 8) & 255) + 0.0722 * channel((c >> 16) & 255)
}
pub fn foreground(c: u32) -> u32 {
    if luminance(c) > 0.179 {
        0
    } else {
        0xffffff
    }
}
// The line must be distinguishable on AMOLED black. Preserve hue as far as
// possible, lifting the chosen RGB toward white only to 3:1 contrast.
fn readable(c: u32) -> u32 {
    let c = c & 0xffffff;
    if luminance(c) >= 0.1 {
        return c;
    }
    for step in 1..=255 {
        let lift = |v: u32| v + (255 - v) * step / 255;
        let result = rgb(lift(c & 255), lift((c >> 8) & 255), lift((c >> 16) & 255));
        if luminance(result) >= 0.1 {
            return result;
        }
    }
    0xffffff
}
fn hex(c: u32) -> String {
    format!(
        "#{:02X}{:02X}{:02X}",
        c & 255,
        (c >> 8) & 255,
        (c >> 16) & 255
    )
}
fn from_hex(s: &str) -> Option<u32> {
    let s = s.strip_prefix('#').unwrap_or(s);
    if s.len() != 6 || !s.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let v = u32::from_str_radix(s, 16).ok()?;
    Some(rgb(v >> 16, (v >> 8) & 255, v & 255))
}
pub fn load(dir: &Path) -> u32 {
    use std::io::Read;
    let mut value = String::new();
    if std::fs::File::open(dir.join(FILE))
        .and_then(|f| f.take(64).read_to_string(&mut value))
        .is_err()
    {
        return DEFAULT;
    }
    let Some(value) = value.trim().strip_prefix("traypad-accent-v1 ") else {
        return DEFAULT;
    };
    from_hex(value).map(readable).unwrap_or(DEFAULT)
}
pub fn save(dir: &Path, color: u32) -> std::io::Result<()> {
    crate::core::atomic_write(
        dir,
        FILE,
        format!("traypad-accent-v1 {}\n", hex(readable(color))).as_bytes(),
    )
}
fn hsv(h: f64, s: f64, v: f64) -> u32 {
    let h = h.rem_euclid(6.);
    let c = v * s;
    let x = c * (1. - (h.rem_euclid(2.) - 1.).abs());
    let m = v - c;
    let (r, g, b) = match h as i32 {
        0 => (c, x, 0.),
        1 => (x, c, 0.),
        2 => (0., c, x),
        3 => (0., x, c),
        4 => (x, 0., c),
        _ => (c, 0., x),
    };
    let q = |n: f64| ((n + m) * 255.).round().clamp(0., 255.) as u32;
    rgb(q(r), q(g), q(b))
}
fn to_hsv(c: u32) -> (f64, f64, f64) {
    let r = (c & 255) as f64 / 255.;
    let g = ((c >> 8) & 255) as f64 / 255.;
    let b = ((c >> 16) & 255) as f64 / 255.;
    let v = r.max(g).max(b);
    let d = v - r.min(g).min(b);
    let h = if d == 0. {
        0.
    } else if v == r {
        (g - b) / d
    } else if v == g {
        2. + (b - r) / d
    } else {
        4. + (r - g) / d
    };
    (h.rem_euclid(6.), if v == 0. { 0. } else { d / v }, v)
}
#[cfg(windows)]
mod picker {
    use super::*;
    use crate::{app, chrome, win32::*};
    use std::{cell::RefCell, ptr::null_mut};
    const APPLY: usize = 1;
    const CANCEL: usize = 2;
    const HEX: usize = 3;
    struct Picker {
        window: HWND,
        owner: HWND,
        edit: HWND,
        apply: HWND,
        original: u32,
        color: u32,
        h: f64,
        s: f64,
        v: f64,
        writing: bool,
        applied: bool,
        font: HFONT,
    }
    thread_local! {static PICKER:RefCell<Option<Picker>>=const{RefCell::new(None)};}
    fn state<R>(f: impl FnOnce(&mut Picker) -> R) -> Option<R> {
        PICKER.with(|p| p.borrow_mut().as_mut().map(f))
    }
    fn unit(window: HWND, n: i32) -> i32 {
        let mut r = Rect::default();
        unsafe {
            GetClientRect(window, &mut r);
        }
        let native = chrome::dip(window, n);
        if r.right <= 0 || r.bottom <= 0 {
            return native;
        }
        native.min(n * r.right / 240).min(n * r.bottom / 286).max(1)
    }
    fn dims(window: HWND) -> (i32, i32, i32, i32) {
        let d = |n| unit(window, n);
        (d(100), d(100), d(78), d(199))
    }
    unsafe fn refresh(color: u32, update_text: bool) {
        let color = readable(color);
        let Some((window, owner, edit)) = state(|p| {
            p.color = color;
            (p.window, p.owner, p.edit)
        }) else {
            return;
        };
        app::accent_preview(owner, color);
        if update_text {
            state(|p| p.writing = true);
            SetWindowTextW(edit, wide(&hex(color)).as_ptr());
            state(|p| p.writing = false);
        }
        InvalidateRect(window, null_mut(), 1);
        if let Some(button) = state(|p| p.apply) {
            InvalidateRect(button, null_mut(), 0);
        }
    }
    unsafe fn choose_at(window: HWND, x: i32, y: i32) {
        let (cx, cy, r, slider) = dims(window);
        let dx = (x - cx) as f64 / r as f64;
        let dy = (y - cy) as f64 / r as f64;
        if let Some(color) = state(|p| {
            let dist = (dx * dx + dy * dy).sqrt();
            if dist <= 1. {
                p.h = dy.atan2(dx).rem_euclid(std::f64::consts::TAU) * 6. / std::f64::consts::TAU;
                p.s = dist;
            } else if x >= slider && x < slider + unit(window, 26) && y >= cy - r && y <= cy + r {
                p.v = 1. - ((y - (cy - r)) as f64 / (2 * r) as f64);
            } else {
                return None;
            }
            Some(hsv(p.h, p.s, p.v))
        })
        .flatten()
        {
            refresh(color, true);
        }
    }
    unsafe fn complete(window: HWND) {
        let Some((color, edit)) = state(|p| (p.color, p.edit)) else {
            return;
        };
        let mut buf = [0u16; 16];
        let n = GetWindowTextW(edit, buf.as_mut_ptr(), 16);
        if from_hex(&String::from_utf16_lossy(&buf[..n.max(0) as usize])).is_none() {
            MessageBoxW(
                window,
                wide("Enter a six-digit RGB color such as #B02030.").as_ptr(),
                wide("Accent").as_ptr(),
                0x30,
            );
            return;
        }
        match app::accent_commit(color) {
            Ok(()) => {
                state(|p| p.applied = true);
                DestroyWindow(window);
            }
            Err(err) => {
                MessageBoxW(
                    window,
                    wide(&format!("Could not save the accent. {err}")).as_ptr(),
                    wide("Accent").as_ptr(),
                    0x10,
                );
            }
        }
    }
    unsafe extern "system" fn edit_key(
        edit: HWND,
        msg: u32,
        w: WPARAM,
        l: LPARAM,
        _id: usize,
        data: usize,
    ) -> LRESULT {
        match (msg, w) {
            (WM_KEYDOWN, 13) => {
                complete(data as HWND);
                0
            }
            (WM_KEYDOWN, 27) => {
                DestroyWindow(data as HWND);
                0
            }
            _ => DefSubclassProc(edit, msg, w, l),
        }
    }
    unsafe extern "system" fn proc(window: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
        match msg {
            WM_PAINT => {
                let mut paint: PaintStruct = std::mem::zeroed();
                let dc = BeginPaint(window, &mut paint);
                let (cx, cy, r, slider) = dims(window);
                if let Some((h, s, v, color)) = state(|p| (p.h, p.s, p.v, p.color)) {
                    let step = unit(window, 2).max(1);
                    for y in ((cy - r)..(cy + r)).step_by(step as usize) {
                        for x in ((cx - r)..(cx + r)).step_by(step as usize) {
                            let dx = (x - cx) as f64 / r as f64;
                            let dy = (y - cy) as f64 / r as f64;
                            let distance = (dx * dx + dy * dy).sqrt();
                            if distance <= 1. {
                                chrome::fill(
                                    dc,
                                    &Rect {
                                        left: x,
                                        top: y,
                                        right: x + step,
                                        bottom: y + step,
                                    },
                                    hsv(dy.atan2(dx) * 6. / std::f64::consts::TAU, distance, v),
                                );
                            }
                        }
                        chrome::fill(
                            dc,
                            &Rect {
                                left: slider,
                                top: y,
                                right: slider + unit(window, 26),
                                bottom: y + step,
                            },
                            hsv(h, s, 1. - (y - (cy - r)) as f64 / (2 * r) as f64),
                        );
                    }
                    let a = h * std::f64::consts::TAU / 6.;
                    let mx = cx + (a.cos() * s * r as f64).round() as i32;
                    let my = cy + (a.sin() * s * r as f64).round() as i32;
                    let k = unit(window, 4);
                    DrawFocusRect(
                        dc,
                        &Rect {
                            left: mx - k,
                            top: my - k,
                            right: mx + k,
                            bottom: my + k,
                        },
                    );
                    let m = cy - r + ((1. - v) * 2. * r as f64).round() as i32;
                    DrawFocusRect(
                        dc,
                        &Rect {
                            left: slider - 1,
                            top: m - 2,
                            right: slider + unit(window, 26) + 1,
                            bottom: m + 3,
                        },
                    );
                    let d = |n| unit(window, n);
                    chrome::fill(
                        dc,
                        &Rect {
                            left: d(16),
                            top: d(186),
                            right: d(224),
                            bottom: d(199),
                        },
                        color,
                    );
                }
                EndPaint(window, &paint);
                0
            }
            WM_CTLCOLOREDIT | WM_CTLCOLORSTATIC => {
                SetTextColor(w as HDC, 0x00efefef);
                SetBkColor(w as HDC, 0);
                GetStockObject(4) as LRESULT
            }
            WM_DRAWITEM => {
                let Some(item) = (l as *const DrawItemStruct).as_ref() else {
                    return 0;
                };
                if !matches!(item.control_id as usize, APPLY | CANCEL) {
                    return 0;
                }
                let apply = item.control_id as usize == APPLY;
                let Some((color, font)) = state(|p| (p.color, p.font)) else {
                    return 0;
                };
                let bg = if apply { color } else { 0x00222222 };
                chrome::fill(item.dc, &item.rect, bg);
                let edge = if item.state & ODS_SELECTED != 0 {
                    foreground(bg)
                } else {
                    0x00484848
                };
                let r = &item.rect;
                chrome::fill(
                    item.dc,
                    &Rect {
                        left: r.left,
                        top: r.top,
                        right: r.right,
                        bottom: r.top + 1,
                    },
                    edge,
                );
                chrome::fill(
                    item.dc,
                    &Rect {
                        left: r.left,
                        top: r.bottom - 1,
                        right: r.right,
                        bottom: r.bottom,
                    },
                    edge,
                );
                chrome::fill(
                    item.dc,
                    &Rect {
                        left: r.left,
                        top: r.top,
                        right: r.left + 1,
                        bottom: r.bottom,
                    },
                    edge,
                );
                chrome::fill(
                    item.dc,
                    &Rect {
                        left: r.right - 1,
                        top: r.top,
                        right: r.right,
                        bottom: r.bottom,
                    },
                    edge,
                );
                let old = SelectObject(item.dc, font);
                SetBkMode(item.dc, 1);
                SetTextColor(item.dc, foreground(bg));
                let mut bounds = Rect {
                    left: r.left,
                    top: r.top,
                    right: r.right,
                    bottom: r.bottom,
                };
                DrawTextW(
                    item.dc,
                    wide(if apply { "Apply" } else { "Cancel" }).as_ptr(),
                    -1,
                    &mut bounds,
                    0x25,
                );
                SelectObject(item.dc, old);
                if item.state & ODS_FOCUS != 0 {
                    DrawFocusRect(
                        item.dc,
                        &Rect {
                            left: r.left + 3,
                            top: r.top + 3,
                            right: r.right - 3,
                            bottom: r.bottom - 3,
                        },
                    );
                }
                1
            }
            WM_LBUTTONDOWN => {
                choose_at(window, l as i16 as i32, (l >> 16) as i16 as i32);
                0
            }
            WM_COMMAND => {
                match (w & 0xffff, (w >> 16) & 0xffff) {
                    (APPLY, 0) => complete(window),
                    (CANCEL, 0) => {
                        DestroyWindow(window);
                    }
                    (HEX, EN_CHANGE) => {
                        if let Some((edit, false)) = state(|p| (p.edit, p.writing)) {
                            let mut buf = [0u16; 16];
                            let n = GetWindowTextW(edit, buf.as_mut_ptr(), 16);
                            if let Some(c) =
                                from_hex(&String::from_utf16_lossy(&buf[..n.max(0) as usize]))
                            {
                                let (h, s, v) = to_hsv(c);
                                state(|p| {
                                    p.h = h;
                                    p.s = s;
                                    p.v = v;
                                });
                                refresh(c, false);
                            }
                        }
                    }
                    _ => {}
                };
                0
            }
            WM_KEYDOWN if w == VK_ESCAPE => {
                DestroyWindow(window);
                0
            }
            WM_DPICHANGED | WM_DISPLAYCHANGE => {
                DestroyWindow(window);
                0
            }
            WM_CLOSE => {
                DestroyWindow(window);
                0
            }
            WM_DESTROY => {
                let old = PICKER.with(|p| p.borrow_mut().take());
                if let Some(p) = old {
                    if !p.applied {
                        app::accent_preview(p.owner, p.original);
                    }
                    DeleteObject(p.font);
                    EnableWindow(p.owner, 1);
                    SetForegroundWindow(p.owner);
                    SetFocus(p.owner);
                }
                0
            }
            _ => DefWindowProcW(window, msg, w, l),
        }
    }
    pub unsafe fn open(owner: HWND) {
        if let Some(window) = state(|p| p.window) {
            SetForegroundWindow(window);
            return;
        }
        let Some(original) = app::accent_read() else {
            return;
        };
        let instance = GetModuleHandleW(null_mut());
        let name = wide("TrayPadAccentPicker");
        RegisterClassW(&WndClassW {
            style: 0,
            wnd_proc: Some(proc),
            cls_extra: 0,
            wnd_extra: 0,
            instance,
            icon: null_mut(),
            cursor: LoadCursorW(null_mut(), IDC_ARROW),
            background: GetStockObject(4),
            menu_name: null_mut(),
            class_name: name.as_ptr(),
        });
        let d = |n| chrome::dip(owner, n);
        let mut rect = Rect::default();
        GetWindowRect(owner, &mut rect);
        let target = Rect {
            left: rect.left,
            top: rect.top,
            right: rect.right,
            bottom: rect.bottom,
        };
        let monitor = MonitorFromRect(&target, MONITOR_DEFAULT_TO_NEAREST);
        let mut info = MonitorInfo {
            size: std::mem::size_of::<MonitorInfo>() as u32,
            monitor: Rect::default(),
            work: Rect::default(),
            flags: 0,
        };
        if GetMonitorInfoW(monitor, &mut info) == 0 {
            return;
        }
        let width = d(262).min(info.work.right - info.work.left);
        let height = d(322).min(info.work.bottom - info.work.top);
        let x = (rect.right - width).clamp(info.work.left, info.work.right - width);
        let y = (rect.top - height).clamp(info.work.top, info.work.bottom - height);
        let window = CreateWindowExW(
            0x00010000,
            name.as_ptr(),
            wide("TrayPad accent").as_ptr(),
            WS_POPUP | 0x00c00000 | WS_SYSMENU,
            x,
            y,
            width,
            height,
            owner,
            null_mut(),
            instance,
            null_mut(),
        );
        if window.is_null() {
            return;
        }
        let dark = 1i32;
        DwmSetWindowAttribute(window, 20, &dark as *const _ as *const _, 4);
        let d = |n| unit(window, n);
        let make =
            |class: &str, title: &str, style: u32, id: usize, x: i32, y: i32, w: i32, h: i32| {
                CreateWindowExW(
                    0,
                    wide(class).as_ptr(),
                    wide(title).as_ptr(),
                    WS_CHILD | WS_VISIBLE | style,
                    d(x),
                    d(y),
                    d(w),
                    d(h),
                    window,
                    id as _,
                    instance,
                    null_mut(),
                )
            };
        let label = make(
            "STATIC",
            "RGB hex — readable accent",
            0,
            0,
            16,
            202,
            224,
            18,
        );
        let edit = make(
            "EDIT",
            &hex(original),
            0x00800000 | 0x00010000,
            HEX,
            16,
            223,
            105,
            24,
        );
        let apply = make(
            "BUTTON",
            "Apply",
            0x00010000 | BS_OWNERDRAW,
            APPLY,
            16,
            255,
            100,
            26,
        );
        let cancel = make(
            "BUTTON",
            "Cancel",
            0x00010000 | BS_OWNERDRAW,
            CANCEL,
            124,
            255,
            100,
            26,
        );
        if [label, edit, apply, cancel].iter().any(|h| h.is_null()) {
            DestroyWindow(window);
            return;
        }
        let font = CreateFontW(
            -d(13).max(12),
            0,
            0,
            0,
            400,
            0,
            0,
            0,
            1,
            0,
            0,
            5,
            0,
            wide("Segoe UI").as_ptr(),
        );
        for child in [label, edit, apply, cancel] {
            SendMessageW(child, WM_SETFONT, font as WPARAM, 1);
        }
        SendMessageW(edit, 0x00c5, 7, 0);
        SetWindowSubclass(edit, edit_key, 1, window as usize);
        let (h, s, v) = to_hsv(original);
        PICKER.with(|p| {
            *p.borrow_mut() = Some(Picker {
                window,
                owner,
                edit,
                apply,
                original,
                color: original,
                h,
                s,
                v,
                writing: false,
                applied: false,
                font,
            })
        });
        EnableWindow(owner, 0);
        ShowWindow(window, SW_SHOW);
        SetFocus(edit);
    }
    pub unsafe fn pretranslate(msg: &Msg) -> bool {
        let Some(window) = state(|p| p.window) else {
            return false;
        };
        if msg.hwnd != window && GetParent(msg.hwnd) != window {
            return false;
        }
        if msg.message == WM_KEYDOWN && msg.w_param == VK_ESCAPE {
            DestroyWindow(window);
            return true;
        }
        if msg.message == WM_KEYDOWN
            && msg.w_param == 13
            && state(|p| msg.hwnd == p.edit).unwrap_or(false)
        {
            complete(window);
            return true;
        }
        IsDialogMessageW(window, msg) != 0
    }
    pub unsafe fn cancel_for(owner: HWND) {
        if let Some(window) = state(|p| (p.owner == owner).then_some(p.window)).flatten() {
            DestroyWindow(window);
        }
    }
}
#[cfg(windows)]
pub use picker::{cancel_for, open, pretranslate};

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn accent_roundtrip_isolated_from_notes() {
        let dir = std::env::temp_dir().join(format!(
            "traypad-accent-test-{}-{:?}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        crate::core::save_tab(&dir, 0, "note fixture").unwrap();
        assert_eq!(load(&dir), DEFAULT);
        save(&dir, 0x0080aa20).unwrap();
        assert_eq!(load(&dir), readable(0x0080aa20));
        assert_eq!(crate::core::load_tab(&dir, 0).unwrap(), "note fixture");
        std::fs::write(dir.join(FILE), "broken").unwrap();
        assert_eq!(load(&dir), DEFAULT);
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn selected_colors_and_x_stay_readable() {
        for c in [0, 0x101010, DEFAULT, 0xffffff, 0x0000ff, 0xff0000, 0x00ff00] {
            let c = readable(c);
            assert!(luminance(c) >= 0.1);
            let l = luminance(c);
            assert!(if foreground(c) == 0 {
                (l + 0.05) / 0.05 >= 4.5
            } else {
                1.05 / (l + 0.05) >= 4.5
            });
            assert_eq!(from_hex(&hex(c)), Some(c));
            let (h, s, v) = to_hsv(c);
            assert_eq!(hsv(h, s, v), c);
        }
        assert_eq!(readable(DEFAULT), DEFAULT);
        assert_eq!(from_hex("#BAD"), None);
    }
}
