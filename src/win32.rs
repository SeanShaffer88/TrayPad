//! Hand-rolled Win32 FFI, in the TrayVault style: no crates, only the
//! calls TrayPad needs.

#![allow(non_snake_case, dead_code, clippy::upper_case_acronyms)]

use std::ffi::c_void;

pub type HWND = *mut c_void;
pub type HMONITOR = *mut c_void;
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

#[repr(C)]
pub struct MonitorInfo {
    pub size: u32,
    pub monitor: Rect,
    pub work: Rect,
    pub flags: u32,
}

#[repr(C)]
pub struct MinMaxInfo {
    pub reserved: Point,
    pub max_size: Point,
    pub max_position: Point,
    pub min_track: Point,
    pub max_track: Point,
}

pub const WS_POPUP: u32 = 0x8000_0000;
pub const WS_THICKFRAME: u32 = 0x0004_0000;
pub const WS_SYSMENU: u32 = 0x0008_0000;
pub const WS_MINIMIZEBOX: u32 = 0x0002_0000;
pub const CS_DBLCLKS: u32 = 8;
pub const WS_EX_TOPMOST: u32 = 8;
pub const WM_NCLBUTTONDBLCLK: u32 = 0x00A3;
pub const WS_EX_APPWINDOW: u32 = 0x0004_0000;
pub const WM_SETICON: u32 = 0x0080;
pub const ICON_SMALL: WPARAM = 0;
pub const ICON_BIG: WPARAM = 1;
pub const IMAGE_ICON: u32 = 1;
pub const LR_SHARED: u32 = 0x0000_8000;
pub const SW_HIDE: i32 = 0;
pub const SW_MINIMIZE: i32 = 6;
pub const VK_CONTROL: i32 = 0x11;
pub const VK_LMENU: i32 = 0xA4;
pub const VK_RMENU: i32 = 0xA5;
pub const MONITOR_DEFAULT_TO_PRIMARY: u32 = 1;
pub const MONITOR_DEFAULT_TO_NEAREST: u32 = 2;
pub const WS_CHILD: u32 = 0x4000_0000;
pub const WS_VISIBLE: u32 = 0x1000_0000;
pub const WS_VSCROLL: u32 = 0x0020_0000;

pub const ES_NOOLEDRAGDROP: u32 = 0x0008; // RichEdit only; no foreign objects in source notes.
pub const ES_MULTILINE: u32 = 0x0004;
pub const ES_AUTOVSCROLL: u32 = 0x0040;
pub const ES_WANTRETURN: u32 = 0x1000;
pub const ES_NOHIDESEL: u32 = 0x0100;

pub const WM_DESTROY: u32 = 0x0002;
pub const WM_CLOSE: u32 = 0x0010;
pub const WM_GETMINMAXINFO: u32 = 0x0024;
pub const WM_NCCALCSIZE: u32 = 0x0083;
pub const WM_NCHITTEST: u32 = 0x0084;
pub const WM_NCPAINT: u32 = 0x0085;
pub const WM_NCACTIVATE: u32 = 0x0086;
pub const WM_KEYDOWN: u32 = 0x0100;
pub const WM_CHAR: u32 = 0x0102;
pub const WM_EXITSIZEMOVE: u32 = 0x0232;
pub const VK_ESCAPE: usize = 0x1B;
pub const HTCLIENT: isize = 1;
pub const HTCAPTION: isize = 2;
pub const HTLEFT: isize = 10;
pub const HTRIGHT: isize = 11;
pub const HTTOP: isize = 12;
pub const HTTOPLEFT: isize = 13;
pub const HTTOPRIGHT: isize = 14;
pub const HTBOTTOM: isize = 15;
pub const HTBOTTOMLEFT: isize = 16;
pub const HTBOTTOMRIGHT: isize = 17;
pub const EM_SETSEL: u32 = 0x00B1;
pub const WM_SIZE: u32 = 0x0005;
pub const SIZE_MINIMIZED: WPARAM = 1;
pub const WM_WINDOWPOSCHANGED: u32 = 0x0047;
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

pub const SW_SHOW: i32 = 5;
pub const SW_RESTORE: i32 = 9;
pub const GWLP_WNDPROC: i32 = -4;
pub const IDC_ARROW: *const u16 = 32512 as *const u16;

pub const DWMWA_BORDER_COLOR: u32 = 34;
pub const DWMWA_COLOR_NONE: u32 = 0xFFFF_FFFE;

