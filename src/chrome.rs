//! Minimal native controls: note tabs have no visible labels.
use crate::{core, win32::*};
use std::ptr::null_mut;

pub const FIRST_TAB: usize = 100;
pub const ADD_TAB: usize = FIRST_TAB + core::MAX_TABS;
pub const UNDO_TAB: usize = ADD_TAB + 1;
pub const HIDE_WINDOW: usize = UNDO_TAB + 1;
pub const FORMAT_TAB: usize = 0x101; // Double-click toggles editable Markdown.
pub const CLOSE_TAB: usize = 0x100; // Private WM_COMMAND notification from a tab.
pub const RED: u32 = 0x0030_20B0; // #B02030, 3.095:1 on black
const WHITE: u32 = 0x00FF_FFFF;

pub fn dip(window: HWND, size: i32) -> i32 {
    let dpi = unsafe { GetDpiForWindow(window) }.max(96) as i32;
    (size * dpi + 95) / 96
}

#[derive(Clone, Copy)]
pub struct Bar {
    pub tabs: [HWND; core::MAX_TABS],
    pub add: HWND,
    pub undo: HWND,
    pub close: HWND,
}

impl Bar {
    pub unsafe fn create(parent: HWND, instance: HINSTANCE) -> Option<Self> {
        let class = wide("BUTTON");
        let create = |name: &str, id| {
            CreateWindowExW(
                0,
                class.as_ptr(),
                wide(name).as_ptr(),
                WS_CHILD | BS_OWNERDRAW,
                0,
                0,
                1,
                1,
                parent,
                id as _,
                instance,
                null_mut(),
            )
        };
        // Keep accessible names without painting visible text in the tab buttons.
        let tabs = std::array::from_fn(|i| create(&format!("Note tab {}", i + 1), FIRST_TAB + i));
        let add = create("Add note tab (Ctrl+T)", ADD_TAB);
        let undo = create("Undo close tab (Ctrl+Shift+T)", UNDO_TAB);
        let close = create("Hide TrayPad (Esc)", HIDE_WINDOW);
        if close.is_null() || add.is_null() || undo.is_null() || tabs.iter().any(|button: &HWND| button.is_null()) {
            return None;
        }
        for (i, button) in tabs.iter().enumerate() {
            if SetWindowSubclass(*button, middle_click, FIRST_TAB + i, parent as usize) == 0 {
                return None;
            }
        }
        Some(Self { tabs, add, undo, close })
    }

    pub unsafe fn layout(
        self,
        window: HWND,
        width: i32,
        bottom: i32,
        edge: i32,
        count: usize,
        can_undo: bool,
    ) {
        let height = dip(window, 30);
        let width = (width - 2 * edge).max(2);
        let y = (bottom - edge - height).max(0);
        let add = dip(window, 36).min((width / 3).max(1));
        let undo = dip(window, 32).min((width - add - 1).max(1));
        let available = (width - add - undo).max(1);
        for (i, button) in self.tabs.into_iter().enumerate() {
            if GetCapture() == button {
                ReleaseCapture();
            }
            if i < count {
                let x = i as i32 * available / count as i32;
                let next = (i + 1) as i32 * available / count as i32;
                MoveWindow(button, edge + x, y, (next - x).max(1), height, 1);
                ShowWindow(button, SW_SHOWNOACTIVATE);
                InvalidateRect(button, null_mut(), 0);
            } else {
                ShowWindow(button, SW_HIDE);
            }
        }
        MoveWindow(self.undo, edge + available, y, undo, height, 1);
        EnableWindow(self.undo, i32::from(can_undo));
        ShowWindow(self.undo, SW_SHOWNOACTIVATE);
        InvalidateRect(self.undo, null_mut(), 0);
        MoveWindow(self.add, edge + available + undo, y, add, height, 1);
        ShowWindow(self.add, SW_SHOWNOACTIVATE);
    }

    pub unsafe fn set_format(self, position: usize, markdown: bool) {
        if let Some(&button) = self.tabs.get(position) {
            let label = format!("Note tab {} ({}; double-click to change format)", position + 1, if markdown { "Markdown" } else { "plain text" });
            SetWindowTextW(button, wide(&label).as_ptr());
            InvalidateRect(button, null_mut(), 0);
        }
    }

    pub unsafe fn place_close(self, window: HWND, width: i32, top: i32) {
        let size = dip(window, 28).min(width).max(1);
        MoveWindow(self.close, width-size, 0, size, top, 1);
        ShowWindow(self.close, SW_SHOWNOACTIVATE);
        InvalidateRect(self.close, null_mut(), 0);
    }

    pub unsafe fn hide(self) {
        for button in self.tabs.into_iter().chain([self.add, self.undo]) {
            ShowWindow(button, SW_HIDE);
        }
    }

    pub fn owns(self, id: usize, control: HWND, count: usize) -> bool {
        (id == HIDE_WINDOW && control == self.close)
            || (id == ADD_TAB && control == self.add)
            || (id == UNDO_TAB && control == self.undo)
            || (FIRST_TAB..FIRST_TAB + count).contains(&id) && control == self.tabs[id - FIRST_TAB]
    }
}

