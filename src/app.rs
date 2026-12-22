//! Win32 editor, local note tabs, and tray lifecycle.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::ptr::null_mut;

use crate::{chrome, core, tray};
use std::time::{Duration, Instant};
use crate::win32::*;
use crate::window_layout::{self, Bounds};

const BLACK: u32 = 0x0000_0000;
const TEXT_COLOR: u32 = 0x00F5_F4F4; // #F4F4F5 as COLORREF (TrayVault dark text)
const SAVE_TIMER: usize = 1;
const SAVE_DELAY_MS: u32 = 400;
const SCROLL_TIMER: usize = 2;
const SCROLL_DELAY_MS: u32 = 750;
const WS_CLIPSIBLINGS: u32 = 0x0400_0000;

struct Pane {
    edit: HWND,
    old_proc: isize,
    saved: String,
}

struct State {
    window: HWND,
    edit: HWND,
    panes: BTreeMap<usize, Pane>,
    tabs: core::Tabs,
    bar: chrome::Bar,
    scroll_cover: HWND,
    scroll_until: Option<Instant>,
    font: HFONT,
    black_brush: HBRUSH,
    font_px: i32,
    dir: PathBuf,
    tray_icon: *mut std::ffi::c_void,
    tray_ready: bool,
    taskbar_created: u32,
    normal_bounds: Bounds,
}

thread_local! {
    static STATE: RefCell<Option<State>> = const { RefCell::new(None) };
}

fn with_state<R>(f: impl FnOnce(&mut State) -> R) -> Option<R> {
    STATE.with(|cell| cell.borrow_mut().as_mut().map(f))
}

fn make_font(px: i32) -> HFONT {
    let face = wide("Consolas");
    unsafe {
        CreateFontW(
            -px, 0, 0, 0, 400, 0, 0, 0, 1, 0, 2, 5, 49, face.as_ptr(),
        )
    }
}

// Win32 calls on our thread can synchronously re-enter either window
// procedure. Never hold the RefCell borrow across a call into Windows.
fn apply_font(px: i32) {
    let new_font = make_font(px);
    if new_font.is_null() {
        return;
    }
    let state = with_state(|s| {
        s.font_px = px;
        let editors: Vec<_> = s.panes.values().map(|pane| pane.edit).collect();
        (editors, std::mem::replace(&mut s.font, new_font))
    });
    unsafe {
        if let Some((editors, old)) = state {
            for edit in editors {
                SendMessageW(edit, WM_SETFONT, new_font as WPARAM, 1);
            }
            if !old.is_null() {
                DeleteObject(old);
            }
        } else {
            DeleteObject(new_font);
        }
    }
}

fn editor_text(edit: HWND) -> std::io::Result<String> {
    unsafe {
        // A zero result can also mean a valid empty note.
        SetLastError(0);
        let len = GetWindowTextLengthW(edit);
        if len == 0 {
            let err = std::io::Error::last_os_error();
            return if err.raw_os_error() == Some(0) { Ok(String::new()) } else { Err(err) };
        }
        let capacity = len.checked_add(1).ok_or_else(|| std::io::Error::other("Note too large"))?;
        let mut buf = vec![0u16; capacity as usize];
        if GetWindowTextW(edit, buf.as_mut_ptr(), capacity) != len {
            return Err(std::io::Error::other("Incomplete editor text"));
        }
        String::from_utf16(&buf[..len as usize])
            .map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))
    }
}

fn save_now() -> std::io::Result<()> {
    let Some((edit, dir, index)) = with_state(|s| (s.edit, s.dir.clone(), s.tabs.active_id())) else {
        return Ok(());
    };
    let text = editor_text(edit)?;
    let changed = with_state(|s| s.panes.get(&index).is_some_and(|pane| pane.saved != text));
    if changed == Some(true) {
        core::save_tab(&dir, index, &text)?;
        with_state(|s| {
            if let Some(pane) = s.panes.get_mut(&index) {
                pane.saved = text;
            }
        });
    }
    Ok(())
}

fn storage_message(window: HWND, text: &str) {
    let text = wide(text);
    let title = wide("TrayPad");
    unsafe { MessageBoxW(window, text.as_ptr(), title.as_ptr(), 0x10); }
}

fn change_zoom(px: i32) {
    apply_font(px);
    if let Some(dir) = with_state(|s| s.dir.clone()) {
        let _ = core::save_zoom(&dir, px);
    }
}

