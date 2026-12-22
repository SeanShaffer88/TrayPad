//! Minimal native controls: only the plus is drawn with a visible label.
use crate::{core, win32::*};
use std::ptr::null_mut;

pub const FIRST_TAB: usize = 100;
pub const ADD_TAB: usize = FIRST_TAB + core::MAX_TABS;
pub const RED: u32 = 0x0032_20C3; // #C32032
const WHITE: u32 = 0x00FF_FFFF;

pub fn dip(window: HWND, size: i32) -> i32 {
    let dpi = unsafe { GetDpiForWindow(window) }.max(96) as i32;
    (size * dpi + 95) / 96
}

#[derive(Clone, Copy)]
pub struct Bar {
    pub tabs: [HWND; core::MAX_TABS],
    pub add: HWND,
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
        if add.is_null() || tabs.iter().any(|button: &HWND| button.is_null()) {
            None
        } else {
            Some(Self { tabs, add })
        }
    }

    pub unsafe fn layout(self, window: HWND, width: i32, bottom: i32, edge: i32, count: usize) {
        let height = dip(window, 30);
        let width = (width - 2 * edge).max(2);
        let y = (bottom - edge - height).max(0);
        let add = dip(window, 36).min(width / 2);
        let available = width - add;
        for (i, button) in self.tabs.into_iter().enumerate() {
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
        MoveWindow(self.add, edge + available, y, add, height, 1);
        ShowWindow(self.add, SW_SHOWNOACTIVATE);
    }

    pub fn owns(self, id: usize, control: HWND, count: usize) -> bool {
        (id == ADD_TAB && control == self.add)
            || (FIRST_TAB..FIRST_TAB + count).contains(&id) && control == self.tabs[id - FIRST_TAB]
    }
}

pub unsafe fn fill(dc: HDC, rect: &Rect, color: u32) {
    let brush = CreateSolidBrush(color);
    if !brush.is_null() {
        FillRect(dc, rect, brush);
        DeleteObject(brush);
    }
}

pub unsafe fn paint_button(draw: &DrawItemStruct, active: usize) {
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
    if draw.control_id as usize == ADD_TAB {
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
        if draw.control_id as usize == FIRST_TAB + active {
            fill(
                draw.dc,
                &Rect {
                    left: left + line,
                    top: bottom - dip(draw.window, 3),
                    right: right - line,
                    bottom,
                },
                RED,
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