#[link(name = "user32")]
extern "system" {
    pub fn RegisterClassW(class: *const WndClassW) -> u16;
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
    pub fn IsWindowVisible(hwnd: HWND) -> BOOL;
    pub fn IsIconic(hwnd: HWND) -> BOOL;
    pub fn SetForegroundWindow(hwnd: HWND) -> BOOL;
    pub fn FindWindowW(class_name: *const u16, window_name: *const u16) -> HWND;
    pub fn GetWindowThreadProcessId(hwnd: HWND, pid: *mut u32) -> u32;
    pub fn AllowSetForegroundWindow(pid: u32) -> BOOL;
    pub fn RegisterWindowMessageW(name: *const u16) -> u32;
    pub fn GetKeyState(key: i32) -> i16;
    pub fn GetCursorPos(point: *mut Point) -> BOOL;
    pub fn CreatePopupMenu() -> *mut c_void;
    pub fn DestroyMenu(menu: *mut c_void) -> BOOL;
    pub fn AppendMenuW(menu: *mut c_void, flags: u32, id: usize, text: *const u16) -> BOOL;
    pub fn TrackPopupMenu(menu: *mut c_void, flags: u32, x: i32, y: i32, reserved: i32, owner: HWND, rect: *mut Rect) -> i32;
    pub fn GetMessageW(msg: *mut Msg, hwnd: HWND, min: u32, max: u32) -> BOOL;
    pub fn TranslateMessage(msg: *const Msg) -> BOOL;
    pub fn DispatchMessageW(msg: *const Msg) -> LRESULT;
    pub fn MessageBoxW(hwnd: HWND, text: *const u16, caption: *const u16, flags: u32) -> i32;
    pub fn DefWindowProcW(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT;
    pub fn PostQuitMessage(code: i32);
    pub fn SetWindowTextW(hwnd: HWND, text: *const u16) -> BOOL;
    pub fn GetWindowTextW(hwnd: HWND, text: *mut u16, max: i32) -> i32;
    pub fn GetWindowTextLengthW(hwnd: HWND) -> i32;
    pub fn SetFocus(hwnd: HWND) -> HWND;
    pub fn PostMessageW(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> BOOL;
    pub fn GetWindowRect(hwnd: HWND, rect: *mut Rect) -> BOOL;
    pub fn GetDpiForWindow(hwnd: HWND) -> u32;
    pub fn MonitorFromRect(rect: *const Rect, flags: u32) -> HMONITOR;
    pub fn GetMonitorInfoW(monitor: HMONITOR, info: *mut MonitorInfo) -> BOOL;
    pub fn GetClientRect(hwnd: HWND, rect: *mut Rect) -> BOOL;
    pub fn MoveWindow(hwnd: HWND, x: i32, y: i32, w: i32, h: i32, repaint: BOOL) -> BOOL;
    pub fn SetTimer(hwnd: HWND, id: usize, ms: u32, proc: *mut c_void) -> usize;
    pub fn KillTimer(hwnd: HWND, id: usize) -> BOOL;
    pub fn SendMessageW(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT;
    pub fn LoadCursorW(instance: HINSTANCE, name: *const u16) -> HCURSOR;
    pub fn LoadIconW(instance: HINSTANCE, name: *const u16) -> *mut c_void;
    pub fn SetWindowLongPtrW(hwnd: HWND, index: i32, new: isize) -> isize;
    pub fn GetWindowLongPtrW(hwnd: HWND, index: i32) -> isize;
    pub fn LoadImageW(
        instance: HINSTANCE, name: *const u16, image_type: u32, width: i32, height: i32, flags: u32,
    ) -> *mut c_void;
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
    pub fn SetLastError(code: u32);
    pub fn CreateMutexW(attrs: *mut c_void, owner: BOOL, name: *const u16) -> *mut c_void;
    pub fn CloseHandle(handle: *mut c_void) -> BOOL;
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

#[repr(C)]
pub struct PaintStruct {
    pub dc: HDC,
    pub erase: BOOL,
    pub rect: Rect,
    pub restore: BOOL,
    pub incremental: BOOL,
    pub reserved: [u8; 32],
}

#[repr(C)]
pub struct DrawItemStruct {
    pub control_type: u32,
    pub control_id: u32,
    pub item_id: u32,
    pub action: u32,
    pub state: u32,
    pub window: HWND,
    pub dc: HDC,
    pub rect: Rect,
    pub item_data: usize,
}

pub const WM_PAINT: u32 = 0x000F;
pub const WM_DRAWITEM: u32 = 0x002B;
pub const WM_VSCROLL: u32 = 0x0115;
pub const WM_CTLCOLORSTATIC: u32 = 0x0138;
pub const WM_DPICHANGED: u32 = 0x02E0;
pub const EM_GETFIRSTVISIBLELINE: u32 = 0x00CE;
pub const BS_OWNERDRAW: u32 = 0x000B;
pub const ODS_SELECTED: u32 = 0x0001;
pub const ODS_FOCUS: u32 = 0x0010;
pub const SWP_NOACTIVATE: u32 = 0x0010;
pub const SWP_SHOWWINDOW: u32 = 0x0040;
pub const SW_SHOWNOACTIVATE: i32 = 4;

#[link(name = "user32")]
extern "system" {
    pub fn BeginPaint(hwnd: HWND, paint: *mut PaintStruct) -> HDC;
    pub fn EndPaint(hwnd: HWND, paint: *const PaintStruct) -> BOOL;
    pub fn FillRect(dc: HDC, rect: *const Rect, brush: HBRUSH) -> i32;
    pub fn DrawFocusRect(dc: HDC, rect: *const Rect) -> BOOL;
    pub fn InvalidateRect(hwnd: HWND, rect: *const Rect, erase: BOOL) -> BOOL;
    pub fn DestroyWindow(hwnd: HWND) -> BOOL;
    pub fn GetCapture() -> HWND;
    pub fn SetWindowPos(hwnd: HWND, insert_after: HWND, x: i32, y: i32, cx: i32, cy: i32, flags: u32) -> BOOL;
}

pub type SubclassProc = unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM, usize, usize) -> LRESULT;
pub const WM_LBUTTONDBLCLK: u32 = 0x0203;
pub const WM_MBUTTONDOWN: u32 = 0x0207;
pub const WM_MBUTTONUP: u32 = 0x0208;

#[link(name = "comctl32")]
extern "system" {
    pub fn SetWindowSubclass(hwnd: HWND, proc: SubclassProc, id: usize, data: usize) -> BOOL;
    pub fn DefSubclassProc(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT;
}

#[link(name = "user32")]
extern "system" {
    pub fn EnableWindow(hwnd: HWND, enabled: BOOL) -> BOOL;
    pub fn SetCapture(hwnd: HWND) -> HWND;
    pub fn ReleaseCapture() -> BOOL;
}

pub const WM_LBUTTONDOWN: u32 = 0x0201;
pub const WM_LBUTTONUP: u32 = 0x0202;
pub const WM_MOUSEMOVE: u32 = 0x0200;
pub const WM_RBUTTONUP: u32 = 0x0205;
pub const WM_CAPTURECHANGED: u32 = 0x0215;
pub const WM_CANCELMODE: u32 = 0x001F;
pub const WM_SETCURSOR: u32 = 0x0020;
pub const WM_SETTINGCHANGE: u32 = 0x001A;
pub const WM_DISPLAYCHANGE: u32 = 0x007E;
pub const WM_SYSCOMMAND: u32 = 0x0112;
pub const WM_SYSKEYDOWN: u32 = 0x0104;
pub const WM_CONTEXTMENU: u32 = 0x007B;
#[link(name = "user32")]
extern "system" {
    pub fn ScreenToClient(hwnd: HWND, point: *mut Point) -> BOOL;
    pub fn GetSystemMetricsForDpi(index: i32, dpi: u32) -> i32;
    pub fn SetCursor(cursor: HCURSOR) -> HCURSOR;
    pub fn GetParent(hwnd: HWND) -> HWND;
    pub fn SetThreadDpiAwarenessContext(context:*mut c_void)->*mut c_void;
    pub fn SetProcessDpiAwarenessContext(context: *mut c_void)->BOOL;
    pub fn IsDialogMessageW(hwnd: HWND, msg: *const Msg)->BOOL;
}

#[link(name="gdi32")]
extern "system" {pub fn GetStockObject(index:i32)->*mut c_void;pub fn SetBkMode(dc:HDC,mode:i32)->i32;pub fn SelectObject(dc:HDC,obj:*mut c_void)->*mut c_void;}
#[link(name="user32")]
extern "system" {pub fn DrawTextW(dc:HDC,text:*const u16,count:i32,rect:*mut Rect,flags:u32)->i32;}