unsafe fn show_editor(hwnd: HWND) {
    ShowWindow(hwnd, if IsIconic(hwnd) != 0 { SW_RESTORE } else { SW_SHOW });
    SetForegroundWindow(hwnd);
    if let Some(edit) = with_state(|s| s.edit) { SetFocus(edit); }
}

unsafe fn hide_editor(hwnd: HWND) {
    if !with_state(|s| s.tray_ready).unwrap_or(false) {
        PostMessageW(hwnd, WM_CLOSE, 0, 0);
        return;
    }
    if let Err(err) = save_now() {
        show_editor(hwnd);
        storage_message(hwnd, &format!("TrayPad could not save your note. Your edits are still open.\n\n{err}"));
        return;
    }
    KillTimer(hwnd, SAVE_TIMER);
    remember_window(hwnd);
    ShowWindow(hwnd, SW_HIDE);
}

unsafe fn register_tray(hwnd: HWND, icon: *mut std::ffi::c_void) -> bool {
    let ready = tray::add(hwnd, icon);
    with_state(|s| s.tray_ready = ready);
    ready
}

unsafe fn reset_zoom_key(msg: u32, key: WPARAM) -> bool {
    msg == WM_KEYDOWN && matches!(key, 0x30 | 0x60)
        && GetKeyState(VK_CONTROL) < 0 && GetKeyState(0x12) >= 0
}

fn tab_key(msg: u32, key: WPARAM) -> bool {
    msg == WM_KEYDOWN && matches!(key, 0x54 | 0x09 | 0x21 | 0x22)
        && unsafe { GetKeyState(VK_CONTROL) < 0 && GetKeyState(0x12) >= 0 }
}

unsafe fn create_pane(hwnd: HWND, text: String) -> std::io::Result<Pane> {
    let edit = CreateWindowExW(
        0, wide("EDIT").as_ptr(), null_mut(),
        WS_CHILD | WS_CLIPSIBLINGS | WS_VSCROLL | ES_MULTILINE
            | ES_AUTOVSCROLL | ES_WANTRETURN | ES_NOHIDESEL,
        0, 0, 760, 540, hwnd, null_mut(), GetModuleHandleW(null_mut()), null_mut(),
    );
    if edit.is_null() {
        return Err(std::io::Error::last_os_error());
    }
    SetWindowTheme(edit, wide("DarkMode_Explorer").as_ptr(), null_mut());
    SendMessageW(edit, EM_SETMARGINS, (EC_LEFTMARGIN | EC_RIGHTMARGIN) as WPARAM, (8 | (8 << 16)) as LPARAM);
    if SetWindowTextW(edit, wide(&text).as_ptr()) == 0 || editor_text(edit).as_ref().ok() != Some(&text) {
        DestroyWindow(edit);
        return Err(std::io::Error::other("TrayPad could not display the entire note."));
    }
    let old_proc = SetWindowLongPtrW(edit, GWLP_WNDPROC, edit_proc as *const std::ffi::c_void as isize);
    if old_proc == 0 {
        DestroyWindow(edit);
        return Err(std::io::Error::other("TrayPad could not initialize the editor."));
    }
    Ok(Pane { edit, old_proc, saved: text })
}

#[derive(Clone, Copy)]
enum TabAction {
    Select(usize),
    Add,
    Close(usize),
    Undo,
}

unsafe fn destroy_pane(pane: Pane) {
    SetWindowLongPtrW(pane.edit, GWLP_WNDPROC, pane.old_proc);
    DestroyWindow(pane.edit);
}

