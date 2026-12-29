//! Explorer notification icon and single-instance activation.
use std::{ffi::c_void, ptr::null_mut};
use crate::win32::*;
use crate::window_layout::docking::Mode;

pub const CALLBACK: u32 = 0x8001;
pub const SHOW: u32 = 0x8002;
const ICON_ID: usize = 1;
const NIM_ADD: u32 = 0;
const NIM_DELETE: u32 = 2;
const NIM_SETFOCUS: u32 = 3;
const WM_LBUTTONUP: isize = 0x0202;
const WM_RBUTTONUP: isize = 0x0205;
const WM_CONTEXTMENU: isize = 0x007B;
const NIN_SELECT: isize = 0x0400;
const NIN_KEYSELECT: isize = 0x0401;

#[repr(C)]
struct NotifyIconData {
    size: u32,
    window: HWND,
    id: u32,
    flags: u32,
    callback: u32,
    icon: *mut c_void,
    tip: [u16; 128],
    state: u32,
    state_mask: u32,
    info: [u16; 256],
    version_or_timeout: u32,
    info_title: [u16; 64],
    info_flags: u32,
    guid: [u8; 16],
    balloon_icon: *mut c_void,
}

#[link(name = "shell32")]
extern "system" {
    fn Shell_NotifyIconW(operation: u32, data: *mut NotifyIconData) -> BOOL;
}

fn data(window: HWND) -> NotifyIconData {
    // All fields have a valid zero representation, including opaque pointers.
    let mut data: NotifyIconData = unsafe { std::mem::zeroed() };
    data.size = std::mem::size_of::<NotifyIconData>() as u32;
    data.window = window;
    data.id = ICON_ID as u32;
    data
}

pub unsafe fn add(window: HWND, icon: *mut c_void) -> bool {
    let mut data = data(window);
    data.flags = 1 | 2 | 4; // NIF_MESSAGE | NIF_ICON | NIF_TIP
    data.callback = CALLBACK;
    data.icon = icon;
    let tip = wide("TrayPad");
    data.tip[..tip.len()].copy_from_slice(&tip);
    Shell_NotifyIconW(NIM_ADD, &mut data) != 0
}

pub unsafe fn remove(window: HWND) {
    Shell_NotifyIconW(NIM_DELETE, &mut data(window));
}

pub const TOGGLE_TOPMOST: u32 = 0x8003;
pub const SELECT_DOCK: u32 = 0x8004;
pub fn dock_choice(id: usize) -> Option<Mode> {
    match id {
        3 => Some(Mode::Floating),
        4 => Some(Mode::Left),
        5 => Some(Mode::Center),
        6 => Some(Mode::Right),
        _ => None,
    }
}

pub unsafe fn event(window: HWND, id: WPARAM, event: LPARAM, topmost: bool, mode: Mode, pending: Option<Mode>, toggle: impl FnOnce()) {
    if id != ICON_ID { return; }
    match event {
        WM_LBUTTONUP | NIN_SELECT | NIN_KEYSELECT => toggle(),
        WM_RBUTTONUP | WM_CONTEXTMENU => {
            let mut at = Point::default();
            if GetCursorPos(&mut at) == 0 { return; }
            let menu = CreatePopupMenu();
            if menu.is_null() { return; }
            let pin = wide("Always On Top");
            let exit = wide("Exit TrayPad");
            let dock = CreatePopupMenu();
            if dock.is_null() { DestroyMenu(menu); return; }
            let mut dock_ok = true;
            for (id, label, alignment) in [(4, "Left", Mode::Left), (5, "Center", Mode::Center), (6, "Right", Mode::Right)] {
                dock_ok &= AppendMenuW(dock, if mode == alignment { 8 } else { 0 }, id, wide(label).as_ptr()) != 0;
            }
            let undock_ok=AppendMenuW(menu,if mode==Mode::Floating && pending.is_none() {1}else{0},3,wide("Undock").as_ptr())!=0;
            let transferred = dock_ok && undock_ok && AppendMenuW(menu, 0x10, dock as usize, wide("Dock").as_ptr()) != 0;
            if !transferred { DestroyMenu(dock); DestroyMenu(menu); return; }
            let pending_ok=pending.is_none_or(|m| {
                let text=match m {Mode::Left=>"Left (on restore)",Mode::Center=>"Center (on restore)",Mode::Right=>"Right (on restore)",Mode::Floating=>"Undock (on restore)"};
                AppendMenuW(menu,1,0,wide(text).as_ptr())!=0
            });
            if pending_ok && AppendMenuW(menu, if topmost { 8 } else { 0 }, 2, pin.as_ptr()) != 0
                && AppendMenuW(menu, 0x800, 0, null_mut()) != 0
                && AppendMenuW(menu, 0, 1, exit.as_ptr()) != 0 {
                SetForegroundWindow(window);
                let chosen = TrackPopupMenu(menu, 0x0102, at.x, at.y, 0, window, null_mut());
                PostMessageW(window, 0, 0, 0);
                if chosen == 1 { PostMessageW(window, WM_CLOSE, 0, 0); }
                else {
                    if chosen == 2 { PostMessageW(window, TOGGLE_TOPMOST, 0, 0); }
                    else if dock_choice(chosen as usize).is_some() { PostMessageW(window, SELECT_DOCK, chosen as usize, 0); }
                    Shell_NotifyIconW(NIM_SETFOCUS, &mut data(window));
                }
            }
            DestroyMenu(menu);
        }
        _ => {}
    }
}

pub struct Instance(*mut c_void);
impl Drop for Instance {
    fn drop(&mut self) { unsafe { CloseHandle(self.0); } }
}

impl Instance {
    pub unsafe fn acquire(window_class: &[u16], open: bool) -> std::io::Result<Option<Self>> {
        let name = wide("Local\\SeanShaffer88.TrayPad.SingleInstance");
        let handle = CreateMutexW(null_mut(), 0, name.as_ptr());
        let error = std::io::Error::last_os_error();
        if handle.is_null() { return Err(error); }
        let instance = Self(handle);
        if error.raw_os_error() != Some(183) { return Ok(Some(instance)); }
        if open {
            for _ in 0..20 {
                let window = FindWindowW(window_class.as_ptr(), std::ptr::null());
                if !window.is_null() {
                    let mut pid = 0;
                    GetWindowThreadProcessId(window, &mut pid);
                    if pid != 0 { AllowSetForegroundWindow(pid); }
                    PostMessageW(window, SHOW, 0, 0);
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(50));
            }
        }
        Ok(None)
    }
}
