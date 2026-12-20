//! Hand-rolled Win32 FFI, in the TrayVault style: no crates, only the
//! calls TrayPad needs.

#![allow(non_snake_case, dead_code, clippy::upper_case_acronyms)]

use std::ffi::c_void;

pub type HWND = *mut c_void;
pub type HINSTANCE = *mut c_void;
pub type HBRUSH = *mut c_void;
pub type HDC = *mut c_void;
pub type HFONT = *mut c_void;
pub type HCURSOR = *mut c_void;
pub type WPARAM = usize;
pub type LPARAM = isize;
pub type LRESULT = isize;
pub type BOOL = i32;

pub type WndProc =
    unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT;

#[repr(C)]
#[derive(Default)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

#[repr(C)]
#[derive(Default)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

#[repr(C)]
pub struct Msg {
    pub hwnd: HWND,
    pub message: u32,
    pub w_param: WPARAM,
    pub l_param: LPARAM,
    pub time: u32,
    pub pt: Point,
    pub l_private: u32,
}

#[repr(C)]
pub struct WndClassW {
    pub style: u32,
    pub wnd_proc: Option<WndProc>,
    pub cls_extra: i32,
    pub wnd_extra: i32,
    pub instance: HINSTANCE,
    pub icon: *mut c_void,
    pub cursor: HCURSOR,
    pub background: HBRUSH,
    pub menu_name: *const u16,
    pub class_name: *const u16,
}

pub type HICON = *mut c_void;

#[repr(C)]
pub struct WndClassExW {
    pub cb_size: u32,
    pub style: u32,
    pub wnd_proc: Option<WndProc>,
    pub cls_extra: i32,
    pub wnd_extra: i32,
    pub instance: HINSTANCE,
    pub icon: HICON,
    pub cursor: HCURSOR,
    pub background: HBRUSH,
    pub menu_name: *const u16,
    pub class_name: *const u16,
    pub icon_sm: HICON,
}

pub const WS_OVERLAPPEDWINDOW: u32 = 0x00CF_0000;
pub const WS_CHILD: u32 = 0x4000_0000;
pub const WS_VISIBLE: u32 = 0x1000_0000;
pub const WS_VSCROLL: u32 = 0x0020_0000;

pub const ES_MULTILINE: u32 = 0x0004;
pub const ES_AUTOVSCROLL: u32 = 0x0040;
pub const ES_WANTRETURN: u32 = 0x1000;
pub const ES_NOHIDESEL: u32 = 0x0100;

pub const WM_DESTROY: u32 = 0x0002;
pub const WM_SIZE: u32 = 0x0005;
pub const WM_SETFOCUS: u32 = 0x0007;
pub const WM_COMMAND: u32 = 0x0111;
pub const WM_TIMER: u32 = 0x0113;
pub const WM_MOUSEWHEEL: u32 = 0x020A;
pub const WM_CTLCOLOREDIT: u32 = 0x0133;
pub const WM_SETFONT: u32 = 0x0030;
pub const EM_SETMARGINS: u32 = 0x00D3;

pub const EN_CHANGE: usize = 0x0300;
pub const MK_CONTROL: usize = 0x0008;
pub const EC_LEFTMARGIN: u32 = 0x0001;
pub const EC_RIGHTMARGIN: u32 = 0x0002;

pub const WM_SETICON: u32 = 0x0080;
pub const ICON_SMALL: WPARAM = 0;
pub const ICON_BIG: WPARAM = 1;
pub const IMAGE_ICON: u32 = 1;
pub const LR_DEFAULTCOLOR: u32 = 0x0000;
pub const LR_SHARED: u32 = 0x8000;
/// Taskbar button style. Must be set; WS_EX_TOOLWINDOW (0x0000_0080)
/// must NOT be set, or Windows hides the window from the taskbar.
pub const WS_EX_APPWINDOW: u32 = 0x0004_0000;
pub const IDI_APP_ICON: *const u16 = 1 as *const u16;

pub const SW_SHOW: i32 = 5;
pub const GWLP_WNDPROC: i32 = -4;
pub const IDC_ARROW: *const u16 = 32512 as *const u16;

pub const DWMWA_USE_IMMERSIVE_DARK_MODE: u32 = 20;

