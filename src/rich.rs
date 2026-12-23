//! Native RichEdit presentation for an editable Markdown note. Text remains the
//! canonical UTF-8 note file. The control's temporary styling is not serialized.
use crate::{
    markdown::{self, Style},
    win32::*,
};
use std::{ffi::c_void, ptr::null_mut, sync::OnceLock};

const EM_GETOLEINTERFACE: u32 = 0x043c;
const EM_SETBKGNDCOLOR: u32 = 0x0443;
const EM_SETCHARFORMAT: u32 = 0x0444;
#[cfg(test)]
const EM_GETCHARFORMAT: u32 = 0x043a;
const EM_SETEVENTMASK: u32 = 0x0445;
const EM_GETEVENTMASK: u32 = 0x043b;
const EM_GETTEXTEX: u32 = 0x045e;
const EM_GETTEXTLENGTHEX: u32 = 0x045f;
const EM_GETSCROLLPOS: u32 = 0x04dd;
const EM_SETSCROLLPOS: u32 = 0x04de;
const EM_EXGETSEL: u32 = 0x0434;
const EM_EXSETSEL: u32 = 0x0437;
const EM_EXLIMITTEXT: u32 = 0x0435;
const EM_GETMODIFY: u32 = 0xb8;
const EM_SETMODIFY: u32 = 0xb9;
const EM_EMPTYUNDOBUFFER: u32 = 0xcd;
const SCF_SELECTION: usize = 1;
const SCF_ALL: usize = 4;
const CFM_BOLD: u32 = 1;
const CFM_ITALIC: u32 = 2;
const CFM_COLOR: u32 = 0x40000000;
const CFM_SIZE: u32 = 0x80000000;
const CFM_FACE: u32 = 0x20000000;
const TEXT_COLOR: u32 = 0x00f5f4f4;

#[repr(C)]
struct GetTextLength {
    flags: u32,
    codepage: u32,
}
#[repr(C)]
struct GetText {
    bytes: u32,
    flags: u32,
    codepage: u32,
    default_char: *const u8,
    used_default: *mut BOOL,
}
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Selection {
    start: i32,
    end: i32,
}
#[repr(C)]
struct CharFormat {
    size: u32,
    mask: u32,
    effects: u32,
    height: i32,
    offset: i32,
    color: u32,
    charset: u8,
    pitch: u8,
    face: [u16; 32],
}
#[repr(C)]
struct Guid {
    data1: u32,
    data2: u16,
    data3: u16,
    data4: [u8; 8],
}
const IID_TEXT_DOCUMENT: Guid = Guid {
    data1: 0x8CC497C0,
    data2: 0xA1DF,
    data3: 0x11CE,
    data4: [0x80, 0x98, 0, 0xAA, 0, 0x47, 0xBE, 0x5D],
};

#[link(name = "kernel32")]
extern "system" {
    fn LoadLibraryExW(name: *const u16, file: *mut c_void, flags: u32) -> *mut c_void;
}

pub unsafe fn class_available() -> bool {
    static MODULE: OnceLock<usize> = OnceLock::new();
    // Load only the Windows inbox RichEdit, never a similarly named DLL next to a portable copy.
    *MODULE
        .get_or_init(|| LoadLibraryExW(wide("Msftedit.dll").as_ptr(), null_mut(), 0x800) as usize)
        != 0
}

pub unsafe fn initialize(edit: HWND) {
    SendMessageW(edit, EM_SETBKGNDCOLOR, 0, 0);
    SendMessageW(edit, EM_EXLIMITTEXT, 0, i32::MAX as LPARAM - 1);
    SendMessageW(edit, EM_SETEVENTMASK, 0, 1);
    // EM_SETMARGINS is unavailable for modern RichEdit; the text rectangle is set after layout.
}

