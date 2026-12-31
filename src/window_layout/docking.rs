//! Docking placement, gesture and settings contract. No Win32 or file writes.
//! The native caller owns monitor selection, DPI metrics and atomic persistence.
use super::{scale_dimension, Bounds};

pub const FILE: &str = "docking.txt";
const VERSION: &str = "traypad-docking-v1";
pub const MAX_SETTING_BYTES: usize = 256;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    Left,
    Center,
    #[default]
    Right,
    Floating,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FloatingPlacement {
    pub expanded: Bounds,
    pub dpi: u32,
}

impl FloatingPlacement {
    fn sane(self) -> bool {
        self.expanded.sane() && (96..=960).contains(&self.dpi)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Preference {
    pub mode: Mode,
    /// Retained when docked; never save transient rolled/minimized dimensions.
    pub floating: Option<FloatingPlacement>,
}

impl Preference {
    fn sane(self) -> bool {
        self.floating.is_none_or(FloatingPlacement::sane)
            && (self.mode != Mode::Floating || self.floating.is_some())
    }

    /// Record a committed expanded floating placement. A native caller must
    /// first know that the actual SetWindowPos succeeded; this does not move it.
    pub fn remember_floating(self, value: FloatingPlacement) -> Option<Self> {
        (self.sane() && self.mode == Mode::Floating && value.sane()).then_some(Self {
            mode: Mode::Floating,
            floating: Some(value),
        })
    }

    /// Dock selections keep the remembered floating placement.
    pub fn dock(self, mode: Mode) -> Option<Self> {
        (self.sane() && mode != Mode::Floating).then_some(Self { mode, ..self })
    }

    /// The return rectangle must be shown unchanged at transition time.
    /// If rolled, preserve the visible strip and use its origin and the
    /// prior expanded height when the window is explicitly restored.
    pub fn undock(
        self,
        visible: Bounds,
        expanded: Bounds,
        dpi: u32,
    ) -> Option<(Self, Bounds)> {
        if !self.sane()
            || self.mode == Mode::Floating
            || !visible.sane()
            || !expanded.sane()
            || visible.width != expanded.width
            || visible.height > expanded.height
        {
            return None;
        }
        let placement = FloatingPlacement {
            expanded: Bounds {
                x: visible.x,
                y: visible.y,
                ..expanded
            },
            dpi,
        };
        placement.sane().then_some((
            Self {
                mode: Mode::Floating,
                floating: Some(placement),
            },
            visible,
        ))
    }
}

/// Bounds on one selected work area, not the monitor's raw full-screen area.
/// Never subtract the taskbar again. The caller supplies current DPI-scaled
/// minimum sizes; undersized work areas take precedence.
fn fit_dimensions(
    width: i32,
    height: i32,
    work: Bounds,
    min_width: i32,
    min_height: i32,
) -> Option<(i32, i32)> {
    if !work.sane()
        || !(1..=32768).contains(&min_width)
        || !(1..=32768).contains(&min_height)
    {
        return None;
    }
    let width = width.clamp(min_width.min(work.width), work.width);
    let height = height.clamp(min_height.min(work.height), work.height);
    Some((width, height))
}

/// Docked expanded bounds. Center always derives from the actual work area,
/// with a one-pixel left bias at odd remainders, never from a previous x.
pub fn dock_bounds(
    mode: Mode,
    width: i32,
    height: i32,
    work: Bounds,
    minimum: (i32, i32),
) -> Option<Bounds> {
    let (width, height) = fit_dimensions(width, height, work, minimum.0, minimum.1)?;
    let x = match mode {
        Mode::Left => work.x,
        Mode::Center => work.x + (work.width - width) / 2,
        Mode::Right => work.x + work.width - width,
        Mode::Floating => return None,
    };
    let bounds = Bounds {
        x,
        y: work.y + work.height - height,
        width,
        height,
    };
    bounds.sane().then_some(bounds)
}

/// Floating positions are not dock anchors. Apply only for an explicit
/// restoration, monitor/work-area recovery or committed floating change.
/// A valid in-area same-DPI position is unchanged, including negative x/y.
/// For WM_DPICHANGED, the native caller should first use its suggested
/// rectangle once; this function is not a replacement for that event.
pub fn recover_floating(
    placement: FloatingPlacement,
    work: Bounds,
    target_dpi: u32,
    minimum: (i32, i32),
) -> Option<FloatingPlacement> {
    if !placement.sane() || !(96..=960).contains(&target_dpi) {
        return None;
    }
    let (width, height) = fit_dimensions(
        scale_dimension(placement.expanded.width, placement.dpi, target_dpi),
        scale_dimension(placement.expanded.height, placement.dpi, target_dpi),
        work,
        minimum.0,
        minimum.1,
    )?;
    let bounds = Bounds {
        x: placement.expanded.x.clamp(work.x, work.x + work.width - width),
        y: placement.expanded.y.clamp(work.y, work.y + work.height - height),
        width,
        height,
    };
    bounds.sane().then_some(FloatingPlacement {
        expanded: bounds,
        dpi: target_dpi,
    })
}

/// Docking reanchor only. None means leave a floating window unchanged;
/// a caller must not treat it as a request to run the legacy right anchor.
pub fn reanchor(
    mode: Mode,
    expanded: Bounds,
    work: Bounds,
    minimum: (i32, i32),
) -> Option<Bounds> {
    if !expanded.sane() {
        return None;
    }
    dock_bounds(mode, expanded.width, expanded.height, work, minimum)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Region {
    Outside,
    Button,
    TopBar,
    BottomResize,
    LeftResize,
    RightResize,
    Body,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gesture {
    Drag,
    DoubleClick,
    ContextClick,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Ignore,
    Move,
    ResizeTop,
    ResizeBottom,
    ResizeLeft,
    ResizeRight,
    ResizeCenteredLeft,
    ResizeCenteredRight,
    ToggleRoll,
    OpenAccent,
}

/// Classify client-space hit regions independently from gestures. Button
/// geometry is confirmed by the native caller. Top bar takes priority over
/// other strips; rolled windows have only the top bar and buttons.
pub fn hit_region(
    mode: Mode,
    rolled: bool,
    client: (i32, i32),
    point: (i32, i32),
    edge: i32,
    top: i32,
    button: bool,
) -> Region {
    let (width, height) = client;
    let (x, y) = point;
    if width <= 0 || height <= 0 || x < 0 || y < 0 || x >= width || y >= height {
        return Region::Outside;
    }
    if button {
        return Region::Button;
    }
    if y < top.clamp(0, height) {
        return Region::TopBar;
    }
    if rolled {
        return Region::Body;
    }
    let horizontal_edge = edge.clamp(0, width / 2);
    if mode == Mode::Floating && y >= height - edge.clamp(0, height / 2) {
        return Region::BottomResize;
    }
    if matches!(mode, Mode::Right | Mode::Center | Mode::Floating) && x < horizontal_edge {
        return Region::LeftResize;
    }
    if matches!(mode, Mode::Left | Mode::Center | Mode::Floating) && x >= width - horizontal_edge {
        return Region::RightResize;
    }
    Region::Body
}

/// A lower edge cannot open the accent picker or roll the window. A
/// double-click after a drag is suppressed; the caller supplies drag history.
pub fn pointer_action(
    mode: Mode,
    rolled: bool,
    region: Region,
    gesture: Gesture,
    moved: bool,
) -> Action {
    match (region, gesture) {
        (Region::TopBar, Gesture::DoubleClick) if !moved => Action::ToggleRoll,
        (Region::TopBar, Gesture::ContextClick) if !moved => Action::OpenAccent,
        (Region::TopBar, Gesture::Drag) if mode == Mode::Floating => Action::Move,
        (Region::TopBar, Gesture::Drag) if !rolled => Action::ResizeTop,
        (Region::BottomResize, Gesture::Drag) if !rolled && mode == Mode::Floating => {
            Action::ResizeBottom
        }
        (Region::LeftResize, Gesture::Drag) if !rolled && mode == Mode::Center => {
            Action::ResizeCenteredLeft
        }
        (Region::RightResize, Gesture::Drag) if !rolled && mode == Mode::Center => {
            Action::ResizeCenteredRight
        }
        (Region::LeftResize, Gesture::Drag)
            if !rolled && matches!(mode, Mode::Right | Mode::Floating) =>
        {
            Action::ResizeLeft
        }
        (Region::RightResize, Gesture::Drag)
            if !rolled && matches!(mode, Mode::Left | Mode::Floating) =>
        {
            Action::ResizeRight
        }
        _ => Action::Ignore,
    }
}

/// Thresholds come from GetSystemMetricsForDpi. Preserve the existing
/// inclusive threshold policy (minimum three pixels), but use both axes
/// for moving and only the relevant axis for sizing.
pub fn drag_started(action: Action, origin: (i32, i32), cursor: (i32, i32),
                    thresholds: (i32, i32)) -> bool {
    let dx = (i64::from(cursor.0) - i64::from(origin.0)).abs();
    let dy = (i64::from(cursor.1) - i64::from(origin.1)).abs();
    let x = dx >= i64::from(thresholds.0.max(3));
    let y = dy >= i64::from(thresholds.1.max(3));
    match action {
        Action::Move => x || y,
        Action::ResizeTop | Action::ResizeBottom => y,
        Action::ResizeLeft | Action::ResizeRight
        | Action::ResizeCenteredLeft | Action::ResizeCenteredRight => x,
        _ => false,
    }
}

/// Compute docked resizing from the initial expanded bounds and cursor
/// delta; no incremental rounding accumulates. A center edge changes full
/// width by twice its cursor displacement.
pub fn resize_docked(
    mode: Mode,
    action: Action,
    initial: Bounds,
    dx: i32,
    dy: i32,
    work: Bounds,
    minimum: (i32, i32),
) -> Option<Bounds> {
    if !initial.sane() {
        return None;
    }
    let w = i64::from(initial.width);
    let h = i64::from(initial.height);
    let x = i64::from(dx);
    let y = i64::from(dy);
    let (width, height) = match (mode, action) {
        (Mode::Left | Mode::Center | Mode::Right, Action::ResizeTop) => (w, h - y),
        (Mode::Left, Action::ResizeRight) => (w + x, h),
        (Mode::Right, Action::ResizeLeft) => (w - x, h),
        (Mode::Center, Action::ResizeCenteredLeft) => (w - 2 * x, h),
        (Mode::Center, Action::ResizeCenteredRight) => (w + 2 * x, h),
        _ => return None,
    };
    dock_bounds(
        mode,
        width.clamp(1, 32768) as i32,
        height.clamp(1, 32768) as i32,
        work,
        minimum,
    )
}

/// Translate the remembered expanded origin by a drag delta. Do not clamp
/// during the drag: that would pin the pointer at a work-area edge and block
/// travel to another monitor. The native caller applies monitor recovery
/// explicitly at completion, using actual current DPI and the chosen monitor.
/// Rolled drag uses the same translation and retains expanded dimensions.
pub fn move_floating(
    placement: FloatingPlacement,
    dx: i32,
    dy: i32,
) -> Option<FloatingPlacement> {
    if !placement.sane() {
        return None;
    }
    let expanded = Bounds {
        x: placement.expanded.x.checked_add(dx)?,
        y: placement.expanded.y.checked_add(dy)?,
        ..placement.expanded
    };
    expanded.sane().then_some(FloatingPlacement { expanded, ..placement })
}

/// Keyboard commands request a size, not a particular drag edge. Keep the
/// right and top edges when possible, using space on the other side if needed.
pub fn resize_by_key(
    initial: Bounds,
    dw: i32,
    dh: i32,
    work: Bounds,
    minimum: (i32, i32),
) -> Option<Bounds> {
    if !initial.sane() {
        return None;
    }
    let (width, height) = fit_dimensions(
        initial.width.saturating_add(dw),
        initial.height.saturating_add(dh),
        work,
        minimum.0,
        minimum.1,
    )?;
    let resized = Bounds {
        x: (initial.x + initial.width - width).clamp(work.x, work.x + work.width - width),
        y: initial.y.clamp(work.y, work.y + work.height - height),
        width,
        height,
    };
    resized.sane().then_some(resized)
}

/// Floating resize from a recovered same-monitor placement, retaining the
/// opposite horizontal edge or the top edge. If the prior rectangle is
/// outside the chosen work area, recover first and restart the drag.
pub fn resize_floating(
    placement: FloatingPlacement,
    action: Action,
    dx: i32,
    dy: i32,
    work: Bounds,
    minimum: (i32, i32),
) -> Option<FloatingPlacement> {
    if !placement.sane() {
        return None;
    }
    let b = placement.expanded;
    if fit_dimensions(b.width, b.height, work, minimum.0, minimum.1)? != (b.width, b.height) {
        return None;
    }
    let work_right = work.x + work.width;
    let work_bottom = work.y + work.height;
    let right = b.x + b.width;
    let bottom = b.y + b.height;
    if b.x < work.x || b.y < work.y || right > work_right || bottom > work_bottom {
        return None;
    }
    let expanded = match action {
        Action::ResizeLeft => {
            let available = right - work.x;
            let width = (i64::from(b.width) - i64::from(dx))
                .clamp(i64::from(minimum.0.min(available)), i64::from(available)) as i32;
            Bounds { x: right - width, width, ..b }
        }
        Action::ResizeRight => {
            let available = work_right - b.x;
            let width = (i64::from(b.width) + i64::from(dx))
                .clamp(i64::from(minimum.0.min(available)), i64::from(available)) as i32;
            Bounds { width, ..b }
        }
        Action::ResizeBottom => {
            let available = work_bottom - b.y;
            let height = (i64::from(b.height) + i64::from(dy))
                .clamp(i64::from(minimum.1.min(available)), i64::from(available)) as i32;
            Bounds { height, ..b }
        }
        _ => return None,
    };
    expanded.sane().then_some(FloatingPlacement { expanded, ..placement })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stored {
    Missing,
    Valid(Preference),
    Invalid,
    Unsupported,
}

impl Stored {
    pub fn effective(self) -> Preference {
        match self {
            Self::Valid(value) => value,
            _ => Preference::default(),
        }
    }
}

/// Strict companion schema, intentionally separate from existing window.txt.
/// Native persistence must read no more than MAX_SETTING_BYTES + 1 bytes
/// before calling this parser, distinguish I/O failure from Missing, and not
/// rewrite invalid or unknown versions.
pub fn decode(text: Option<&[u8]>) -> Stored {
    let Some(bytes) = text else {
        return Stored::Missing;
    };
    if bytes.len() > MAX_SETTING_BYTES {
        return Stored::Invalid;
    }
    let Ok(text) = std::str::from_utf8(bytes) else {
        return Stored::Invalid;
    };
    let mut fields = text.split_whitespace();
    let Some(version) = fields.next() else {
        return Stored::Invalid;
    };
    if version != VERSION {
        return if version.starts_with("traypad-docking-") {
            Stored::Unsupported
        } else {
            Stored::Invalid
        };
    }
    let mode = match fields.next() {
        Some("left") => Mode::Left,
        Some("center") => Mode::Center,
        Some("right") => Mode::Right,
        Some("floating") => Mode::Floating,
        _ => return Stored::Invalid,
    };
    let floating = match fields.next() {
        Some("none") => None,
        Some("expanded") => {
            // Keep the bounded strict parsing in a closure using ?.
            let mut read = || -> Option<FloatingPlacement> {
                Some(FloatingPlacement {
                    expanded: Bounds {
                        x: fields.next()?.parse().ok()?,
                        y: fields.next()?.parse().ok()?,
                        width: fields.next()?.parse().ok()?,
                        height: fields.next()?.parse().ok()?,
                    },
                    dpi: fields.next()?.parse().ok()?,
                })
            };
            let Some(value) = read() else {
                return Stored::Invalid;
            };
            Some(value)
        }
        _ => return Stored::Invalid,
    };
    let result = Preference { mode, floating };
    if fields.next().is_none() && result.sane() {
        Stored::Valid(result)
    } else {
        Stored::Invalid
    }
}

/// Produce validated bytes only for a missing or recognized companion file.
/// The caller must compare the current generation before atomic commit.
/// A failed save may not replace either the companion or legacy window.txt.
pub fn encode(existing: Stored, value: Preference) -> Option<String> {
    if !matches!(existing, Stored::Missing | Stored::Valid(_)) || !value.sane() {
        return None;
    }
    let mode = match value.mode {
        Mode::Left => "left",
        Mode::Center => "center",
        Mode::Right => "right",
        Mode::Floating => "floating",
    };
    let placement = match value.floating {
        None => "none".to_owned(),
        Some(FloatingPlacement { expanded: b, dpi }) => {
            format!("expanded {} {} {} {} {}", b.x, b.y, b.width, b.height, dpi)
        }
    };
    Some(format!("{VERSION} {mode} {placement}\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    const WORK: Bounds = Bounds {
        x: -1600,
        y: -340,
        width: 1601,
        height: 840,
    };
    const MIN: (i32, i32) = (240, 160);

    fn bounds(x: i32, y: i32, width: i32, height: i32) -> Bounds {
        Bounds { x, y, width, height }
    }

    #[test]
    fn dock_right_keeps_legacy_default_and_all_anchors_respect_work_area() {
        assert_eq!(Preference::default().mode, Mode::Right);
        assert_eq!(
            dock_bounds(Mode::Right, 601, 500, WORK, MIN),
            Some(super::super::fit_size(601, 500, WORK, MIN.0, MIN.1))
        );
        assert_eq!(
            dock_bounds(Mode::Left, 601, 500, WORK, MIN),
            Some(bounds(-1600, 0, 601, 500))
        );
        assert_eq!(
            dock_bounds(Mode::Center, 601, 500, WORK, MIN),
            Some(bounds(-1100, 0, 601, 500))
        );
        let tiny = bounds(5, 8, 100, 80);
        for mode in [Mode::Left, Mode::Center, Mode::Right] {
            assert_eq!(dock_bounds(mode, 1000, 800, tiny, MIN), Some(tiny));
        }
        assert_eq!(dock_bounds(Mode::Floating, 600, 500, WORK, MIN), None);
        assert_eq!(dock_bounds(Mode::Right, 600, 500, bounds(0, 0, 0, 100), MIN), None);
        assert_eq!(dock_bounds(Mode::Right, 600, 500, WORK, (0, 1)), None);
    }

    #[test]
    fn dock_resize_keeps_selected_anchor_and_center_does_not_drift() {
        let left = dock_bounds(Mode::Left, 601, 500, WORK, MIN).unwrap();
        let right = dock_bounds(Mode::Right, 601, 500, WORK, MIN).unwrap();
        let center = dock_bounds(Mode::Center, 601, 500, WORK, MIN).unwrap();
        let a = resize_docked(Mode::Left, Action::ResizeRight, left, 50, 0, WORK, MIN).unwrap();
        let b = resize_docked(Mode::Right, Action::ResizeLeft, right, -50, 0, WORK, MIN).unwrap();
        assert_eq!((a.x, a.width), (WORK.x, 651));
        assert_eq!((b.x+b.width, b.width), (WORK.x+WORK.width, 651));
        let c = resize_docked(Mode::Center, Action::ResizeCenteredRight, center, 25, 0, WORK, MIN).unwrap();
        assert_eq!((c.x, c.width), (-1125, 651));
        let d = resize_docked(Mode::Center, Action::ResizeCenteredLeft, c, 25, 0, WORK, MIN).unwrap();
        assert_eq!(d, center);
        let even_width = dock_bounds(Mode::Center, 600, 500, WORK, MIN).unwrap();
        assert_eq!(even_width.x, -1100); // odd remainder leaves one extra right pixel
        assert_eq!(reanchor(Mode::Center, even_width, WORK, MIN), Some(even_width));
        let tall = resize_docked(Mode::Center, Action::ResizeTop, center, 0, -25, WORK, MIN).unwrap();
        assert_eq!((tall.y + tall.height, tall.height), (500, 525));
        let min = resize_docked(Mode::Center, Action::ResizeCenteredLeft, center, i32::MAX, 0, WORK, MIN).unwrap();
        assert_eq!(min.width, MIN.0);
        assert_eq!(resize_docked(Mode::Right, Action::ResizeRight, right, 50, 0, WORK, MIN), None);
    }

    #[test]
    fn keyboard_growth_after_undock_uses_available_space() {
        for mode in [Mode::Left, Mode::Center, Mode::Right] {
            let b = dock_bounds(mode, 601, 500, WORK, MIN).unwrap();
            let taller = resize_by_key(b, 0, 24, WORK, MIN).unwrap();
            assert_eq!(taller, bounds(b.x, b.y - 24, 601, 524));
            let wider = resize_by_key(b, 24, 0, WORK, MIN).unwrap();
            assert_eq!(wider, bounds((b.x - 24).max(WORK.x), b.y, 625, 500));
        }
        let b = bounds(-800, -200, 600, 400);
        assert_eq!(resize_by_key(b, -16, 0, WORK, MIN), Some(bounds(-784, -200, 584, 400)));
        assert_eq!(resize_by_key(b, 0, 16, WORK, MIN), Some(bounds(-800, -200, 600, 416)));
        assert_eq!(resize_by_key(WORK, 32, 0, WORK, MIN), Some(WORK));
        let tiny = bounds(-100, 0, 100, 100);
        assert_eq!(resize_by_key(tiny, 0, -16, tiny, MIN), Some(tiny));
    }

    #[test]
    fn undock_no_jump_preserves_expanded_size_when_rolled() {
        let expanded = dock_bounds(Mode::Right, 601, 500, WORK, MIN).unwrap();
        let state = Preference::default();
        let (floating, actual) = state.undock(expanded, expanded, 96).unwrap();
        assert_eq!(actual, expanded);
        assert_eq!(floating.floating.unwrap().expanded, expanded);
        assert_eq!(reanchor(floating.mode, expanded, WORK, MIN), None);
        assert_eq!(floating.undock(expanded, expanded, 96), None);

        let rolled = Bounds { y: 476, height: 24, ..expanded };
        let (floating, actual) = state.undock(rolled, expanded, 144).unwrap();
        assert_eq!(actual, rolled);
        assert_eq!(floating.floating.unwrap().expanded, bounds(rolled.x, rolled.y, 601, 500));
        let restored = recover_floating(floating.floating.unwrap(), WORK, 144, MIN).unwrap();
        assert_eq!(restored.expanded, expanded);
        let center = floating.dock(Mode::Center).unwrap();
        assert_eq!(center.floating, floating.floating);
        assert_eq!(center.mode, Mode::Center);
        assert_eq!(center.dock(Mode::Floating), None);
        assert_eq!(state.undock(bounds(1, 1, 600, 24), expanded, 96), None);
        assert_eq!(state.undock(expanded, expanded, 0), None);
    }

    #[test]
    fn floating_recovery_scales_size_not_global_origin_and_clamps_disconnected_display() {
        let original = FloatingPlacement { expanded: bounds(-1400, -200, 500, 300), dpi: 96 };
        assert_eq!(recover_floating(original, WORK, 96, MIN), Some(original));
        let target = recover_floating(original, WORK, 144, (360, 240)).unwrap();
        assert_eq!(target, FloatingPlacement { expanded: bounds(-1400, -200, 750, 450), dpi: 144 });
        let primary = bounds(0, 0, 800, 456);
        let recovered = recover_floating(target, primary, 96, MIN).unwrap();
        assert_eq!(recovered.expanded, bounds(0, 0, 500, 300));
        let oversized = FloatingPlacement { expanded: bounds(1860, -1500, 999, 659), dpi: 96 };
        assert_eq!(recover_floating(oversized, primary, 96, MIN).unwrap().expanded, primary);
        assert_eq!(recover_floating(original, primary, 0, MIN), None);
    }

    #[test]
    fn floating_move_crosses_monitor_boundary_and_resize_preserves_fixed_edge() {
        let initial = FloatingPlacement { expanded: bounds(-800, -200, 600, 400), dpi: 96 };
        let moved = move_floating(initial, 1000, 340).unwrap();
        assert_eq!(moved.expanded, bounds(200, 140, 600, 400));
        let primary = bounds(0, 0, 1920, 1040);
        assert_eq!(recover_floating(moved, primary, 96, MIN), Some(moved));
        assert_eq!(move_floating(initial, i32::MIN, 0), None);
        let mode = Preference { mode: Mode::Floating, floating: Some(initial) };
        assert_eq!(mode.remember_floating(moved).unwrap().floating, Some(moved));
        assert_eq!(Preference::default().remember_floating(moved), None);
        let left = resize_floating(initial, Action::ResizeLeft, -70, 0, WORK, MIN).unwrap();
        assert_eq!(left.expanded, bounds(-870, -200, 670, 400));
        let right = resize_floating(initial, Action::ResizeRight, 70, 0, WORK, MIN).unwrap();
        assert_eq!(right.expanded, bounds(-800, -200, 670, 400));
        let bottom = resize_floating(initial, Action::ResizeBottom, 0, 70, WORK, MIN).unwrap();
        assert_eq!(bottom.expanded, bounds(-800, -200, 600, 470));
        let small = resize_floating(initial, Action::ResizeLeft, i32::MAX, 0, WORK, MIN).unwrap();
        assert_eq!(small.expanded, bounds(-440, -200, 240, 400));
        let large = resize_floating(initial, Action::ResizeRight, i32::MAX, 0, WORK, MIN).unwrap();
        assert_eq!(large.expanded.x + large.expanded.width, WORK.x + WORK.width);
        assert_eq!(resize_floating(initial, Action::ResizeTop, 0, 50, WORK, MIN), None);
        assert_eq!(resize_floating(moved, Action::ResizeRight, 50, 0, WORK, MIN), None);
    }

    #[test]
    fn hit_regions_and_gestures_are_distinct_and_roll_safe() {
        let hit = |mode, rolled, point, button| hit_region(mode, rolled, (600, 400), point, 8, 24, button);
        for mode in [Mode::Left, Mode::Center, Mode::Right, Mode::Floating] {
            assert_eq!(hit(mode, false, (10, 10), false), Region::TopBar);
            assert_eq!(hit(mode, true, (590, 10), true), Region::Button);
            assert_eq!(hit(mode, false, (-1, 10), false), Region::Outside);
            assert_eq!(hit(mode, true, (1, 100), false), Region::Body);
            assert_eq!(pointer_action(mode, false, Region::TopBar, Gesture::DoubleClick, false), Action::ToggleRoll);
            assert_eq!(pointer_action(mode, false, Region::TopBar, Gesture::DoubleClick, true), Action::Ignore);
            assert_eq!(pointer_action(mode, false, Region::TopBar, Gesture::ContextClick, false), Action::OpenAccent);
            assert_eq!(pointer_action(mode, false, Region::BottomResize, Gesture::ContextClick, false), Action::Ignore);
            assert_eq!(pointer_action(mode, false, Region::BottomResize, Gesture::DoubleClick, false), Action::Ignore);
            assert_eq!(pointer_action(mode, true, Region::Button, Gesture::Drag, false), Action::Ignore);
        }
        assert_eq!(hit(Mode::Left, false, (599, 100), false), Region::RightResize);
        assert_eq!(hit(Mode::Left, false, (1, 100), false), Region::Body);
        assert_eq!(hit(Mode::Right, false, (1, 100), false), Region::LeftResize);
        assert_eq!(hit(Mode::Right, false, (599, 100), false), Region::Body);
        assert_eq!(hit(Mode::Center, false, (599, 100), false), Region::RightResize);
        assert_eq!(hit(Mode::Center, false, (1, 100), false), Region::LeftResize);
        assert_eq!(hit(Mode::Floating, false, (1, 399), false), Region::BottomResize);
        assert_eq!(hit(Mode::Right, false, (300, 399), false), Region::Body);
        assert_eq!(pointer_action(Mode::Floating, false, Region::TopBar, Gesture::Drag, false), Action::Move);
        assert_eq!(pointer_action(Mode::Floating, true, Region::TopBar, Gesture::Drag, false), Action::Move);
        assert_eq!(pointer_action(Mode::Floating, false, Region::BottomResize, Gesture::Drag, false), Action::ResizeBottom);
        assert_eq!(pointer_action(Mode::Right, false, Region::TopBar, Gesture::Drag, false), Action::ResizeTop);
        assert_eq!(pointer_action(Mode::Right, true, Region::TopBar, Gesture::Drag, false), Action::Ignore);
        assert_eq!(pointer_action(Mode::Center, false, Region::LeftResize, Gesture::Drag, false), Action::ResizeCenteredLeft);
        assert_eq!(pointer_action(Mode::Center, false, Region::RightResize, Gesture::Drag, false), Action::ResizeCenteredRight);
        assert_eq!(pointer_action(Mode::Right, false, Region::LeftResize, Gesture::Drag, false), Action::ResizeLeft);
        assert_eq!(pointer_action(Mode::Left, false, Region::RightResize, Gesture::Drag, false), Action::ResizeRight);
    }

    #[test]
    fn drag_threshold_is_axis_specific_or_two_axis_for_floating_move() {
        assert!(!drag_started(Action::Move, (0, 0), (3, -4), (4, 5)));
        assert!(drag_started(Action::Move, (0, 0), (4, 0), (4, 5)));
        assert!(drag_started(Action::Move, (0, 0), (0, -5), (4, 5)));
        assert!(!drag_started(Action::ResizeTop, (0, 0), (20, 4), (4, 5)));
        assert!(drag_started(Action::ResizeTop, (0, 0), (0, 5), (4, 5)));
        assert!(!drag_started(Action::ResizeCenteredLeft, (0, 0), (3, 20), (4, 5)));
        assert!(drag_started(Action::ResizeCenteredLeft, (0, 0), (4, 0), (4, 5)));
        assert!(drag_started(Action::Move, (i32::MIN, 0), (i32::MAX, 0), (4, 5)));
        assert!(!drag_started(Action::Ignore, (0, 0), (99, 99), (4, 5)));
    }

    #[test]
    fn companion_round_trip_preserves_remembered_floating_and_legacy_default() {
        assert_ne!(FILE, super::super::FILE);
        assert_eq!(decode(None).effective(), Preference::default());
        assert_eq!(decode(Some(b"traypad-docking-v1 right none")), Stored::Valid(Preference::default()));
        let expanded = FloatingPlacement { expanded: bounds(-1200, -250, 700, 400), dpi: 175 };
        for mode in [Mode::Left, Mode::Center, Mode::Right, Mode::Floating] {
            let value = Preference { mode, floating: Some(expanded) };
            let encoded = encode(Stored::Missing, value).unwrap();
            assert!(encoded.len() <= MAX_SETTING_BYTES);
            assert_eq!(decode(Some(encoded.as_bytes())), Stored::Valid(value));
            let subsequent = encode(Stored::Valid(value), Preference::default()).unwrap();
            assert_eq!(decode(Some(subsequent.as_bytes())), Stored::Valid(Preference::default()));
        }
    }

    #[test]
    fn invalid_and_unknown_preferences_fail_closed_without_overwrite_authority() {
        let malformed: &[&[u8]] = &[
            b"",
            b"traypad-window-v2 0 0 700 400 96",
            b"traypad-docking-v1 mixed none",
            b"traypad-docking-v1 floating none",
            b"traypad-docking-v1 center expanded 0 0 0 400 96",
            b"traypad-docking-v1 right expanded 0 0 700 400 95",
            b"traypad-docking-v1 left expanded 1000001 0 700 400 96",
            b"traypad-docking-v1 right none trailing",
            b"traypad-docking-v1 right expanded 0 0 700",
            &[0xff, 0xfe],
        ];
        for bytes in malformed {
            let stored = decode(Some(bytes));
            assert_eq!(stored, Stored::Invalid);
            assert_eq!(stored.effective(), Preference::default());
            assert_eq!(encode(stored, Preference::default()), None);
        }
        let oversized = vec![b' '; MAX_SETTING_BYTES + 1];
        assert_eq!(decode(Some(&oversized)), Stored::Invalid);
        let future = decode(Some(b"traypad-docking-v2 preserve unknown fields"));
        assert_eq!(future, Stored::Unsupported);
        assert_eq!(future.effective(), Preference::default());
        assert_eq!(encode(future, Preference::default()), None);
        assert_eq!(encode(Stored::Missing, Preference { mode: Mode::Floating, floating: None }), None);
    }
}