/// Pair middle-button down and up on the same tab. Dragging away cancels it.
unsafe extern "system" fn middle_click(
    button: HWND,
    msg: u32,
    w: WPARAM,
    l: LPARAM,
    id: usize,
    parent: usize,
) -> LRESULT {
    match msg {
        WM_LBUTTONDBLCLK => {
            // Owner-drawn tab has no text label. The native first click selects
            // the note, and double-click toggles its own format using its tab ID.
            // Release any native button capture before sending the command.
            if GetCapture() == button { ReleaseCapture(); }
            SendMessageW(parent as HWND, WM_COMMAND, id | (FORMAT_TAB << 16), button as LPARAM);
            0
        }
        WM_MBUTTONDOWN => {
            SetCapture(button);
            0
        }
        WM_MBUTTONUP => {
            if GetCapture() == button {
                ReleaseCapture();
                let point_x = l as i16 as i32;
                let point_y = (l >> 16) as i16 as i32;
                let mut rect = Rect::default();
                if GetClientRect(button, &mut rect) != 0
                    && point_x >= 0
                    && point_x < rect.right
                    && point_y >= 0
                    && point_y < rect.bottom
                {
                    SendMessageW(
                        parent as HWND,
                        WM_COMMAND,
                        id | (CLOSE_TAB << 16),
                        button as LPARAM,
                    );
                }
            }
            0
        }
        _ => DefSubclassProc(button, msg, w, l),
    }
}

pub unsafe fn fill(dc: HDC, rect: &Rect, color: u32) {
    let brush = CreateSolidBrush(color);
    if !brush.is_null() {
        FillRect(dc, rect, brush);
        DeleteObject(brush);
    }
}

pub unsafe fn paint_button(draw: &DrawItemStruct, active: usize, markdown: bool, accent: u32) {
    let Rect {
        left,
        top,
        right,
        bottom,
    } = draw.rect;
    let bounds = Rect {
        left,
        top,
        right,
        bottom,
    };
    let color = if draw.state & ODS_SELECTED != 0 {
        0x0016_1616
    } else {
        0
    };
    fill(draw.dc, &bounds, color);
    let line = dip(draw.window, 1);
    if draw.control_id as usize == HIDE_WINDOW {
        fill(draw.dc, &bounds, accent);
        let ink = crate::accent::foreground(accent);
        let x=(left+right)/2; let y=(top+bottom)/2;
        let span=dip(draw.window,5);
        for step in -span..=span {
            fill(draw.dc, &Rect { left:x+step,top:y+step,right:x+step+line,bottom:y+step+line }, ink);
            fill(draw.dc, &Rect { left:x+step,top:y-step,right:x+step+line,bottom:y-step+line }, ink);
        }
    } else if draw.control_id as usize == ADD_TAB {
        let x = (left + right) / 2;
        let y = (top + bottom) / 2;
        let half = dip(draw.window, 6);
        fill(
            draw.dc,
            &Rect {
                left: x - half,
                top: y - line,
                right: x + half + 1,
                bottom: y + line,
            },
            WHITE,
        );
        fill(
            draw.dc,
            &Rect {
                left: x - line,
                top: y - half,
                right: x + line,
                bottom: y + half + 1,
            },
            WHITE,
        );
    } else if draw.control_id as usize == UNDO_TAB {
        let x = (left + right) / 2;
        let y = (top + bottom) / 2;
        let ink = if draw.state & 0x0004 == 0 {
            WHITE
        } else {
            0x0068_6868
        };
        let d = |value| dip(draw.window, value);
        fill(
            draw.dc,
            &Rect {
                left: x - d(5),
                top: y - d(2),
                right: x + d(6),
                bottom: y,
            },
            ink,
        );
        fill(
            draw.dc,
            &Rect {
                left: x + d(5),
                top: y - d(2),
                right: x + d(7),
                bottom: y + d(5),
            },
            ink,
        );
        for step in 0..5 {
            let dx = d(step);
            let dy = d(step);
            fill(
                draw.dc,
                &Rect {
                    left: x - d(6) + dx,
                    top: y - d(1) - dy,
                    right: x - d(6) + dx + 2 * line,
                    bottom: y - d(1) - dy + 2 * line,
                },
                ink,
            );
            fill(
                draw.dc,
                &Rect {
                    left: x - d(6) + dx,
                    top: y - d(1) + dy,
                    right: x - d(6) + dx + 2 * line,
                    bottom: y - d(1) + dy + 2 * line,
                },
                ink,
            );
        }
    } else {
        fill(
            draw.dc,
            &Rect {
                left: right - line,
                top: top + dip(draw.window, 5),
                right,
                bottom: bottom - dip(draw.window, 5),
            },
            WHITE,
        );
        // Tiny white dot distinguishes Markdown without adding tab labels or
        // changing the owner's red active line / white separators.
        if markdown {
            let center = (left + right) / 2;
            let y = (top + bottom) / 2;
            let radius = dip(draw.window, 2);
            fill(draw.dc, &Rect { left: center-radius, top: y-radius, right: center+radius, bottom: y+radius }, WHITE);
        }
        if draw.control_id as usize == FIRST_TAB + active {
            fill(
                draw.dc,
                &Rect {
                    left: left + line,
                    top: bottom - dip(draw.window, 3),
                    right: right - line,
                    bottom,
                },
                accent,
            );
        }
    }
    if draw.state & ODS_FOCUS != 0 {
        DrawFocusRect(
            draw.dc,
            &Rect {
                left: left + 2,
                top: top + 2,
                right: right - 2,
                bottom: bottom - 2,
            },
        );
    }
}