#[link(name = "user32")]
extern "system" {
    pub fn RegisterClassW(class: *const WndClassW) -> u16;
    pub fn RegisterClassExW(class: *const WndClassExW) -> u16;
    pub fn LoadImageW(
        instance: HINSTANCE,
        name: *const u16,
        image_type: u32,
        cx: i32,
        cy: i32,
        load: u32,
    ) -> *mut c_void;
    pub fn CreateWindowExW(
        ex_style: u32,
        class_name: *const u16,
        window_name: *const u16,
        style: u32,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        parent: HWND,
        menu: *mut c_void,
        instance: HINSTANCE,
        param: *mut c_void,
    ) -> HWND;
    pub fn ShowWindow(hwnd: HWND, cmd: i32) -> BOOL;
    pub fn UpdateWindow(hwnd: HWND) -> BOOL;
    pub fn GetMessageW(msg: *mut Msg, hwnd: HWND, min: u32, max: u32) -> BOOL;
    pub fn TranslateMessage(msg: *const Msg) -> BOOL;
    pub fn DispatchMessageW(msg: *const Msg) -> LRESULT;
    pub fn DefWindowProcW(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT;
    pub fn PostQuitMessage(code: i32);
    pub fn SetWindowTextW(hwnd: HWND, text: *const u16) -> BOOL;
    pub fn GetWindowTextW(hwnd: HWND, text: *mut u16, max: i32) -> i32;
    pub fn GetWindowTextLengthW(hwnd: HWND) -> i32;
    pub fn SetFocus(hwnd: HWND) -> HWND;
    pub fn GetClientRect(hwnd: HWND, rect: *mut Rect) -> BOOL;
    pub fn MoveWindow(hwnd: HWND, x: i32, y: i32, w: i32, h: i32, repaint: BOOL) -> BOOL;
    pub fn SetTimer(hwnd: HWND, id: usize, ms: u32, proc: *mut c_void) -> usize;
    pub fn KillTimer(hwnd: HWND, id: usize) -> BOOL;
    pub fn SendMessageW(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT;
    pub fn LoadCursorW(instance: HINSTANCE, name: *const u16) -> HCURSOR;
    pub fn LoadIconW(instance: HINSTANCE, name: *const u16) -> *mut c_void;
    pub fn SetWindowLongPtrW(hwnd: HWND, index: i32, new: isize) -> isize;
    pub fn GetWindowLongPtrW(hwnd: HWND, index: i32) -> isize;
    pub fn CallWindowProcW(
        prev: WndProc,
        hwnd: HWND,
        msg: u32,
        w: WPARAM,
        l: LPARAM,
    ) -> LRESULT;
}

#[link(name = "gdi32")]
extern "system" {
    pub fn CreateFontW(
        height: i32,
        width: i32,
        escapement: i32,
        orientation: i32,
        weight: i32,
        italic: u32,
        underline: u32,
        strikeout: u32,
        charset: u32,
        out_precision: u32,
        clip_precision: u32,
        quality: u32,
        pitch_and_family: u32,
        face: *const u16,
    ) -> HFONT;
    pub fn CreateSolidBrush(color: u32) -> HBRUSH;
    pub fn SetTextColor(dc: HDC, color: u32) -> u32;
    pub fn SetBkColor(dc: HDC, color: u32) -> u32;
    pub fn DeleteObject(object: *mut c_void) -> BOOL;
}

#[link(name = "kernel32")]
extern "system" {
    pub fn GetModuleHandleW(name: *const u16) -> HINSTANCE;
    pub fn GetEnvironmentVariableW(
        name: *const u16,
        buffer: *mut u16,
        size: u32,
    ) -> u32;
    pub fn CreateDirectoryW(path: *const u16, attrs: *mut c_void) -> BOOL;
}

#[link(name = "uxtheme")]
extern "system" {
    pub fn SetWindowTheme(hwnd: HWND, sub_app: *const u16, sub_id: *const u16) -> i32;
}

#[link(name = "dwmapi")]
extern "system" {
    pub fn DwmSetWindowAttribute(
        hwnd: HWND,
        attribute: u32,
        value: *const c_void,
        size: u32,
    ) -> i32;
}

/// Build a NUL-terminated UTF-16 string.
pub fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}
