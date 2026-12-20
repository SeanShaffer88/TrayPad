//! The whole app: one window, one edit control, nothing else.
//! No menu, no buttons, no status bar. Pure black background.

use std::cell::RefCell;
use std::path::PathBuf;
use std::ptr::null_mut;

use crate::core;
use crate::win32::*;

const BLACK: u32 = 0x0000_0000;
const TEXT_COLOR: u32 = 0x00F5_F4F4; // #F4F4F5 as COLORREF (TrayVault dark text)
const SAVE_TIMER: usize = 1;
const SAVE_DELAY_MS: u32 = 400;

struct State {
    edit: HWND,
    old_edit_proc: isize,
    font: HFONT,
    black_brush: HBRUSH,
    font_px: i32,
    dir: PathBuf,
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

fn apply_font(px: i32) {
    let new_font = make_font(px);
    with_state(|s| {
        s.font_px = px;
        let old = s.font;
        s.font = new_font;
        unsafe {
            SendMessageW(s.edit, WM_SETFONT, new_font as WPARAM, 1);
            if !old.is_null() {
                DeleteObject(old);
            }
        }
    });
}

fn save_now() {
    with_state(|s| unsafe {
        let len = GetWindowTextLengthW(s.edit);
        let mut buf = vec![0u16; (len + 1) as usize];
        GetWindowTextW(s.edit, buf.as_mut_ptr(), len + 1);
        let text = String::from_utf16_lossy(&buf[..len as usize]);
        let _ = core::save_text(&s.dir, &text);
        let _ = core::save_zoom(&s.dir, s.font_px);
    });
}

unsafe extern "system" fn edit_proc(
    hwnd: HWND,
    msg: u32,
    w: WPARAM,
    l: LPARAM,
) -> LRESULT {
    if msg == WM_MOUSEWHEEL && (w & 0xFFFF) & MK_CONTROL != 0 {
        let notches = ((w >> 16) as u16 as i16 as i32) / 120;
        if notches != 0 {
            let next = with_state(|s| core::zoom_by(s.font_px, notches));
            if let Some(next) = next {
                apply_font(next);
                save_now();
            }
        }
        return 0;
    }
    let old = with_state(|s| s.old_edit_proc).unwrap_or(0);
    let proc_fn: WndProc = std::mem::transmute(old);
    CallWindowProcW(proc_fn, hwnd, msg, w, l)
}

unsafe extern "system" fn window_proc(
    hwnd: HWND,
    msg: u32,
    w: WPARAM,
    l: LPARAM,
) -> LRESULT {
    match msg {
        WM_SIZE => {
            with_state(|s| {
                let mut rect = Rect::default();
                GetClientRect(hwnd, &mut rect);
                MoveWindow(s.edit, 0, 0, rect.right, rect.bottom, 1);
            });
            0
        }
        WM_SETFOCUS => {
            with_state(|s| {
                SetFocus(s.edit);
            });
            0
        }
        WM_COMMAND => {
            let code = (w >> 16) & 0xFFFF;
            let is_edit = with_state(|s| s.edit == l as HWND).unwrap_or(false);
            if is_edit && code == EN_CHANGE {
                SetTimer(hwnd, SAVE_TIMER, SAVE_DELAY_MS, null_mut());
            }
            0
        }
        WM_TIMER => {
            if w == SAVE_TIMER {
                KillTimer(hwnd, SAVE_TIMER);
                save_now();
            }
            0
        }
        WM_CTLCOLOREDIT => {
            let dc = w as HDC;
            SetTextColor(dc, TEXT_COLOR);
            SetBkColor(dc, BLACK);
            with_state(|s| s.black_brush as LRESULT).unwrap_or(0)
        }
        WM_DESTROY => {
            save_now();
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, w, l),
    }
}

fn appdata_dir() -> PathBuf {
    let name = wide("APPDATA");
    let mut buf = vec![0u16; 512];
    let len = unsafe {
        GetEnvironmentVariableW(name.as_ptr(), buf.as_mut_ptr(), buf.len() as u32)
    };
    if len == 0 {
        return core::store_dir(&PathBuf::from("."));
    }
    let base = String::from_utf16_lossy(&buf[..len as usize]);
    core::store_dir(&PathBuf::from(base))
}

pub fn run() {
    unsafe {
        let dir = appdata_dir();
        let font_px = core::load_zoom(&dir);
        let text = core::load_text(&dir);

        let instance = GetModuleHandleW(null_mut());
        let class_name = wide("TrayPadWindow");
        let black_brush = CreateSolidBrush(BLACK);
        // Icon from the embedded resource (traypad.rc: `1 ICON "traypad.ico"`).
        // LoadImageW at exact sizes: taskbar / Alt-Tab use the big icon,
        // title bar uses the small icon. LoadIconW only loads the default
        // system size, which left the taskbar with a generic / blank icon.
        let icon_big = LoadImageW(
            instance,
            IDI_APP_ICON,
            IMAGE_ICON,
            32,
            32,
            LR_DEFAULTCOLOR | LR_SHARED,
        );
        let icon_small = LoadImageW(
            instance,
            IDI_APP_ICON,
            IMAGE_ICON,
            16,
            16,
            LR_DEFAULTCOLOR | LR_SHARED,
        );
        // Fall back to LoadIconW if LoadImageW found no resource.
        let icon_big = if icon_big.is_null() {
            LoadIconW(instance, IDI_APP_ICON)
        } else {
            icon_big
        };
        let icon_small = if icon_small.is_null() {
            icon_big
        } else {
            icon_small
        };
        let class = WndClassExW {
            cb_size: std::mem::size_of::<WndClassExW>() as u32,
            style: 0,
            wnd_proc: Some(window_proc),
            cls_extra: 0,
            wnd_extra: 0,
            instance,
            icon: icon_big,
            cursor: LoadCursorW(null_mut(), IDC_ARROW),
            background: black_brush,
            menu_name: null_mut(),
            class_name: class_name.as_ptr(),
            icon_sm: icon_small,
        };
        RegisterClassExW(&class);

        let title = wide("TrayPad");
        let hwnd = CreateWindowExW(
            WS_EX_APPWINDOW,
            class_name.as_ptr(),
            title.as_ptr(),
            WS_OVERLAPPEDWINDOW,
            0x8000_0000u32 as i32, // CW_USEDEFAULT
            0x8000_0000u32 as i32,
            760,
            540,
            null_mut(),
            null_mut(),
            instance,
            null_mut(),
        );
        if hwnd.is_null() {
            return;
        }
        // Set both icons on the window itself: big for taskbar / Alt-Tab,
        // small for the title bar.
        SendMessageW(hwnd, WM_SETICON, ICON_BIG, icon_big as LPARAM);
        SendMessageW(hwnd, WM_SETICON, ICON_SMALL, icon_small as LPARAM);

        // Dark title bar to match the black client area.
        let dark: i32 = 1;
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            &dark as *const i32 as *const std::ffi::c_void,
            4,
        );

        let edit_class = wide("EDIT");
        let edit = CreateWindowExW(
            0,
            edit_class.as_ptr(),
            null_mut(),
            WS_CHILD
                | WS_VISIBLE
                | WS_VSCROLL
                | ES_MULTILINE
                | ES_AUTOVSCROLL
                | ES_WANTRETURN
                | ES_NOHIDESEL,
            0,
            0,
            760,
            540,
            hwnd,
            null_mut(),
            instance,
            null_mut(),
        );
        if edit.is_null() {
            return;
        }

        // Dark scrollbars.
        let theme = wide("DarkMode_Explorer");
        SetWindowTheme(edit, theme.as_ptr(), null_mut());
        // Small inner margins so text does not touch the edges.
        SendMessageW(
            edit,
            EM_SETMARGINS,
            (EC_LEFTMARGIN | EC_RIGHTMARGIN) as WPARAM,
            (8 | (8 << 16)) as LPARAM,
        );

        let old_proc = SetWindowLongPtrW(
            edit,
            GWLP_WNDPROC,
            edit_proc as *const std::ffi::c_void as isize,
        );

        STATE.with(|cell| {
            *cell.borrow_mut() = Some(State {
                edit,
                old_edit_proc: old_proc,
                font: null_mut(),
                black_brush,
                font_px,
                dir,
            });
        });
        apply_font(font_px);

        let wide_text = wide(&text);
        SetWindowTextW(edit, wide_text.as_ptr());

        ShowWindow(hwnd, SW_SHOW);
        UpdateWindow(hwnd);
        SetFocus(edit);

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
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}
