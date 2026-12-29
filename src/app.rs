//! Win32 editor, local note tabs, and tray lifecycle.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::ptr::null_mut;

use crate::{chrome, core, rich, tray};
use std::time::{Duration, Instant};
use crate::win32::*;
use crate::window_layout::{self, Bounds};
use crate::window_layout::docking::{self, Action, FloatingPlacement, Gesture, Mode, Preference, Region};
use crate::window_layout::docking_storage::Snapshot;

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
    markdown: bool,
    lf_only: bool,
}

#[derive(Clone, Copy)]
struct ResizeDrag {
    x: i32, y: i32, normal: Bounds, dpi: u32, action: Action, started: bool,
}

struct State {
    window: HWND,
    edit: HWND,
    panes: BTreeMap<usize, Pane>,
    tabs: core::Tabs,
    markdown_ids: BTreeSet<usize>,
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
    normal_dpi: u32,
    preference: Preference,
    docking_snapshot: Option<Snapshot>,
    pending_mode: Option<Mode>,
    rolled: bool,
    topmost: bool,
    drag: Option<ResizeDrag>,
    last_drag_resized: bool,
    placing: bool,
    placement_valid: bool,
    was_iconic: bool,
    accent: u32,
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
    let physical=with_state(|s|s.window).map(|w|chrome::dip(w,px)).unwrap_or(px);
    let new_font = make_font(physical);
    if new_font.is_null() {
        return;
    }
    let state = with_state(|s| {
        s.font_px = px;
        let editors: Vec<_> = s.panes.values().map(|pane| (pane.edit, pane.markdown)).collect();
        (editors, std::mem::replace(&mut s.font, new_font))
    });
    unsafe {
        if let Some((editors, old)) = state {
            for (edit, markdown) in editors {
                if markdown {
                    let _ = rich::restyle(edit, chrome::dip(edit,px));
                } else {
                    SendMessageW(edit, WM_SETFONT, new_font as WPARAM, 1);
                    let pad=chrome::dip(edit,8);
                    SendMessageW(edit,EM_SETMARGINS,(EC_LEFTMARGIN|EC_RIGHTMARGIN) as WPARAM,(pad|(pad<<16)) as LPARAM);
                }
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
    if with_state(|s| s.panes.values().find(|p| p.edit == edit).is_some_and(|p| p.markdown)).unwrap_or(false) {
        return unsafe { rich::text(edit, true) };
    }
    plain_editor_text(edit)
}

fn plain_editor_text(edit: HWND) -> std::io::Result<String> {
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
        let lf = with_state(|s| s.panes.get(&index).is_some_and(|p| p.lf_only)).unwrap_or(false);
        let stored = if lf { text.replace("\r\n", "\n") } else { text.clone() };
        core::save_tab(&dir, index, &stored)?;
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
    reanchor(hwnd);
    let was_placing=with_state(|s|std::mem::replace(&mut s.placing,true)).unwrap_or(false);
    ShowWindow(hwnd, if IsIconic(hwnd) != 0 { SW_RESTORE } else { SW_SHOW });
    with_state(|s|{s.placing=was_placing;s.was_iconic=false;});
    reanchor(hwnd);
    if let Some(mode)=with_state(|s|s.pending_mode).flatten() {change_mode(hwnd,mode);}
    SetForegroundWindow(hwnd);
    if let Some((edit, rolled)) = with_state(|s| (s.edit, s.rolled)) {
        SetFocus(if rolled { hwnd } else { edit });
    }
}

fn hide_destination(saved: std::io::Result<()>, tray_ready: bool) -> std::io::Result<i32> {
    // Never discard or hide edits that failed to save. Without a usable
    // notification icon the taskbar must remain a recovery route.
    saved?;
    Ok(if tray_ready { SW_HIDE } else { SW_MINIMIZE })
}

unsafe fn hide_editor(hwnd: HWND) {
    cancel_drag(hwnd);
    crate::accent::cancel_for(hwnd);
    let saved = save_now();
    let tray_ready = with_state(|s| s.tray_ready).unwrap_or(false);
    let target = match hide_destination(saved, tray_ready) {
        Ok(target) => target,
        Err(err) => {
            show_editor(hwnd);
            storage_message(hwnd, &format!("TrayPad could not save your note. Your edits are still open.\n\n{err}"));
            return;
        }
    };
    KillTimer(hwnd, SAVE_TIMER);
    remember_window(hwnd);
    ShowWindow(hwnd, target);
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

unsafe fn create_pane(hwnd: HWND, text: String, markdown: bool, px: i32) -> std::io::Result<Pane> {
    if markdown && !rich::class_available() {
        return Err(std::io::Error::other("Windows Markdown editor is unavailable."));
    }
    let edit = CreateWindowExW(
        0, wide(if markdown { "RICHEDIT50W" } else { "EDIT" }).as_ptr(), null_mut(),
        WS_CHILD | WS_CLIPSIBLINGS | WS_VSCROLL | ES_MULTILINE
            | ES_AUTOVSCROLL | ES_WANTRETURN | ES_NOHIDESEL
            | if markdown { ES_NOOLEDRAGDROP } else { 0 },
        0, 0, 760, 540, hwnd, null_mut(), GetModuleHandleW(null_mut()), null_mut(),
    );
    if edit.is_null() {
        return Err(std::io::Error::last_os_error());
    }
    SetWindowTheme(edit, wide("DarkMode_Explorer").as_ptr(), null_mut());
    if markdown { rich::initialize(edit); }
    else { SendMessageW(edit, EM_SETMARGINS, (EC_LEFTMARGIN | EC_RIGHTMARGIN) as WPARAM, (8 | (8 << 16)) as LPARAM); }
    let lf_only = !text.contains('\r') && text.contains('\n');
    let normalize_lines = |s: &str| s.replace("\r\n", "\n").replace('\r', "\n");
    // Both Win32 controls can normalize line breaks. Compare logical text, not
    // a line-ending representation, and remember what the control actually read.
    // An unchanged tab never rewrites its original on-disk bytes.
    let displayed = if SetWindowTextW(edit, wide(&text).as_ptr()) != 0 {
        if markdown { rich::text(edit, true).ok() } else { plain_editor_text(edit).ok() }
    } else { None };
    let Some(saved) = displayed.filter(|value| normalize_lines(value) == normalize_lines(&text)) else {
        DestroyWindow(edit);
        return Err(std::io::Error::other("TrayPad could not display the entire note."));
    };
    if markdown {
        if let Err(err) = rich::restyle(edit, chrome::dip(edit,px)) { DestroyWindow(edit); return Err(err); }
        rich::clear_initial_undo(edit);
    }
    let old_proc = SetWindowLongPtrW(edit, GWLP_WNDPROC, edit_proc as *const std::ffi::c_void as isize);
    if old_proc == 0 {
        DestroyWindow(edit);
        return Err(std::io::Error::other("TrayPad could not initialize the editor."));
    }
    Ok(Pane { edit, old_proc, saved, markdown, lf_only })
}

// A user's source note remains accessible even if the inbox rich control or
// its temporary syntax formatter fails. Do not change the saved mode on fallback.
unsafe fn create_stored_pane(hwnd: HWND,text: String,markdown:bool,px:i32)->std::io::Result<Pane> {
    if !markdown {return create_pane(hwnd,text,false,px);}
    match create_pane(hwnd,text.clone(),true,px) {
        Ok(pane)=>Ok(pane),
        Err(err)=>{
            let pane=create_pane(hwnd,text,false,px)?;
            storage_message(hwnd,&format!("Markdown formatting is unavailable. Your note is open as plain text; source and saved format are unchanged.\n\n{err}"));
            Ok(pane)
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TabAction {
    Select(usize),
    Add,
    Close(usize),
    Undo,
    Format(usize),
}

// Owner-drawn Windows buttons send BN_DOUBLECLICKED instead of the
// second BN_CLICKED for a rapid pair. Only Add and Undo are repeatable
// button actions. Tabs deliberately keep their own double-click format.
fn tab_button_action(code: usize, id: usize) -> Option<TabAction> {
    const BN_CLICKED: usize = 0;
    const BN_DOUBLECLICKED: usize = 5;
    match (code, id) {
        (BN_CLICKED | BN_DOUBLECLICKED, chrome::ADD_TAB) => Some(TabAction::Add),
        (BN_CLICKED | BN_DOUBLECLICKED, chrome::UNDO_TAB) => Some(TabAction::Undo),
        (BN_CLICKED, tab) if (chrome::FIRST_TAB..chrome::ADD_TAB).contains(&tab) =>
            Some(TabAction::Select(tab - chrome::FIRST_TAB)),
        (chrome::FORMAT_TAB, tab) if (chrome::FIRST_TAB..chrome::ADD_TAB).contains(&tab) =>
            Some(TabAction::Format(tab - chrome::FIRST_TAB)),
        (chrome::CLOSE_TAB, tab) if (chrome::FIRST_TAB..chrome::ADD_TAB).contains(&tab) =>
            Some(TabAction::Close(tab - chrome::FIRST_TAB)),
        _ => None,
    }
}

unsafe fn destroy_pane(pane: Pane) {
    SetWindowLongPtrW(pane.edit, GWLP_WNDPROC, pane.old_proc);
    DestroyWindow(pane.edit);
}

unsafe fn apply_tab_action(hwnd: HWND, action: TabAction) -> std::io::Result<()> {
    if let TabAction::Format(position) = action {
        apply_tab_action(hwnd, TabAction::Select(position))?;
        return toggle_format(hwnd);
    }
    let Some((dir, old, current, font, px)) = with_state(|s| {
        (s.dir.clone(), s.edit, s.tabs.clone(), s.font, s.font_px)
    }) else { return Ok(()); };
    let mut tabs = current.clone();
    let closed = match action {
        TabAction::Select(position) => { tabs.select(position)?; None }
        TabAction::Add => { tabs.add()?; None }
        TabAction::Close(position) => Some(tabs.close(position)?),
        TabAction::Undo => { tabs.undo_close(); None }
        TabAction::Format(_) => unreachable!(),
    };
    if tabs == current { SetFocus(old); return Ok(()); }
    // Flush the live note before changing selection or hiding any tab. A
    // failed note or index write leaves the old UI and original files open.
    save_now()?;
    KillTimer(hwnd, SAVE_TIMER);
    let id = tabs.active_id();
    let existing = with_state(|s| s.panes.get(&id).map(|pane| pane.edit)).flatten();
    let next = if existing.is_none() {
        Some(create_stored_pane(hwnd, core::load_tab(&dir, id)?, core::load_markdown(&dir, id), px)?)
    } else { None };
    let is_new = next.is_some();
    let target = existing.or_else(|| next.as_ref().map(|pane| pane.edit))
        .ok_or_else(|| std::io::Error::other("No editor"))?;
    if let Err(err) = core::save_tabs(&dir, &tabs) {
        if let Some(pane) = next { destroy_pane(pane); }
        return Err(err);
    }
    let dropped = with_state(|s| {
        if let Some(pane) = next {
            if pane.markdown { s.markdown_ids.insert(id); } else { s.markdown_ids.remove(&id); }
            s.panes.insert(id, pane);
        }
        s.edit = target;
        s.tabs = tabs;
        if old != target { s.scroll_until = None; }
        closed.and_then(|closing| s.panes.remove(&closing))
    }).flatten();
    if old != target {
        KillTimer(hwnd, SCROLL_TIMER);
        ShowWindow(old, SW_HIDE);
        if is_new && !font.is_null() && !with_state(|s| s.markdown_ids.contains(&id)).unwrap_or(false) {
            SendMessageW(target, WM_SETFONT, font as WPARAM, 0);
        }
    }
    if let Some(pane) = dropped { destroy_pane(pane); }
    layout_editor(hwnd, target);
    ShowWindow(target, SW_SHOWNOACTIVATE);
    update_scroll_cover(target);
    SetFocus(target);
    Ok(())
}

// Translate caret offsets between standard EDIT (CRLF) and RichEdit's raw
// CR-only paragraph positions without ever changing the text being saved.
fn logical_index(source: &str, index: u32) -> u32 {
    let units: Vec<u16> = source.encode_utf16().collect();
    let mut position=0;
    let mut logical=0;
    while position < (index as usize).min(units.len()) {
        if units[position]==13 && units.get(position+1)==Some(&10) { position+=2; }
        else { position+=1; }
        logical+=1;
    }
    logical
}
fn native_index(source: &str, logical: u32) -> u32 {
    let units: Vec<u16> = source.encode_utf16().collect();
    let mut position=0;
    for _ in 0..logical {
        if position>=units.len() { break; }
        if units[position]==13 && units.get(position+1)==Some(&10) { position+=2; }
        else { position+=1; }
    }
    position as u32
}

unsafe fn toggle_format(hwnd: HWND) -> std::io::Result<()> {
    let Some((dir,id,old,markdown,font,px)) = with_state(|s|
        (s.dir.clone(),s.tabs.active_id(),s.edit,s.markdown_ids.contains(&s.tabs.active_id()),s.font,s.font_px))
        else { return Ok(()); };
    save_now()?;
    // Persist pending text before replacing the control. The original bytes
    // are reloaded, not regenerated from a formatted or rendered representation.
    let from=if markdown { rich::text(old,false)? } else { plain_editor_text(old)? };
    let (mut start,mut end)=(0u32,0u32);
    SendMessageW(old,0xb0,&mut start as *mut _ as WPARAM,&mut end as *mut _ as LPARAM);
    let first_line=SendMessageW(old,EM_GETFIRSTVISIBLELINE,0,0);
    let pane=create_pane(hwnd,core::load_tab(&dir,id)?,!markdown,px)?;
    let target=pane.edit;
    let to=if pane.markdown { rich::text(target,false) } else { plain_editor_text(target) };
    let to=match to { Ok(text)=>text,Err(err)=>{destroy_pane(pane);return Err(err);} };
    if let Err(err)=core::save_markdown(&dir,id,!markdown) {destroy_pane(pane);return Err(err);}
    let replaced=with_state(|s| {
        s.edit=target;
        if markdown { s.markdown_ids.remove(&id); } else { s.markdown_ids.insert(id); }
        s.scroll_until=None;
        s.panes.insert(id,pane)
    }).flatten();
    KillTimer(hwnd,SAVE_TIMER);
    KillTimer(hwnd,SCROLL_TIMER);
    ShowWindow(old,SW_HIDE);
    if let Some(replaced)=replaced {destroy_pane(replaced);}
    if markdown && !font.is_null() {SendMessageW(target,WM_SETFONT,font as WPARAM,0);}
    layout_editor(hwnd,target);
    ShowWindow(target,SW_SHOWNOACTIVATE);
    SendMessageW(target,EM_SETSEL,native_index(&to,logical_index(&from,start)) as WPARAM,
        native_index(&to,logical_index(&from,end)) as LPARAM);
    let current=SendMessageW(target,EM_GETFIRSTVISIBLELINE,0,0);
    SendMessageW(target,0xb6,0,first_line-current); // EM_LINESCROLL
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
        (s.window, s.scroll_cover, s.rolled || s.edit != edit || s.scroll_until.is_some())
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

unsafe fn plain_paste_key(msg:u32,key:WPARAM)->bool {
    msg==WM_KEYDOWN && ((key==0x56 && GetKeyState(VK_CONTROL)<0 && GetKeyState(0x12)>=0)
        || (key==0x2d && GetKeyState(0x10)<0))
}

unsafe extern "system" fn edit_proc(
    hwnd: HWND,
    msg: u32,
    w: WPARAM,
    l: LPARAM,
) -> LRESULT {
    if let Some(window)=with_state(|s|s.window) { if chrome_key(window,msg,w) { return 0; } }
    let markdown=with_state(|s| s.panes.values().find(|p| p.edit==hwnd).is_some_and(|p|p.markdown)).unwrap_or(false);
    if markdown && (msg==0x0302 || msg==WM_CHAR && w==22 || plain_paste_key(msg,w)) {
        rich::paste_plain(hwnd);
        return 0;
    }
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
    ((9 * dpi + 95) / 96, (24 * dpi + 95) / 96)
}

unsafe fn layout_editor(hwnd: HWND, edit: HWND) {
    let mut client=Rect::default();
    if GetClientRect(hwnd,&mut client)!=0 {
        if let Some(bar)=with_state(|s|s.bar) { bar.place_close(hwnd,client.right,roll_height(hwnd).min(client.bottom)); }
    }
    if let Some((true, bar, cover)) = with_state(|s| (s.rolled, s.bar, s.scroll_cover)) {
        ShowWindow(edit, SW_HIDE);
        ShowWindow(cover, SW_HIDE);
        bar.hide();
        InvalidateRect(hwnd, null_mut(), 0);
        return;
    }
    let (edge, top) = resize_margin(hwnd);
    let mut rect = Rect::default();
    if GetClientRect(hwnd, &mut rect) != 0 {
        let bar_height = chrome::dip(hwnd, 30);
        MoveWindow(edit, edge, top, (rect.right - 2 * edge).max(1),
                   (rect.bottom - top - edge - bar_height).max(1), 1);
        if let Some((bar, count, can_undo, formats, markdown)) = with_state(|s| {
            let formats: Vec<_>=(0..s.tabs.count()).map(|i|s.tabs.id(i).is_some_and(|id|s.markdown_ids.contains(&id))).collect();
            (s.bar, s.tabs.count(), s.tabs.can_undo(),formats,s.markdown_ids.contains(&s.tabs.active_id()))
        }) {
            bar.layout(hwnd, rect.right, rect.bottom, edge, count, can_undo);
            for (position,mode) in formats.into_iter().enumerate(){bar.set_format(position,mode);}
            if markdown {rich::margins(edit,chrome::dip(edit,8));}
        }
        update_scroll_cover(edit);
        InvalidateRect(hwnd, null_mut(), 0);
    }
}

// Client-space strips own pointer capture. Native caption dragging stays disabled.
unsafe fn region_at(hwnd: HWND, x: i32, y: i32) -> Region {
    let mut rect=Rect::default();
    if GetClientRect(hwnd,&mut rect)==0 { return Region::Outside; }
    let (edge,top)=resize_margin(hwnd);
    let (mode,rolled)=with_state(|s|(s.preference.mode,s.rolled)).unwrap_or((Mode::Right,false));
    docking::hit_region(mode,rolled,(rect.right,rect.bottom),(x,y),edge,top,
        y<top && x>=rect.right-chrome::dip(hwnd,28))
}

unsafe fn pointer_region(hwnd: HWND) -> Region {
    let mut p=Point::default();
    if GetCursorPos(&mut p)==0 || ScreenToClient(hwnd,&mut p)==0 {return Region::Outside;}
    region_at(hwnd,p.x,p.y)
}

fn gesture(region: Region, kind: Gesture, moved: bool) -> Action {
    let (mode,rolled)=with_state(|s|(s.preference.mode,s.rolled)).unwrap_or((Mode::Right,false));
    docking::pointer_action(mode,rolled,region,kind,moved)
}

fn minimum(hwnd: HWND) -> (i32,i32) {
    (chrome::dip(hwnd,window_layout::MIN_WIDTH),chrome::dip(hwnd,window_layout::MIN_HEIGHT))
}

unsafe fn actual_bounds(hwnd: HWND) -> Option<Bounds> {
    if IsIconic(hwnd)!=0 {return None;}
    let mut rect=Rect::default();
    if GetWindowRect(hwnd,&mut rect)==0 {return None;}
    let b=Bounds{x:rect.left,y:rect.top,width:rect.right-rect.left,height:rect.bottom-rect.top};
    (b.width>0 && b.height>0).then_some(b)
}

fn shown_bounds(mode: Mode, expanded: Bounds, rolled: bool, strip: i32) -> Bounds {
    if !rolled { return expanded; }
    let height=strip.min(expanded.height);
    let y=if mode==Mode::Floating { expanded.y } else { expanded.y+expanded.height-height };
    Bounds {y,height,..expanded}
}

unsafe fn anchor_target(hwnd: HWND, normal: Bounds, rolled: bool) -> Option<(Bounds,Bounds)> {
    let (mode,dpi)=with_state(|s|(s.preference.mode,s.normal_dpi))?;
    let reference=if mode==Mode::Floating && rolled {shown_bounds(mode,normal,true,roll_height(hwnd))}else{normal};
    let work=work_area(Some(reference))?;
    let expanded=if mode==Mode::Floating {
        if rolled {
            // While folded, recover the visible strip rather than the hidden height.
            let strip=roll_height(hwnd).min(work.height).min(normal.height);
            let width=normal.width.min(work.width);
            Bounds{x:normal.x.clamp(work.x,work.x+work.width-width),
                y:normal.y.clamp(work.y,work.y+work.height-strip),width,..normal}
        } else {
            docking::recover_floating(FloatingPlacement{expanded:normal,dpi},work,dpi,minimum(hwnd))?.expanded
        }
    } else {
        docking::reanchor(mode,normal,work,minimum(hwnd))?
    };
    Some((expanded,shown_bounds(mode,expanded,rolled,roll_height(hwnd))))
}

// No state borrow across Windows calls. Read back actual geometry after success;
// WM_DPICHANGED may re-enter and update the expanded size while positioning.
unsafe fn apply_placement(hwnd: HWND, expanded: Bounds, shown: Bounds) -> bool {
    let Some((mode,rolled,prior_dpi,was_placing))=with_state(|s|(s.preference.mode,s.rolled,s.normal_dpi,s.placing)) else {return false;};
    if IsIconic(hwnd)!=0 {return false;}
    with_state(|s|s.placing=true);
    let ok=actual_bounds(hwnd)==Some(shown)
        || SetWindowPos(hwnd,null_mut(),shown.x,shown.y,shown.width,shown.height,SWP_NOACTIVATE|0x0004)!=0;
    with_state(|s|s.placing=was_placing);
    let actual=if ok {actual_bounds(hwnd)} else {None};
    let Some(actual)=actual else {with_state(|s|s.placement_valid=false);return false;};
    let dpi=GetDpiForWindow(hwnd).max(96);
    if dpi==prior_dpi && actual!=shown {with_state(|s|s.placement_valid=false);return false;}
    let height=if rolled {window_layout::scale_dimension(expanded.height,prior_dpi,dpi)} else {actual.height};
    let normal=Bounds{x:actual.x,y:if rolled && mode!=Mode::Floating {actual.y+actual.height-height} else {actual.y},
        width:actual.width,height};
    with_state(|s|{s.normal_bounds=normal;s.normal_dpi=dpi;s.placement_valid=true;});
    true
}
unsafe fn position_anchor(hwnd: HWND, normal: Bounds) -> bool {
    let rolled=with_state(|s|s.rolled).unwrap_or(false);
    let Some((expanded,shown))=anchor_target(hwnd,normal,rolled) else {return false;};
    apply_placement(hwnd,expanded,shown)
}
unsafe fn reanchor(hwnd: HWND) {
    if IsIconic(hwnd)==0 && !with_state(|s|s.placing).unwrap_or(true) {
        if let Some(normal)=with_state(|s|s.normal_bounds) {position_anchor(hwnd,normal);}
    }
}

unsafe fn begin_resize(hwnd: HWND, action: Action) {
    if action==Action::Ignore {return;}
    let mut p=Point::default();
    if GetCursorPos(&mut p)==0 {return;}
    // Resizes begin from a recovered rectangle; moves may cross monitors.
    if action!=Action::Move {reanchor(hwnd);}
    with_state(|s|{s.last_drag_resized=false;s.drag=Some(ResizeDrag{x:p.x,y:p.y,normal:s.normal_bounds,dpi:s.normal_dpi,action,started:false});});
    SetCapture(hwnd);
}

unsafe fn update_resize(hwnd: HWND) {
    let Some(mut drag)=with_state(|s|s.drag).flatten() else {return;};
    if GetCapture()!=hwnd {cancel_drag(hwnd);return;}
    let mut p=Point::default();
    if GetCursorPos(&mut p)==0 {return;}
    let dpi=GetDpiForWindow(hwnd).max(96);
    let thresholds=(GetSystemMetricsForDpi(68,dpi),GetSystemMetricsForDpi(69,dpi));
    if !drag.started && !docking::drag_started(drag.action,(drag.x,drag.y),(p.x,p.y),thresholds) {return;}
    drag.started=true;
    with_state(|s|s.drag=Some(drag));
    let (dx,dy)=(p.x.saturating_sub(drag.x),p.y.saturating_sub(drag.y));
    let (mode,rolled)=with_state(|s|(s.preference.mode,s.rolled)).unwrap_or((Mode::Right,false));
    let placement=FloatingPlacement{expanded:drag.normal,dpi:drag.dpi};
    let target=if mode==Mode::Floating {
        if drag.action==Action::Move { docking::move_floating(placement,dx,dy).map(|p|p.expanded) }
        else {work_area(Some(drag.normal)).and_then(|work|docking::resize_floating(placement,drag.action,dx,dy,work,minimum(hwnd))).map(|p|p.expanded)}
    } else {
        work_area(Some(drag.normal)).and_then(|work|docking::resize_docked(mode,drag.action,drag.normal,dx,dy,work,minimum(hwnd)))
    };
    if let Some(normal)=target {
        apply_placement(hwnd,normal,shown_bounds(mode,normal,rolled,roll_height(hwnd)));
    }
}
unsafe fn cancel_drag(hwnd: HWND) {
    let drag=with_state(|s|s.drag.take()).flatten();
    if GetCapture()==hwnd {ReleaseCapture();}
    if drag.is_some_and(|d|d.started) {
        with_state(|s|s.last_drag_resized=true);
        reanchor(hwnd);
        remember_window(hwnd);
    }
}

unsafe fn save_docking(value: Preference) -> std::io::Result<()> {
    let (dir,snapshot)=with_state(|s|(s.dir.clone(),s.docking_snapshot.clone()))
        .ok_or_else(||std::io::Error::other("Docking state unavailable"))?;
    let snapshot=snapshot.ok_or_else(||std::io::Error::other("Docking setting could not be read"))?;
    let fresh=snapshot.save(&dir,value)?;
    with_state(|s|{s.docking_snapshot=Some(fresh);s.preference=value;});
    Ok(())
}

const APPLY_PENDING_DOCK: u32=0x8005;
unsafe fn change_mode(hwnd: HWND, mode: Mode) {
    cancel_drag(hwnd);
    let Some((old,normal,dpi,rolled,valid,snapshot))=with_state(|s|(s.preference,s.normal_bounds,s.normal_dpi,s.rolled,s.placement_valid,s.docking_snapshot.clone())) else {return;};
    if mode==old.mode {with_state(|s|s.pending_mode=None);return;}
    if !snapshot.is_some_and(|s|matches!(s.stored(),docking::Stored::Missing|docking::Stored::Valid(_))) {
        storage_message(hwnd,"TrayPad cannot change docking because its existing setting could not be safely read or replaced.");
        return;
    }
    if IsIconic(hwnd)!=0 {
        with_state(|s|s.pending_mode=Some(mode));
        return;
    }
    with_state(|s|s.pending_mode=None);
    if !valid {storage_message(hwnd,"TrayPad could not verify the current window placement.");return;}
    let Some(visible)=actual_bounds(hwnd) else {return;};
    let next=if mode==Mode::Floating {
        old.undock(visible,normal,dpi).map(|(value,_)|value)
    } else {old.dock(mode)};
    let Some(mut next)=next else {return;};
    with_state(|s|s.preference=next);
    let moved=if mode==Mode::Floating {
        // Undock must leave the exact visible rectangle alone.
        let expanded=next.floating.unwrap().expanded;
        apply_placement(hwnd,expanded,visible)
    } else {position_anchor(hwnd,normal)};
    if moved && mode==Mode::Floating {
        if let Some(value)=with_state(|s|next.remember_floating(FloatingPlacement{expanded:s.normal_bounds,dpi:s.normal_dpi})).flatten() {next=value;}
    }
    let saved=if moved {save_docking(next)} else {Err(std::io::Error::other("Window placement failed"))};
    if let Err(err)=saved {
        with_state(|s|{s.preference=old;s.normal_bounds=normal;s.normal_dpi=dpi;});
        if !apply_placement(hwnd,normal,shown_bounds(old.mode,normal,rolled,roll_height(hwnd))) {
            with_state(|s|s.placement_valid=false);
        }
        storage_message(hwnd,&format!("TrayPad could not change docking. The previous preference is unchanged.\n\n{err}"));
    } else {
        remember_window(hwnd);
    }
    InvalidateRect(hwnd,null_mut(),0);
}
fn is_chrome_shortcut(msg: u32, key: WPARAM, ctrl: bool, left_alt: bool, right_alt: bool) -> bool {
    // AltGr produces Ctrl+Alt on many international keyboards. Reserve
    // only explicit left-Alt shortcuts; never consume right-Alt typing.
    matches!(msg, WM_KEYDOWN | WM_SYSKEYDOWN)
        && ctrl && left_alt && !right_alt
        && matches!(key, 0x52 | 0x43 | 0x25..=0x28)
}

unsafe fn chrome_key(hwnd: HWND, msg: u32, key: WPARAM) -> bool {
    if !is_chrome_shortcut(msg, key, GetKeyState(VK_CONTROL)<0, GetKeyState(VK_LMENU)<0, GetKeyState(VK_RMENU)<0) {
        return false;
    }
    match key {
        0x52 => toggle_roll(hwnd),
        0x43 => crate::accent::open(hwnd),
        0x25..=0x28 => {
            if let Some((normal, dpi, mode, false)) = with_state(|s| (s.normal_bounds,s.normal_dpi,s.preference.mode,s.rolled)) {
                let step=chrome::dip(hwnd,16);
                let target=if mode==Mode::Floating {
                    let (action,dx,dy)=match key {
                        0x25=>(Action::ResizeLeft,-step,0), 0x27=>(Action::ResizeLeft,step,0),
                        0x26=>(Action::ResizeBottom,0,step), _=>(Action::ResizeBottom,0,-step),
                    };
                    work_area(Some(normal)).and_then(|work|docking::resize_floating(FloatingPlacement{expanded:normal,dpi},action,dx,dy,work,minimum(hwnd))).map(|p|p.expanded)
                } else {
                    let requested=match key {
                        0x25=>Bounds{width:normal.width+step,..normal},
                        0x27=>Bounds{width:normal.width-step,..normal},
                        0x26=>Bounds{height:normal.height+step,..normal},
                        _=>Bounds{height:normal.height-step,..normal},
                    };
                    Some(requested)
                };
                if let Some(target)=target {
                    if position_anchor(hwnd,target) {remember_window(hwnd);}
                }
            }
        }
        _ => return false,
    }
    true
}

fn roll_height(hwnd: HWND) -> i32 {
    resize_margin(hwnd).1
}

unsafe fn toggle_roll(hwnd: HWND) {
    if IsIconic(hwnd) != 0 { return; }
    let Some((rolled, normal, edit)) = with_state(|s| (s.rolled, s.normal_bounds, s.edit)) else { return; };
    if !rolled {
        if let Err(err) = save_now() {
            storage_message(hwnd, &format!("TrayPad could not save your note. Your edits are still open.\n\n{err}"));
            return;
        }
    }
    let Some((expanded,target))=anchor_target(hwnd,normal,!rolled) else {return;};
    with_state(|s| { s.rolled = !rolled; s.scroll_until = None; });
    KillTimer(hwnd, SCROLL_TIMER);
    if !apply_placement(hwnd,expanded,target) {
        with_state(|s| { s.rolled = rolled; s.normal_bounds = normal; });
        layout_editor(hwnd, edit);
        if !rolled { ShowWindow(edit,SW_SHOWNOACTIVATE); }
        storage_message(hwnd, "TrayPad could not change the window height.");
        return;
    }
    layout_editor(hwnd, edit);
    if rolled {
        ShowWindow(edit, SW_SHOWNOACTIVATE);
        update_scroll_cover(edit);
        SetFocus(edit);
    } else { SetFocus(hwnd); }
    remember_window(hwnd);
}

unsafe fn toggle_topmost(hwnd: HWND) {
    let Some((before, dir)) = with_state(|s| (s.topmost, s.dir.clone())) else { return; };
    let z_order = |enabled| (if enabled { -1isize } else { -2isize }) as HWND;
    if SetWindowPos(hwnd, z_order(!before), 0, 0, 0, 0, SWP_NOACTIVATE | 0x0001 | 0x0002) == 0 {
        storage_message(hwnd, "TrayPad could not change Always On Top.");
        return;
    }
    if let Err(err) = core::save_topmost(&dir, !before) {
        if SetWindowPos(hwnd, z_order(before), 0, 0, 0, 0, SWP_NOACTIVATE | 0x0001 | 0x0002)==0 {
            let actual=GetWindowLongPtrW(hwnd,-20) as u32 & WS_EX_TOPMOST !=0;
            with_state(|s|s.topmost=actual);
        }
        storage_message(hwnd, &format!("TrayPad could not save Always On Top.\n\n{err}"));
        return;
    }
    with_state(|s| s.topmost = !before);
}

unsafe fn remember_window(hwnd: HWND) {
    // Store only verified expanded geometry; never minimized or rolled sizes.
    let Some((dir,bounds,dpi,pref,valid,placing))=with_state(|s|(s.dir.clone(),s.normal_bounds,s.normal_dpi,s.preference,s.placement_valid,s.placing)) else {return;};
    if !valid || placing || IsIconic(hwnd)!=0 {return;}
    if pref.mode==Mode::Floating {
        if let Some(next)=pref.remember_floating(FloatingPlacement{expanded:bounds,dpi}) {
            if next!=pref {
                if let Err(err)=save_docking(next) {
                    storage_message(hwnd,&format!("TrayPad could not save the floating position. It is changed for this session only.\n\n{err}"));
                    return;
                }
            }
        }
    }
    let _=window_layout::save_with_dpi(&dir,bounds,dpi);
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
            if !register_tray(hwnd, icon) { show_editor(hwnd); } else {reanchor(hwnd);}
        }
        return 0;
    }
    match msg {
        tray::SHOW => { show_editor(hwnd); 0 }
        tray::CALLBACK => {
            let (topmost,mode,pending)=with_state(|s|(s.topmost,s.preference.mode,s.pending_mode)).unwrap_or((false,Mode::Right,None));
            tray::event(hwnd, w, l, topmost, mode, pending, || {
                if IsWindowVisible(hwnd) == 0 || IsIconic(hwnd) != 0 { show_editor(hwnd); }
                else { hide_editor(hwnd); }
            });
            0
        }
        tray::TOGGLE_TOPMOST => { toggle_topmost(hwnd); 0 }
        tray::SELECT_DOCK => {if let Some(mode)=tray::dock_choice(w) {change_mode(hwnd,mode);} 0}
        APPLY_PENDING_DOCK => {
            if IsIconic(hwnd)==0 {
                if let Some(mode)=with_state(|s|s.pending_mode).flatten() {change_mode(hwnd,mode);}
            }
            0
        }
        WM_LBUTTONDOWN => {
            with_state(|s|s.last_drag_resized=false);
            begin_resize(hwnd,gesture(region_at(hwnd,l as i16 as i32,(l>>16) as i16 as i32),Gesture::Drag,false));
            0
        }
        WM_LBUTTONDBLCLK => {
            let moved=with_state(|s|s.last_drag_resized || s.drag.is_some_and(|d|d.started)).unwrap_or(false);
            cancel_drag(hwnd);
            if gesture(region_at(hwnd,l as i16 as i32,(l>>16) as i16 as i32),Gesture::DoubleClick,moved)==Action::ToggleRoll {toggle_roll(hwnd);}
            with_state(|s|s.last_drag_resized=false);
            0
        }
        WM_MOUSEMOVE => {update_resize(hwnd);0}
        WM_LBUTTONUP | WM_CAPTURECHANGED | WM_CANCELMODE => {cancel_drag(hwnd);0}
        WM_RBUTTONUP => {
            if gesture(region_at(hwnd,l as i16 as i32,(l>>16) as i16 as i32),Gesture::ContextClick,false)==Action::OpenAccent {crate::accent::open(hwnd);}
            0
        }
        WM_SETCURSOR => {
            let region=pointer_region(hwnd);
            let id=match gesture(region,Gesture::Drag,false) {
                Action::Move=>32646, Action::ResizeTop|Action::ResizeBottom=>32645,
                Action::ResizeLeft|Action::ResizeRight|Action::ResizeCenteredLeft|Action::ResizeCenteredRight=>32644,
                _=>32512,
            };
            if region!=Region::Body && region!=Region::Outside {
                SetCursor(LoadCursorW(null_mut(),id as *const u16)); return 1;
            }
            DefWindowProcW(hwnd,msg,w,l)
        }
        WM_SETTINGCHANGE | WM_DISPLAYCHANGE => {crate::accent::cancel_for(hwnd);cancel_drag(hwnd);reanchor(hwnd);0}
        WM_SYSCOMMAND if matches!(w&0xfff0,0xf000|0xf030) || (w&0xfff0==0xf010 && with_state(|s|s.preference.mode!=Mode::Floating).unwrap_or(true)) => 0,
        WM_KEYDOWN | WM_SYSKEYDOWN if chrome_key(hwnd,msg,w) => 0,
        WM_NCCALCSIZE => 0, // Give the full window to the black client.
        WM_NCHITTEST => HTCLIENT,
        // No system-drawn frame; only TrayPad owns the two sizing edges.
        WM_NCPAINT => 0,
        WM_NCACTIVATE => DefWindowProcW(hwnd, msg, w, -1),
        WM_GETMINMAXINFO => {
            let bounds = &mut *(l as *mut MinMaxInfo);
            bounds.min_track.x = window_layout::MIN_WIDTH;
            bounds.min_track.y = if with_state(|s| s.rolled).unwrap_or(false) { roll_height(hwnd) } else { window_layout::MIN_HEIGHT };
            0
        }
        WM_WINDOWPOSCHANGED => {
            let result=DefWindowProcW(hwnd,msg,w,l);
            if IsIconic(hwnd)!=0 {with_state(|s|s.was_iconic=true);}
            else if let Some((mode,placing,rolled,pending,normal,was_iconic))=with_state(|s|(s.preference.mode,s.placing,s.rolled,s.pending_mode,s.normal_bounds,s.was_iconic)) {
                if !placing {
                    if mode!=Mode::Floating || was_iconic {with_state(|s|s.was_iconic=false);reanchor(hwnd);}
                    else if let Some(actual)=actual_bounds(hwnd) {
                        let dpi=GetDpiForWindow(hwnd).max(96);
                        with_state(|s|{s.normal_bounds=Bounds{height:if rolled {normal.height.max(actual.height)}else{actual.height},..actual};s.normal_dpi=dpi;s.placement_valid=true;});
                    }
                    if pending.is_some(){PostMessageW(hwnd,APPLY_PENDING_DOCK,0,0);}
                }
            }
            result
        }
        WM_SIZE if w != SIZE_MINIMIZED => {
            if let Some(edit) = with_state(|s| s.edit) {
                layout_editor(hwnd, edit);
            }
            0
        }
        WM_DPICHANGED => {
            crate::accent::cancel_for(hwnd);
            let new_dpi=(w as u32 & 0xffff).max(96);
            if let Some((mode,rolled,normal,old_dpi))=with_state(|s|(s.preference.mode,s.rolled,s.normal_bounds,s.normal_dpi)) {
                if IsIconic(hwnd)==0 {
                    if mode==Mode::Floating && l!=0 {
                        let rect=&*(l as *const Rect);
                        let suggested=Bounds{x:rect.left,y:rect.top,width:rect.right-rect.left,height:rect.bottom-rect.top};
                        let expanded=Bounds{height:if rolled {window_layout::scale_dimension(normal.height,old_dpi,new_dpi)}else{suggested.height},..suggested};
                        with_state(|s|s.normal_dpi=new_dpi);
                        if apply_placement(hwnd,expanded,suggested) {
                            let mut cursor=Point::default();
                            if GetCursorPos(&mut cursor)!=0 {
                                with_state(|s|if let Some(drag)=s.drag.as_mut() {
                                    drag.x=cursor.x;drag.y=cursor.y;drag.normal=s.normal_bounds;drag.dpi=s.normal_dpi;
                                });
                            }
                        } else {with_state(|s|{s.normal_dpi=old_dpi;s.placement_valid=false;});}
                    } else {
                        let active=with_state(|s|s.drag.take()).flatten();
                        if active.is_some_and(|d|d.started){with_state(|s|s.last_drag_resized=true);}
                        if GetCapture()==hwnd {ReleaseCapture();}
                        let physical=Bounds{width:window_layout::scale_dimension(normal.width,old_dpi,new_dpi),
                            height:window_layout::scale_dimension(normal.height,old_dpi,new_dpi),..normal};
                        with_state(|s|s.normal_dpi=new_dpi);
                        if !position_anchor(hwnd,physical) {with_state(|s|{s.normal_dpi=old_dpi;s.placement_valid=false;});}
                    }
                }
            }
            if let Some((edit,px))=with_state(|s|(s.edit,s.font_px)){layout_editor(hwnd,edit);apply_font(px);}
            0
        }
        WM_PAINT => {
            let mut paint: PaintStruct = std::mem::zeroed();
            let dc = BeginPaint(hwnd, &mut paint);
            let (edge, top) = resize_margin(hwnd);
            let mut client = Rect::default();
            if !dc.is_null() && GetClientRect(hwnd, &mut client) != 0 {
                let accent=with_state(|s|s.accent).unwrap_or(chrome::RED);
                chrome::fill(dc,&Rect {left:0,top:0,right:client.right,bottom:top.min(client.bottom)},accent);
                if !with_state(|s|s.rolled).unwrap_or(false) {
                    let mode=with_state(|s|s.preference.mode).unwrap_or(Mode::Right);
                    if matches!(mode,Mode::Right|Mode::Center|Mode::Floating) {
                        chrome::fill(dc,&Rect{left:0,top,right:edge,bottom:client.bottom},accent);
                    }
                    if matches!(mode,Mode::Left|Mode::Center|Mode::Floating) {
                        chrome::fill(dc,&Rect{left:(client.right-edge).max(0),top,right:client.right,bottom:client.bottom},accent);
                    }
                    if mode==Mode::Floating {
                        chrome::fill(dc,&Rect{left:0,top:(client.bottom-edge).max(0),right:client.right,bottom:client.bottom},accent);
                    }
                }
            }
            EndPaint(hwnd, &paint);
            0
        }
        WM_DRAWITEM => {
            if let Some(draw) = (l as *const DrawItemStruct).as_ref() {
                if let Some(active) = with_state(|s| {
                    s.bar.owns(draw.control_id as usize, draw.window, s.tabs.count()).then(|| {
                        let position=(draw.control_id as usize).saturating_sub(chrome::FIRST_TAB);
                        (s.tabs.active_position(),s.tabs.id(position).is_some_and(|id|s.markdown_ids.contains(&id)),s.accent)
                    })
                }).flatten() {
                    chrome::paint_button(draw, active.0, active.1,active.2);
                    return 1;
                }
            }
            0
        }
        WM_SETFOCUS => {
            if let Some((edit, false)) = with_state(|s| (s.edit, s.rolled)) {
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
            } else if l != 0 && matches!(code, 0 | 5 | chrome::CLOSE_TAB | chrome::FORMAT_TAB) {
                let id = w & 0xFFFF;
                if code==0 && id==chrome::HIDE_WINDOW && with_state(|s|s.bar.close==l as HWND).unwrap_or(false) {hide_editor(hwnd);return 0;}
                if let Some(action) = with_state(|s| {
                    if !s.bar.owns(id, l as HWND, s.tabs.count()) { return None; }
                    tab_button_action(code,id)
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
                if let Some((edit,px,true))=with_state(|s|(s.edit,s.font_px,s.markdown_ids.contains(&s.tabs.active_id()))) {
                    // No modal errors for a transient style failure; text and autosave
                    // remain available. The next edit retries styling.
                    let _=rich::restyle(edit,chrome::dip(edit,px));
                }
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
            crate::accent::cancel_for(hwnd);
            cancel_drag(hwnd);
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
        // Set per-monitor v2 before any HWND or monitor-coordinate query.
        if SetProcessDpiAwarenessContext(-4isize as *mut _)==0 {
            SetThreadDpiAwarenessContext(-4isize as *mut _);
        }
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
            style: CS_DBLCLKS,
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
        let saved=window_layout::load_with_dpi(&dir);
        let docking_snapshot=Snapshot::read(&dir).ok();
        let preference=docking_snapshot.as_ref().map(Snapshot::effective).unwrap_or_default();
        let floating=if preference.mode==Mode::Floating {preference.floating} else {None};
        let remembered=floating.map(|f|f.expanded).or_else(||saved.map(|v|v.0));
        let start=work_area(remembered).and_then(|work| {
            if let Some(value)=floating {
                docking::recover_floating(value,work,value.dpi,(window_layout::MIN_WIDTH,window_layout::MIN_HEIGHT)).map(|p|p.expanded)
            } else if preference.mode==Mode::Right {
                Some(window_layout::fit(remembered,work))
            } else {
                let (width,height)=remembered.map(|b|(b.width,b.height)).unwrap_or((760,540));
                docking::dock_bounds(preference.mode,width,height,work,(window_layout::MIN_WIDTH,window_layout::MIN_HEIGHT))
            }
        }).unwrap_or(Bounds{x:40,y:40,width:760,height:540});
        let topmost = core::load_topmost(&dir);
        let hwnd = CreateWindowExW(
            WS_EX_APPWINDOW | if topmost { WS_EX_TOPMOST } else { 0 },
            class_name.as_ptr(),
            title.as_ptr(),
            // Give Explorer native minimize/restore without a caption or buttons.
            WS_POPUP | WS_SYSMENU | WS_MINIMIZEBOX | 0x0200_0000,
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
        let mut markdown_ids: BTreeSet<_>=(0..tabs.count()).filter_map(|i|tabs.id(i)).filter(|id|core::load_markdown(&dir,*id)).collect();
        let pane = match create_stored_pane(hwnd, text, markdown_ids.contains(&tabs.active_id()), font_px) {
            Ok(pane) => pane,
            Err(err) => {
                storage_message(hwnd, &format!("{err} Your notes are unchanged."));
                return;
            }
        };
        let edit = pane.edit;
        if !pane.markdown {markdown_ids.remove(&tabs.active_id());}
        let panes = BTreeMap::from([(tabs.active_id(), pane)]);
        STATE.with(|cell| {
            *cell.borrow_mut() = Some(State {
                window: hwnd, edit, panes, tabs, markdown_ids, bar, scroll_cover, scroll_until: None,
                font: null_mut(), black_brush, font_px, dir:dir.clone(), tray_icon: app_icon,
                tray_ready: false, taskbar_created, normal_bounds: start, normal_dpi: GetDpiForWindow(hwnd).max(96), preference, docking_snapshot, pending_mode:None, rolled: false, topmost, drag:None, last_drag_resized:false, placing:false, placement_valid:false, was_iconic:false, accent:crate::accent::load(&dir),
            });
        });
        // Legacy v1 was produced by the DPI-unaware editor in 96-DPI
        // coordinates. Preserve its logical size; v2 records actual DPI.
        let (remembered,saved_dpi)=floating.map(|f|(f.expanded,Some(f.dpi))).or(saved).unwrap_or((Bounds{width:760,height:540,..start},None));
        let dpi=GetDpiForWindow(hwnd).max(96);
        let physical=Bounds{width:window_layout::scale_dimension(remembered.width,saved_dpi.unwrap_or(96),dpi),
            height:window_layout::scale_dimension(remembered.height,saved_dpi.unwrap_or(96),dpi),..start};
        position_anchor(hwnd,physical);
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
            if crate::accent::pretranslate(&msg) {continue;}
            if with_state(|s|msg.hwnd==s.window || msg.hwnd==s.edit).unwrap_or(false) {
                if let Some(window)=with_state(|s|s.window) {
                    if chrome_key(window,msg.message,msg.w_param) {continue;}
                }
            }
            // Do not translate Ctrl+0 into an editor character.
            let edit_paste=with_state(|s| msg.hwnd==s.edit && s.markdown_ids.contains(&s.tabs.active_id())).unwrap_or(false)
                && plain_paste_key(msg.message,msg.w_param);
            if !(reset_zoom_key(msg.message, msg.w_param) || tab_key(msg.message, msg.w_param) || edit_paste)
                || !with_state(|s| msg.hwnd == s.edit).unwrap_or(false)
            {
                TranslateMessage(&msg);
            }
            DispatchMessageW(&msg);
        }
    }
}


#[cfg(test)]
mod policy_tests {
    use super::*;

    #[test]
    fn hide_never_selects_exit_and_refuses_unsaved_edits() {
        assert_eq!(hide_destination(Ok(()), true).unwrap(), SW_HIDE);
        assert_eq!(hide_destination(Ok(()), false).unwrap(), SW_MINIMIZE);
        for tray_ready in [true, false] {
            let denied = std::io::Error::new(std::io::ErrorKind::PermissionDenied, "locked fixture");
            assert_eq!(hide_destination(Err(denied), tray_ready).unwrap_err().kind(), std::io::ErrorKind::PermissionDenied);
        }
    }

    #[test]
    fn native_button_double_click_is_repeatable_only_for_add_and_undo() {
        for code in [0,5] {
            assert_eq!(tab_button_action(code,chrome::ADD_TAB),Some(TabAction::Add));
            assert_eq!(tab_button_action(code,chrome::UNDO_TAB),Some(TabAction::Undo));
        }
        assert_eq!(tab_button_action(0,chrome::FIRST_TAB),Some(TabAction::Select(0)));
        assert_eq!(tab_button_action(5,chrome::FIRST_TAB),None);
        assert_eq!(tab_button_action(chrome::FORMAT_TAB,chrome::FIRST_TAB),Some(TabAction::Format(0)));
        assert_eq!(tab_button_action(chrome::CLOSE_TAB,chrome::FIRST_TAB),Some(TabAction::Close(0)));
        assert_eq!(tab_button_action(5,chrome::HIDE_WINDOW),None);
        assert_eq!(tab_button_action(chrome::FORMAT_TAB,chrome::ADD_TAB),None);
        assert_eq!(tab_button_action(chrome::CLOSE_TAB,chrome::UNDO_TAB),None);
    }

    #[test]
    fn altgr_does_not_activate_chrome_shortcuts() {
        for key in [0x52, 0x43, 0x25, 0x26, 0x27, 0x28] {
            assert!(is_chrome_shortcut(WM_SYSKEYDOWN, key, true, true, false));
            assert!(!is_chrome_shortcut(WM_SYSKEYDOWN, key, true, false, true));
            assert!(!is_chrome_shortcut(WM_SYSKEYDOWN, key, true, true, true));
            assert!(!is_chrome_shortcut(WM_KEYDOWN, key, true, false, false));
            assert!(!is_chrome_shortcut(WM_CHAR, key, true, true, false));
        }
        assert!(!is_chrome_shortcut(WM_SYSKEYDOWN, 0x45, true, true, false));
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
            let blank=create_pane(hwnd,String::new(),true,core::DEFAULT_FONT_PX).unwrap();
            assert_eq!(rich::text(blank.edit,true).unwrap(),"");
            assert_ne!(GetWindowLongPtrW(blank.edit,-16) as u32 & ES_NOOLEDRAGDROP,0);
            destroy_pane(blank);
            // Larger than the style parser's budget, but never truncated by the
            // native editor. The preview omits costly styling, not source bytes.
            let large = "# Big note\n".to_owned() + &("x".repeat(96)+"\n").repeat(5500);
            let large_plain=create_pane(hwnd,large.clone(),false,core::DEFAULT_FONT_PX).unwrap();
            assert!(large_plain.saved.replace("\r\n","\n")==large);
            destroy_pane(large_plain);
            let large_md=create_pane(hwnd,large.clone(),true,core::DEFAULT_FONT_PX).unwrap();
            // This standalone pane has not joined STATE; restore its native proc for direct reads.
            SetWindowLongPtrW(large_md.edit,GWLP_WNDPROC,large_md.old_proc);
            assert!(rich::text(large_md.edit,false).unwrap().replace('\r',"\n")==large);
            let end=rich::text(large_md.edit,false).unwrap().encode_utf16().count();
            SendMessageW(large_md.edit,EM_SETSEL,end,end as LPARAM);
            SendMessageW(large_md.edit,0xc2,1,wide("z").as_ptr() as LPARAM);
            assert!(rich::text(large_md.edit,false).unwrap().ends_with('z'));
            destroy_pane(large_md);
            let bar = chrome::Bar::create(hwnd, instance).unwrap();
            let scroll_cover = CreateWindowExW(0, wide("STATIC").as_ptr(), null_mut(),
                WS_CHILD, 0, 0, 1, 1, hwnd, null_mut(), instance, null_mut());
            assert!(!scroll_cover.is_null());
            core::save_tab(&dir, 0, "legacy text").unwrap();
            let first = create_pane(hwnd, core::load_tab(&dir, 0).unwrap(),false,core::DEFAULT_FONT_PX).unwrap();
            let edit = first.edit;
            let panes = BTreeMap::from([(0, first)]);
            STATE.with(|cell| {
                *cell.borrow_mut() = Some(State {
                    window: hwnd, edit, panes, tabs: core::Tabs::default(),markdown_ids:BTreeSet::new(), bar,
                    scroll_cover, scroll_until: None, font: null_mut(), black_brush,
                    font_px: core::DEFAULT_FONT_PX, dir: dir.clone(), tray_icon: null_mut(),
                    tray_ready: false, taskbar_created: 0,
                    normal_bounds: Bounds { x: 0, y: 0, width: 400, height: 300 },
                    normal_dpi:96, preference:Preference::default(), docking_snapshot:Snapshot::read(&dir).ok(), pending_mode:None, rolled: false, topmost: false, drag:None, last_drag_resized:false, placing:false, placement_valid:true, was_iconic:false, accent:chrome::RED,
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

            // Deliver the exact window command from the tray menu and check the
            // actual Win32 topmost bit, persistent preference, and reversal.
            SendMessageW(hwnd, tray::TOGGLE_TOPMOST, 0, 0);
            assert_ne!(GetWindowLongPtrW(hwnd,-20) as u32 & WS_EX_TOPMOST,0);
            assert!(core::load_topmost(&dir));
            SendMessageW(hwnd, tray::TOGGLE_TOPMOST, 0, 0);
            assert_eq!(GetWindowLongPtrW(hwnd,-20) as u32 & WS_EX_TOPMOST,0);
            assert!(!core::load_topmost(&dir));

            // Use the client-strip double-click route, not a simulated bool.
            let mut before=Rect::default();
            assert_ne!(GetWindowRect(hwnd,&mut before),0);
            SendMessageW(hwnd, WM_LBUTTONDBLCLK, 0, 12|(12<<16));
            let mut folded=Rect::default();
            assert_ne!(GetWindowRect(hwnd,&mut folded),0);
            assert!(with_state(|s|s.rolled).unwrap());
            assert_eq!(folded.right-folded.left,before.right-before.left);
            assert_eq!(folded.bottom-folded.top,roll_height(hwnd));
            assert_eq!(GetWindowLongPtrW(bar.add,-16) as u32 & WS_VISIBLE,0);
            assert_eq!(GetWindowLongPtrW(with_state(|s|s.edit).unwrap(),-16) as u32 & WS_VISIBLE,0);
            assert_eq!(window_layout::load(&dir).unwrap().height,before.bottom-before.top);
            SendMessageW(hwnd, WM_LBUTTONDBLCLK, 0, 12|(12<<16));
            let mut unfolded=Rect::default();
            assert_ne!(GetWindowRect(hwnd,&mut unfolded),0);
            assert!(!with_state(|s|s.rolled).unwrap());
            assert_eq!((unfolded.right-unfolded.left,unfolded.bottom-unfolded.top),(before.right-before.left,before.bottom-before.top));
            assert_ne!(GetWindowLongPtrW(bar.add,-16) as u32 & WS_VISIBLE,0);
            assert_ne!(GetWindowLongPtrW(with_state(|s|s.edit).unwrap(),-16) as u32 & WS_VISIBLE,0);

            // A realistic UTF-8 source born as an LF file, with supplemental Unicode,
            // is reopened through the existing close/undo path. Toggling does not
            // rewrite it; the actual RichEdit style and undo behavior are inspected.
            SendMessageW(bar.tabs[1], WM_MBUTTONDOWN,0,inside);
            SendMessageW(bar.tabs[1], WM_MBUTTONUP,0,inside);
            let note="# Heading\n- **bold** \u{1f600}\n*italic*";
            core::save_tab(&dir,1,note).unwrap();
            SendMessageW(bar.undo,0x00f5,0,0);
            let plain=with_state(|s|s.edit).unwrap();
            let original_bytes=std::fs::read(dir.join("note-2.txt")).unwrap();
            // Direct entry first protects the runner from modal errors if the native
            // formatter cannot initialize. Then exercise the actual double-click route.
            toggle_format(hwnd).unwrap();
            let rich_edit=with_state(|s|s.edit).unwrap();
            assert_ne!(plain,rich_edit);
            assert!(core::load_markdown(&dir,1));
            assert_eq!(rich::text(rich_edit,false).unwrap().replace('\r',"\n"),note);
            assert_eq!(rich::selected_effects(rich_edit,0,9).0 & 1,1,"heading must actually be bold");
            assert_eq!(rich::selected_effects(rich_edit,12,18).0 & 1,1,"Markdown strong span must actually be bold");
            let source=rich::text(rich_edit,false).unwrap();
            let end=source.encode_utf16().count();
            SendMessageW(rich_edit,EM_SETSEL,end,end as LPARAM);
            SendMessageW(rich_edit,0xc2,1,wide(" typed").as_ptr() as LPARAM);
            rich::restyle(rich_edit,core::DEFAULT_FONT_PX).unwrap();
            assert_eq!(rich::text(rich_edit,false).unwrap(),format!("{source} typed"));
            assert_ne!(SendMessageW(rich_edit,0xc6,0,0),0,"formatting cannot consume or erase real undo");
            SendMessageW(rich_edit,0x304,0,0);
            assert_eq!(rich::text(rich_edit,false).unwrap(),source);
            SendMessageW(bar.tabs[1],WM_LBUTTONDBLCLK,0,inside);
            assert!(!core::load_markdown(&dir,1));
            assert_eq!(std::fs::read(dir.join("note-2.txt")).unwrap(),original_bytes);
            SendMessageW(bar.tabs[1],WM_LBUTTONDBLCLK,0,inside);
            assert!(core::load_markdown(&dir,1));
            SendMessageW(bar.tabs[1],WM_MBUTTONDOWN,0,inside);
            SendMessageW(bar.tabs[1],WM_MBUTTONUP,0,inside);
            assert!(core::load_markdown(&dir,1));
            SendMessageW(bar.undo,0x00f5,0,0);
            assert!(with_state(|s|s.panes.get(&1).unwrap().markdown).unwrap());
            assert_eq!(rich::text(with_state(|s|s.edit).unwrap(),false).unwrap(),source);
            assert_eq!(std::fs::read(dir.join("note-2.txt")).unwrap(),original_bytes);

            // No notification icon was registered by this fixture. A locked
            // active note must stay recoverable; after releasing the lock,
            // the actual X command saves and minimizes without exiting.
            use std::os::windows::fs::OpenOptionsExt;
            let active = with_state(|s| s.edit).unwrap();
            let file = dir.join("note-2.txt");
            let lock = std::fs::OpenOptions::new().read(true).share_mode(1).open(&file).unwrap();
            assert_ne!(SetWindowTextW(active, wide("save refusal fixture").as_ptr()), 0);
            assert!(hide_destination(save_now(), false).is_err());
            assert_eq!(std::fs::read(&file).unwrap(), original_bytes);
            assert_eq!(editor_text(active).unwrap(), "save refusal fixture");
            drop(lock);
            SendMessageW(bar.close, 0x00f5, 0, 0);
            assert_ne!(IsIconic(hwnd), 0, "without tray registration, X must minimize");
            assert_eq!(core::load_tab(&dir,1).unwrap(), "save refusal fixture");
            assert!(with_state(|s| !s.tray_ready).unwrap());

            DestroyWindow(hwnd);
            STATE.with(|cell| { cell.borrow_mut().take(); });
            DeleteObject(black_brush);
            let _ = std::fs::remove_file(dir.join("notes.txt"));
            let _ = std::fs::remove_file(dir.join("note-2.txt"));
            let _ = std::fs::remove_file(dir.join("tabs.txt"));
            let _ = std::fs::remove_file(dir.join("format-2.txt"));
            let _ = std::fs::remove_file(dir.join("topmost.txt"));
            let _ = std::fs::remove_file(dir.join("window.txt"));
            let _ = std::fs::remove_dir(dir);
        }
    }
}

pub(crate) fn accent_read() -> Option<u32> {with_state(|s|s.accent)}
pub(crate) fn accent_preview(hwnd: HWND, color:u32) {
    if let Some(bar)=with_state(|s|{s.accent=color;s.bar}) {
        unsafe {InvalidateRect(hwnd,null_mut(),1);for button in bar.tabs.into_iter().chain([bar.close]){InvalidateRect(button,null_mut(),0);}}
    }
}
pub(crate) fn accent_commit(color:u32)->std::io::Result<()> {
    let dir=with_state(|s|s.dir.clone()).ok_or_else(||std::io::Error::other("TrayPad is closing."))?;
    crate::accent::save(&dir,color)
}