unsafe fn apply_tab_action(hwnd: HWND, action: TabAction) -> std::io::Result<()> {
    let Some((dir, old, current, font)) = with_state(|s| {
        (s.dir.clone(), s.edit, s.tabs.clone(), s.font)
    }) else { return Ok(()); };
    let mut tabs = current.clone();
    let closed = match action {
        TabAction::Select(position) => { tabs.select(position)?; None }
        TabAction::Add => { tabs.add()?; None }
        TabAction::Close(position) => Some(tabs.close(position)?),
        TabAction::Undo => { tabs.undo_close(); None }
    };
    if tabs == current { SetFocus(old); return Ok(()); }
    // Flush the live note before changing selection or hiding any tab. A
    // failed note or index write leaves the old UI and original files open.
    save_now()?;
    KillTimer(hwnd, SAVE_TIMER);
    let id = tabs.active_id();
    let existing = with_state(|s| s.panes.get(&id).map(|pane| pane.edit)).flatten();
    let next = if existing.is_none() {
        Some(create_pane(hwnd, core::load_tab(&dir, id)?)?)
    } else { None };
    let is_new = next.is_some();
    let target = existing.or_else(|| next.as_ref().map(|pane| pane.edit))
        .ok_or_else(|| std::io::Error::other("No editor"))?;
    if let Err(err) = core::save_tabs(&dir, &tabs) {
        if let Some(pane) = next { destroy_pane(pane); }
        return Err(err);
    }
    let dropped = with_state(|s| {
        if let Some(pane) = next { s.panes.insert(id, pane); }
        s.edit = target;
        s.tabs = tabs;
        if old != target { s.scroll_until = None; }
        closed.and_then(|closing| s.panes.remove(&closing))
    }).flatten();
    if old != target {
        KillTimer(hwnd, SCROLL_TIMER);
        ShowWindow(old, SW_HIDE);
        if is_new && !font.is_null() { SendMessageW(target, WM_SETFONT, font as WPARAM, 0); }
    }
    if let Some(pane) = dropped { destroy_pane(pane); }
    layout_editor(hwnd, target);
    ShowWindow(target, SW_SHOWNOACTIVATE);
    update_scroll_cover(target);
    SetFocus(target);
    Ok(())
}

unsafe fn run_tab_action(hwnd: HWND, action: TabAction) {
    if let Err(err) = apply_tab_action(hwnd, action) {
        storage_message(hwnd, &format!("TrayPad could not change tabs. The current note is still open.\n\n{err}"));
        if let Some(edit) = with_state(|s| s.edit) { SetFocus(edit); }
    }
}

unsafe fn update_scroll_cover(edit: HWND) {
    let Some((window, cover, scrolling)) = with_state(|s| {
        (s.window, s.scroll_cover, s.edit != edit || s.scroll_until.is_some())
    }) else { return; };
    if scrolling || IsIconic(window) != 0 {
        ShowWindow(cover, SW_HIDE);
        return;
    }
    let (mut outer, mut inner, mut parent) = (Rect::default(), Rect::default(), Rect::default());
    if GetWindowRect(edit, &mut outer) == 0 || GetClientRect(edit, &mut inner) == 0
        || GetWindowRect(window, &mut parent) == 0 { return; }
    // Mask only the standard nonclient scrollbar. Its width remains allocated
    // at all times, so revealing it never rewraps the note or moves its caret.
    let gutter = outer.right - outer.left - inner.right;
    if gutter > 0 {
        SetWindowPos(cover, null_mut(), outer.right - parent.left - gutter, outer.top - parent.top,
            gutter, outer.bottom - outer.top, SWP_NOACTIVATE | SWP_SHOWWINDOW);
        InvalidateRect(cover, null_mut(), 1);
    } else { ShowWindow(cover, SW_HIDE); }
}

unsafe fn show_scrollbar(edit: HWND) {
    if let Some(window) = with_state(|s| {
        if s.edit != edit { return None; }
        s.scroll_until = Some(Instant::now() + Duration::from_millis(u64::from(SCROLL_DELAY_MS)));
        Some(s.window)
    }).flatten() {
        update_scroll_cover(edit);
        if SetTimer(window, SCROLL_TIMER, SCROLL_DELAY_MS, null_mut()) == 0 {
            with_state(|s| s.scroll_until = None);
            update_scroll_cover(edit);
        }
    }
}