pub unsafe fn margins(edit: HWND, inset: i32) {
    let mut r = Rect::default();
    if GetClientRect(edit, &mut r) != 0 {
        r.left += inset;
        r.right = (r.right - inset).max(r.left + 1);
        SendMessageW(edit, 0xb3, 0, &r as *const _ as LPARAM); // EM_SETRECT
    }
}

pub unsafe fn text(edit: HWND, crlf: bool) -> std::io::Result<String> {
    let req = GetTextLength {
        flags: 2 | 8 | u32::from(crlf),
        codepage: 1200,
    };
    let len = SendMessageW(edit, EM_GETTEXTLENGTHEX, &req as *const _ as WPARAM, 0);
    if len < 0 || len > i32::MAX as isize / 2 {
        return Err(std::io::Error::other("Incomplete Markdown editor length."));
    }
    let mut units = vec![0u16; len as usize + 1];
    let request = GetText {
        bytes: (units.len() * 2) as u32,
        flags: u32::from(crlf),
        codepage: 1200,
        default_char: null_mut(),
        used_default: null_mut(),
    };
    let got = SendMessageW(
        edit,
        EM_GETTEXTEX,
        &request as *const _ as WPARAM,
        units.as_mut_ptr() as LPARAM,
    );
    if got != len {
        return Err(std::io::Error::other("Incomplete Markdown editor text."));
    }
    units.truncate(got as usize);
    String::from_utf16(&units).map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))
}

unsafe fn vtable(p: *mut c_void, index: usize) -> *const c_void {
    let table = *(p as *mut *const *const c_void);
    *table.add(index)
}
unsafe fn release(p: *mut c_void) {
    let f: unsafe extern "system" fn(*mut c_void) -> u32 = std::mem::transmute(vtable(p, 2));
    f(p);
}
struct Document(*mut c_void);
impl Drop for Document {
    fn drop(&mut self) {
        unsafe { release(self.0) }
    }
}
impl Document {
    unsafe fn obtain(edit: HWND) -> Option<Self> {
        let mut ole: *mut c_void = null_mut();
        if SendMessageW(edit, EM_GETOLEINTERFACE, 0, &mut ole as *mut _ as LPARAM) == 0
            || ole.is_null()
        {
            return None;
        }
        let query: unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> i32 =
            std::mem::transmute(vtable(ole, 0));
        let mut doc = null_mut();
        let result = query(ole, &IID_TEXT_DOCUMENT, &mut doc);
        release(ole);
        (result >= 0 && !doc.is_null()).then(|| Self(doc))
    }
    unsafe fn undo(&self, command: i32) -> bool {
        // Windows SDK ITextDocument interface, slot 22: Undo(long, long*).
        let f: unsafe extern "system" fn(*mut c_void, i32, *mut i32) -> i32 =
            std::mem::transmute(vtable(self.0, 22));
        let mut count = 0;
        f(self.0, command, &mut count) >= 0
    }
    unsafe fn freeze(&self, freeze: bool) {
        let f: unsafe extern "system" fn(*mut c_void, *mut i32) -> i32 =
            std::mem::transmute(vtable(self.0, if freeze { 18 } else { 19 }));
        let mut count = 0;
        f(self.0, &mut count);
    }
}
fn format(px: i32, dpi: u32, style: Option<Style>) -> CharFormat {
    let (effects, color, extra) = match style {
        Some(Style::Heading) => (1, TEXT_COLOR, 3),
        Some(Style::Strong) => (1, TEXT_COLOR, 0),
        Some(Style::Emphasis) => (2, TEXT_COLOR, 0),
        Some(Style::Marker) => (1, 0x00b9b9b9, 0),
        Some(Style::Code) => (0, 0x00978df5, 0),
        None => (0, TEXT_COLOR, 0),
    };
    let mut face = [0; 32];
    let name = wide("Consolas");
    face[..name.len()].copy_from_slice(&name);
    CharFormat {
        size: std::mem::size_of::<CharFormat>() as u32,
        mask: CFM_BOLD | CFM_ITALIC | CFM_COLOR | CFM_SIZE | CFM_FACE,
        effects,
        height: px * 1440 / dpi.max(96) as i32 + extra*15,
        offset: 0,
        color,
        charset: 1,
        pitch: 49,
        face,
    }
}