unsafe extern "system" fn edit_proc(
    hwnd: HWND,
    msg: u32,
    w: WPARAM,
    l: LPARAM,
) -> LRESULT {
    if reset_zoom_key(msg, w) {
        change_zoom(core::DEFAULT_FONT_PX);
        update_scroll_cover(hwnd);
        return 0;
    }
    if tab_key(msg, w) {
        if let Some((window, count, position)) = with_state(|s| {
            (s.window, s.tabs.count(), s.tabs.active_position())
        }) {
            let action = match w {
                0x54 if GetKeyState(0x10) < 0 => TabAction::Undo,
                0x54 => TabAction::Add,
                0x21 => TabAction::Select((position + count - 1) % count),
                0x09 if GetKeyState(0x10) < 0 => TabAction::Select((position + count - 1) % count),
                _ => TabAction::Select((position + 1) % count),
            };
            run_tab_action(window, action);
        }
        return 0;
    }
    if msg == WM_CHAR {
        if w == 1 { // Ctrl+A is translated to ASCII SOH.
            SendMessageW(hwnd, EM_SETSEL, 0, -1);
            return 0;
        }
        if w == VK_ESCAPE {
            if let Some(window) = with_state(|s| s.window) {
                hide_editor(window);
            }
            return 0;
        }
    }
    if msg == WM_MOUSEWHEEL && (w & 0xFFFF) & MK_CONTROL != 0 {
        let notches = ((w >> 16) as u16 as i16 as i32) / 120;
        if notches != 0 {
            let next = with_state(|s| core::zoom_by(s.font_px, notches));
            if let Some(next) = next {
                change_zoom(next);
                update_scroll_cover(hwnd);
            }
        }
        return 0;
    }
    let old = with_state(|s| s.panes.values().find(|pane| pane.edit == hwnd).map(|pane| pane.old_proc)).flatten().unwrap_or(0);
    if old == 0 {
        return DefWindowProcW(hwnd, msg, w, l);
    }
    let proc_fn: WndProc = std::mem::transmute(old);
    let watch = matches!(msg, WM_MOUSEWHEEL | WM_VSCROLL | WM_KEYDOWN | WM_CHAR | 0x0200 | 0x00B6 | 0x00B7);
    let first = if watch { CallWindowProcW(proc_fn, hwnd, EM_GETFIRSTVISIBLELINE, 0, 0) } else { 0 };
    let result = CallWindowProcW(proc_fn, hwnd, msg, w, l);
    if watch && (msg == WM_VSCROLL || first != CallWindowProcW(proc_fn, hwnd, EM_GETFIRSTVISIBLELINE, 0, 0)) {
        show_scrollbar(hwnd);
    }
    result
}

fn resize_margin(hwnd: HWND) -> (i32, i32) {
    let dpi = unsafe { GetDpiForWindow(hwnd) }.max(96) as i32;
    ((5 * dpi + 95) / 96, (13 * dpi + 95) / 96)
}

unsafe fn layout_editor(hwnd: HWND, edit: HWND) {
    let (edge, top) = resize_margin(hwnd);
    let mut rect = Rect::default();
    if GetClientRect(hwnd, &mut rect) != 0 {
        let bar_height = chrome::dip(hwnd, 30);
        MoveWindow(edit, edge, top, (rect.right - 2 * edge).max(1),
                   (rect.bottom - top - edge - bar_height).max(1), 1);
        if let Some((bar, count, can_undo)) = with_state(|s| (s.bar, s.tabs.count(), s.tabs.can_undo())) {
            bar.layout(hwnd, rect.right, rect.bottom, edge, count, can_undo);
        }
        update_scroll_cover(edit);
        InvalidateRect(hwnd, null_mut(), 0);
    }
}

unsafe fn hit_test(hwnd: HWND, point: LPARAM) -> LRESULT {
    let mut rect = Rect::default();
    if GetWindowRect(hwnd, &mut rect) == 0 {
        return HTCLIENT;
    }
    // WM_NCHITTEST coordinates are signed, including left/upper monitors.
    let x = point as u16 as i16 as i32 - rect.left;
    let y = (point >> 16) as u16 as i16 as i32 - rect.top;
    let (edge, top) = resize_margin(hwnd);
    let left = x >= 0 && x < edge;
    let right = x < rect.right - rect.left && x >= rect.right - rect.left - edge;
    let bottom = y < rect.bottom - rect.top && y >= rect.bottom - rect.top - edge;
    if y >= 0 && y < edge {
        return if left { HTTOPLEFT } else if right { HTTOPRIGHT } else { HTTOP };
    }
    if bottom {
        return if left { HTBOTTOMLEFT } else if right { HTBOTTOMRIGHT } else { HTBOTTOM };
    }
    if left { HTLEFT }
    else if right { HTRIGHT }
    else if y >= edge && y < top { HTCAPTION }
    else { HTCLIENT }
}

unsafe fn capture_normal_bounds(hwnd: HWND) {
    if IsIconic(hwnd) != 0 {
        return;
    }
    let mut r = Rect::default();
    if GetWindowRect(hwnd, &mut r) != 0 {
        let width = r.right.saturating_sub(r.left);
        let height = r.bottom.saturating_sub(r.top);
        if width > 0 && height > 0 {
            with_state(|s| s.normal_bounds = Bounds { x: r.left, y: r.top, width, height });
        }
    }
}

unsafe fn remember_window(hwnd: HWND) {
    // A minimized window can report icon coordinates instead of its screen bounds.
    capture_normal_bounds(hwnd);
    if let Some((dir, bounds)) = with_state(|s| (s.dir.clone(), s.normal_bounds)) {
        let _ = window_layout::save(&dir, bounds);
    }
}