pub unsafe fn restyle(edit: HWND, px: i32) -> std::io::Result<()> {
    let source = text(edit, false)?;
    let spans = markdown::spans(&source);
    let doc = Document::obtain(edit)
        .ok_or_else(|| std::io::Error::other("Markdown formatting is unavailable."))?;
    // Syntax color changes must not consume Ctrl+Z or undo real edits.
    if !doc.undo(-9999995) {
        return Err(std::io::Error::other("Could not suspend formatting undo."));
    }
    doc.freeze(true);
    let mask = SendMessageW(edit, EM_GETEVENTMASK, 0, 0);
    SendMessageW(edit, EM_SETEVENTMASK, 0, 0);
    let modified = SendMessageW(edit, EM_GETMODIFY, 0, 0);
    let mut selection = Selection::default();
    let mut scroll = Point::default();
    SendMessageW(edit, EM_EXGETSEL, 0, &mut selection as *mut _ as LPARAM);
    SendMessageW(edit, EM_GETSCROLLPOS, 0, &mut scroll as *mut _ as LPARAM);
    let dpi = GetDpiForWindow(edit);
    let normal = format(px, dpi, None);
    SendMessageW(edit, EM_SETCHARFORMAT, 0, &normal as *const _ as LPARAM);
    SendMessageW(
        edit,
        EM_SETCHARFORMAT,
        SCF_ALL,
        &normal as *const _ as LPARAM,
    );
    for span in spans {
        let sel = Selection {
            start: span.start,
            end: span.end,
        };
        let css = format(px, dpi, Some(span.style));
        SendMessageW(edit, EM_EXSETSEL, 0, &sel as *const _ as LPARAM);
        SendMessageW(
            edit,
            EM_SETCHARFORMAT,
            SCF_SELECTION,
            &css as *const _ as LPARAM,
        );
    }
    SendMessageW(edit, EM_EXSETSEL, 0, &selection as *const _ as LPARAM);
    if selection.start == selection.end {
        // At a formatting boundary, a new keystroke uses the neutral font until the next pass.
        SendMessageW(
            edit,
            EM_SETCHARFORMAT,
            SCF_SELECTION,
            &normal as *const _ as LPARAM,
        );
    }
    SendMessageW(edit, EM_SETSCROLLPOS, 0, &scroll as *const _ as LPARAM);
    SendMessageW(edit, EM_SETMODIFY, modified as usize, 0);
    SendMessageW(edit, EM_SETEVENTMASK, 0, mask);
    doc.freeze(false);
    let resumed = doc.undo(-9999994);
    if !resumed {
        return Err(std::io::Error::other("Could not resume editing undo."));
    }
    Ok(())
}

pub unsafe fn clear_initial_undo(edit: HWND) {
    SendMessageW(edit, EM_EMPTYUNDOBUFFER, 0, 0);
}
pub unsafe fn paste_plain(edit: HWND) {
    SendMessageW(edit, 0x0440, 13, 0);
} // EM_PASTESPECIAL, CF_UNICODETEXT

#[cfg(test)]
pub unsafe fn selected_effects(edit: HWND, start: i32, end: i32) -> (u32, u32) {
    let sel = Selection { start, end };
    SendMessageW(edit, EM_EXSETSEL, 0, &sel as *const _ as LPARAM);
    let mut fmt: CharFormat = std::mem::zeroed();
    fmt.size = std::mem::size_of::<CharFormat>() as u32;
    SendMessageW(
        edit,
        EM_GETCHARFORMAT,
        SCF_SELECTION,
        &mut fmt as *mut _ as LPARAM,
    );
    (fmt.effects, fmt.color)
}