unsafe fn work_area(saved: Option<Bounds>) -> Option<Bounds> {
    let anchor = saved.unwrap_or(Bounds { x: 0, y: 0, width: 1, height: 1 });
    let r = Rect { left: anchor.x, top: anchor.y, right: anchor.x + anchor.width,
                   bottom: anchor.y + anchor.height };
    let monitor = MonitorFromRect(&r, if saved.is_some() { MONITOR_DEFAULT_TO_NEAREST } else { MONITOR_DEFAULT_TO_PRIMARY });
    let mut i = MonitorInfo { size: std::mem::size_of::<MonitorInfo>() as u32, monitor: Rect::default(),
                              work: Rect::default(), flags: 0 };
    if monitor.is_null() || GetMonitorInfoW(monitor, &mut i) == 0 { return None; }
    let width = i.work.right - i.work.left;
    let height = i.work.bottom - i.work.top;
    (width > 0 && height > 0).then_some(Bounds { x: i.work.left, y: i.work.top, width, height })
}

unsafe extern "system" fn window_proc(
    hwnd: HWND,
    msg: u32,
    w: WPARAM,
    l: LPARAM,
) -> LRESULT {
    if msg != 0 && with_state(|s| s.taskbar_created == msg).unwrap_or(false) {
        if let Some(icon) = with_state(|s| s.tray_icon) {
            if !register_tray(hwnd, icon) { show_editor(hwnd); }
        }
        return 0;
    }
    match msg {
        tray::SHOW => { show_editor(hwnd); 0 }
        tray::CALLBACK => {
            tray::event(hwnd, w, l, || {
                if IsWindowVisible(hwnd) == 0 || IsIconic(hwnd) != 0 { show_editor(hwnd); }
                else { hide_editor(hwnd); }
            });
            0
        }
        WM_NCCALCSIZE => 0, // Keep Win32 tracking, but give the full window to the black client.
        WM_NCHITTEST => hit_test(hwnd, l),
        // The resize style is for tracking only. Do not let the system paint its frame.
        WM_NCPAINT => 0,
        WM_NCACTIVATE => DefWindowProcW(hwnd, msg, w, -1),
        WM_GETMINMAXINFO => {
            let bounds = &mut *(l as *mut MinMaxInfo);
            bounds.min_track.x = window_layout::MIN_WIDTH;
            bounds.min_track.y = window_layout::MIN_HEIGHT;
            0
        }
        WM_WINDOWPOSCHANGED => {
            capture_normal_bounds(hwnd);
            // The default handler generates WM_SIZE for our editor layout.
            DefWindowProcW(hwnd, msg, w, l)
        }
        WM_SIZE if w != SIZE_MINIMIZED => {
            if let Some(edit) = with_state(|s| s.edit) {
                layout_editor(hwnd, edit);
            }
            0
        }
        WM_DPICHANGED => {
            let suggested = &*(l as *const Rect);
            SetWindowPos(hwnd, null_mut(), suggested.left, suggested.top,
                suggested.right - suggested.left, suggested.bottom - suggested.top, SWP_NOACTIVATE | 0x0004);
            if let Some(edit) = with_state(|s| s.edit) { layout_editor(hwnd, edit); }
            0
        }
        WM_PAINT => {
            let mut paint: PaintStruct = std::mem::zeroed();
            let dc = BeginPaint(hwnd, &mut paint);
            let (edge, top) = resize_margin(hwnd);
            let mut client = Rect::default();
            if !dc.is_null() && GetClientRect(hwnd, &mut client) != 0 {
                chrome::fill(dc, &Rect { left: edge, top: edge, right: client.right-edge, bottom: top }, chrome::RED);
            }
            EndPaint(hwnd, &paint);
            0
        }
        WM_DRAWITEM => {
            if let Some(draw) = (l as *const DrawItemStruct).as_ref() {
                if let Some(active) = with_state(|s| {
                    s.bar.owns(draw.control_id as usize, draw.window, s.tabs.count()).then_some(s.tabs.active_position())
                }).flatten() {
                    chrome::paint_button(draw, active);
                    return 1;
                }
            }
            0
        }
        WM_SETFOCUS => {
            if let Some(edit) = with_state(|s| s.edit) {
                SetFocus(edit);
            }
            0
        }
        WM_COMMAND => {
            let code = (w >> 16) & 0xFFFF;
            let is_edit = with_state(|s| s.edit == l as HWND).unwrap_or(false);
            if is_edit && code == EN_CHANGE {
                SetTimer(hwnd, SAVE_TIMER, SAVE_DELAY_MS, null_mut());
                update_scroll_cover(l as HWND);
            } else if l != 0 && matches!(code, 0 | chrome::CLOSE_TAB) {
                let id = w & 0xFFFF;
                if let Some(action) = with_state(|s| {
                    if !s.bar.owns(id, l as HWND, s.tabs.count()) { return None; }
                    match (code, id) {
                        (0, chrome::ADD_TAB) => Some(TabAction::Add),
                        (0, chrome::UNDO_TAB) => Some(TabAction::Undo),
                        (0, tab) => Some(TabAction::Select(tab - chrome::FIRST_TAB)),
                        (chrome::CLOSE_TAB, tab) if (chrome::FIRST_TAB..chrome::ADD_TAB).contains(&tab) =>
                            Some(TabAction::Close(tab - chrome::FIRST_TAB)),
                        _ => None,
                    }
                }).flatten() {
                    run_tab_action(hwnd, action);
                }
            }
            0
        }
        WM_TIMER => {
            if w == SAVE_TIMER {
                KillTimer(hwnd, SAVE_TIMER);
                let _ = save_now();
            } else if w == SCROLL_TIMER {
                if let Some((edit, until)) = with_state(|s| (s.edit, s.scroll_until)) {
                    if GetCapture() != edit && until.is_none_or(|deadline| Instant::now() >= deadline) {
                        KillTimer(hwnd, SCROLL_TIMER);
                        with_state(|s| s.scroll_until = None);
                        update_scroll_cover(edit);
                    }
                }
            }
            0
        }
        WM_CTLCOLOREDIT | WM_CTLCOLORSTATIC => {
            let dc = w as HDC;
            SetTextColor(dc, TEXT_COLOR);
            SetBkColor(dc, BLACK);
            with_state(|s| s.black_brush as LRESULT).unwrap_or(0)
        }
        WM_KEYDOWN if w == VK_ESCAPE => {
            hide_editor(hwnd);
            0
        }
        WM_EXITSIZEMOVE => {
            remember_window(hwnd);
            0
        }
        WM_CLOSE => {
            // Flush before destruction while the edit control is still valid.
            KillTimer(hwnd, SAVE_TIMER);
            if let Err(err) = save_now() {
                storage_message(hwnd, &format!(
                    "TrayPad could not save your note. Your edits are still open. You can copy them, or fix the storage problem and press Esc to retry.\n\n{err}"
                ));
                return 0;
            }
            remember_window(hwnd);
            DefWindowProcW(hwnd, msg, w, l)
        }
        WM_DESTROY => {
            tray::remove(hwnd);
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, w, l),
    }
}

fn appdata_dir() -> PathBuf {
    if let Some(path) = std::env::var_os("APPDATA").filter(|value| !value.is_empty()) {
        return core::store_dir(&PathBuf::from(path));
    }
    core::store_dir(PathBuf::from(".").as_path())
}

pub fn run() {
    unsafe {
        let class_name = wide("TrayPadWindow");
        let tray_only = std::env::args_os().skip(1).any(|arg| arg == "--tray");
        let _instance = match tray::Instance::acquire(&class_name, !tray_only) {
            Ok(Some(instance)) => instance,
            Ok(None) => return,
            Err(err) => {
                storage_message(null_mut(), &format!("TrayPad could not start.\n\n{err}"));
                return;
            }
        };
        let dir = appdata_dir();
        let font_px = core::load_zoom(&dir);
        let stored = core::load_tabs(&dir).and_then(|tabs| core::load_tab(&dir, tabs.active_id()).map(|text| (tabs, text)));
        let (tabs, text) = match stored {
            Ok(stored) => stored,
            Err(err) => {
                storage_message(null_mut(), &format!(
                    "TrayPad could not read your note or tab settings. No note file was changed.\n\n{err}"
                ));
                return;
            }
        };

        let instance = GetModuleHandleW(null_mut());
        let black_brush = CreateSolidBrush(BLACK);
        let icon = LoadIconW(instance, std::ptr::without_provenance(1));
        let app_icon = if icon.is_null() {
            LoadIconW(null_mut(), std::ptr::without_provenance(32512))
        } else {
            icon
        };
        let small_icon = LoadImageW(
            instance, std::ptr::without_provenance(1), IMAGE_ICON, 16, 16, LR_SHARED,
        );
        let large_icon = LoadImageW(
            instance, std::ptr::without_provenance(1), IMAGE_ICON, 32, 32, LR_SHARED,
        );
        let small_icon = if small_icon.is_null() { app_icon } else { small_icon };
        let large_icon = if large_icon.is_null() { app_icon } else { large_icon };
        let taskbar_created = RegisterWindowMessageW(wide("TaskbarCreated").as_ptr());
        let class = WndClassW {
            style: 0,
            wnd_proc: Some(window_proc),
            cls_extra: 0,
            wnd_extra: 0,
            instance,
            icon: large_icon,
            cursor: LoadCursorW(null_mut(), IDC_ARROW),
            background: black_brush,
            menu_name: null_mut(),
            class_name: class_name.as_ptr(),
        };
        RegisterClassW(&class);

        let title = wide("TrayPad"); // Taskbar label and window identity, not visible chrome.
        let remembered = window_layout::load(&dir);
        let start = work_area(remembered).map(|work| window_layout::fit(remembered, work))
            .unwrap_or(Bounds { x: 40, y: 40, width: 760, height: 540 });
        let hwnd = CreateWindowExW(
            WS_EX_APPWINDOW,
            class_name.as_ptr(),
            title.as_ptr(),
            // Give Explorer native minimize/restore without a caption or buttons.
            WS_POPUP | WS_THICKFRAME | WS_SYSMENU | WS_MINIMIZEBOX | 0x0200_0000,
            start.x,
            start.y,
            start.width,
            start.height,
            null_mut(),
            null_mut(),
            instance,
            null_mut(),
        );
        if hwnd.is_null() {
            return;
        }
        // Shared icon handles remain valid for the life of the process.
        SendMessageW(hwnd, WM_SETICON, ICON_SMALL, small_icon as LPARAM);
        SendMessageW(hwnd, WM_SETICON, ICON_BIG, large_icon as LPARAM);

        let border = DWMWA_COLOR_NONE;
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_BORDER_COLOR,
            &border as *const u32 as *const std::ffi::c_void,
            4,
        );

        let Some(bar) = chrome::Bar::create(hwnd, instance) else {
            storage_message(hwnd, "TrayPad could not open the tab bar. Your notes are unchanged.");
            return;
        };
        let scroll_cover = CreateWindowExW(0, wide("STATIC").as_ptr(), null_mut(),
            WS_CHILD | WS_CLIPSIBLINGS, 0, 0, 1, 1, hwnd, null_mut(), instance, null_mut());
        if scroll_cover.is_null() {
            storage_message(hwnd, "TrayPad could not initialize the window. Your notes are unchanged.");
            return;
        }
        let pane = match create_pane(hwnd, text) {
            Ok(pane) => pane,
            Err(err) => {
                storage_message(hwnd, &format!("{err} Your notes are unchanged."));
                return;
            }
        };
        let edit = pane.edit;
        let panes = BTreeMap::from([(tabs.active_id(), pane)]);
        STATE.with(|cell| {
            *cell.borrow_mut() = Some(State {
                window: hwnd, edit, panes, tabs, bar, scroll_cover, scroll_until: None,
                font: null_mut(), black_brush, font_px, dir, tray_icon: app_icon,
                tray_ready: false, taskbar_created, normal_bounds: start,
            });
        });
        layout_editor(hwnd, edit);
        apply_font(font_px);
        ShowWindow(edit, SW_SHOWNOACTIVATE);
        update_scroll_cover(edit);

        let ready = register_tray(hwnd, app_icon);
        if !tray_only || !ready {
            show_editor(hwnd);
            UpdateWindow(hwnd);
        }

        let mut msg = Msg {
            hwnd: null_mut(),
            message: 0,
            w_param: 0,
            l_param: 0,
            time: 0,
            pt: Point::default(),
            l_private: 0,
        };
        loop {
            let got = GetMessageW(&mut msg, null_mut(), 0, 0);
            if got <= 0 {
                break;
            }
            // Do not translate Ctrl+0 into an editor character.
            if !(reset_zoom_key(msg.message, msg.w_param) || tab_key(msg.message, msg.w_param))
                || !with_state(|s| msg.hwnd == s.edit).unwrap_or(false)
            {
                TranslateMessage(&msg);
            }
            DispatchMessageW(&msg);
        }
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_button_command_flushes_current_note_and_activates_new_tab() {
        unsafe {
            let dir = std::env::temp_dir().join(format!(
                "traypad-native-tabs-{}-{}", std::process::id(),
                std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()
            ));
            let instance = GetModuleHandleW(null_mut());
            let class_name = wide("TrayPadTabsUnitFixture");
            let black_brush = CreateSolidBrush(BLACK);
            let class = WndClassW {
                style: 0, wnd_proc: Some(window_proc), cls_extra: 0, wnd_extra: 0,
                instance, icon: null_mut(), cursor: null_mut(), background: black_brush,
                menu_name: null_mut(), class_name: class_name.as_ptr(),
            };
            assert_ne!(RegisterClassW(&class), 0);
            let hwnd = CreateWindowExW(0, class_name.as_ptr(), null_mut(), WS_POPUP,
                0, 0, 400, 300, null_mut(), null_mut(), instance, null_mut());
            assert!(!hwnd.is_null());
            let bar = chrome::Bar::create(hwnd, instance).unwrap();
            let scroll_cover = CreateWindowExW(0, wide("STATIC").as_ptr(), null_mut(),
                WS_CHILD, 0, 0, 1, 1, hwnd, null_mut(), instance, null_mut());
            assert!(!scroll_cover.is_null());
            core::save_tab(&dir, 0, "legacy text").unwrap();
            let first = create_pane(hwnd, core::load_tab(&dir, 0).unwrap()).unwrap();
            let edit = first.edit;
            let panes = BTreeMap::from([(0, first)]);
            STATE.with(|cell| {
                *cell.borrow_mut() = Some(State {
                    window: hwnd, edit, panes, tabs: core::Tabs::default(), bar,
                    scroll_cover, scroll_until: None, font: null_mut(), black_brush,
                    font_px: core::DEFAULT_FONT_PX, dir: dir.clone(), tray_icon: null_mut(),
                    tray_ready: false, taskbar_created: 0,
                    normal_bounds: Bounds { x: 0, y: 0, width: 400, height: 300 },
                });
            });
            assert_ne!(SetWindowTextW(edit, wide("new first note text").as_ptr()), 0);
            // A native BUTTON receives BM_CLICK and sends the actual WM_COMMAND
            // notification to our hidden parent. Pointer hit-testing is separate.
            layout_editor(hwnd, edit);
            SendMessageW(bar.add, 0x00F5, 0, 0);
            let opened = core::load_tabs(&dir).unwrap();
            assert_eq!((opened.count(), opened.active_id()), (2, 1));
            assert_eq!(core::load_tab(&dir, 0).unwrap(), "new first note text");
            let next = with_state(|s| s.edit).unwrap();
            assert_ne!(next, edit);
            assert_eq!(editor_text(next).unwrap(), "");
            assert_ne!(SetWindowTextW(next, wide("second note").as_ptr()), 0);
            SendMessageW(bar.tabs[0], 0x00F5, 0, 0);
            assert_eq!(with_state(|s| s.edit), Some(edit));
            assert_eq!(core::load_tab(&dir, 1).unwrap(), "second note");

            // Run the native tab subclass's paired middle-button messages.
            let inside = 8 | (8 << 16);
            SendMessageW(bar.tabs[1], WM_MBUTTONDOWN, 0, inside);
            SendMessageW(bar.tabs[1], WM_MBUTTONUP, 0, -1);
            assert_eq!(core::load_tabs(&dir).unwrap().count(), 2, "dragging away cancels");
            SendMessageW(bar.tabs[1], WM_MBUTTONDOWN, 0, inside);
            SendMessageW(bar.tabs[1], WM_MBUTTONUP, 0, inside);
            assert_eq!(core::load_tabs(&dir).unwrap().count(), 1);
            SendMessageW(bar.undo, 0x00F5, 0, 0);
            let reopened = core::load_tabs(&dir).unwrap();
            assert_eq!((reopened.count(), reopened.active_id()), (2, 1));
            assert_eq!(editor_text(with_state(|s| s.edit).unwrap()).unwrap(), "second note");

            DestroyWindow(hwnd);
            STATE.with(|cell| { cell.borrow_mut().take(); });
            DeleteObject(black_brush);
            let _ = std::fs::remove_file(dir.join("notes.txt"));
            let _ = std::fs::remove_file(dir.join("note-2.txt"));
            let _ = std::fs::remove_file(dir.join("tabs.txt"));
            let _ = std::fs::remove_dir(dir);
        }
    }
}
