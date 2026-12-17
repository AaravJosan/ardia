use std::sync::Arc;

use ardia_platform::{
    CallerApp, FrameOpError, HostCapabilities, HostWindowHandle, LogicalRect, OsKind,
    WindowGeometry, WindowRole,
};
use ardia_state::WindowId;
use ardia_ui::host::UtilityWindowKind;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};

use super::{
    CornerSample, KeyWindowOcclusion, MAX_FRAME_COORDINATE, gpui_window_handle,
    linux_corner_sample, state_geometry,
};
use crate::coordinator::AppCoordinator;

pub fn capabilities() -> HostCapabilities {
    HostCapabilities::for_os(OsKind::Linux)
}

fn window_handle_key(window: &gpui::Window) -> HostWindowHandle {
    let native = HasWindowHandle::window_handle(window)
        .ok()
        .and_then(|handle| match handle.as_raw() {
            RawWindowHandle::Xlib(xlib) => HostWindowHandle::new(xlib.window as usize),
            RawWindowHandle::Xcb(xcb) => HostWindowHandle::new(xcb.window.get() as usize),
            RawWindowHandle::Wayland(wayland) => {
                HostWindowHandle::from_ptr(wayland.surface.as_ptr())
            }
            _ => None,
        });
    native.unwrap_or_else(|| gpui_window_handle(window))
}

pub fn native_handle(coordinator: &AppCoordinator, window: &WindowId) -> Option<HostWindowHandle> {
    coordinator.store().snapshot().window(window.as_str())?;
    coordinator.registered_app_window(window)
}

pub fn geometry(coordinator: &AppCoordinator, window: &WindowId) -> Option<WindowGeometry> {
    let on_screen = coordinator.gpui_window(window).is_some()
        || coordinator.registered_app_window(window).is_some();
    if !on_screen {
        return None;
    }
    state_geometry(coordinator, window)
}

pub fn is_visible(coordinator: &AppCoordinator, window: &WindowId) -> bool {
    geometry(coordinator, window).is_some_and(|geometry| geometry.is_visible_on_screen())
}

pub fn set_frame(
    coordinator: &AppCoordinator,
    window: &WindowId,
    frame: LogicalRect,
) -> Result<WindowGeometry, FrameOpError> {
    let before = geometry(coordinator, window).ok_or(FrameOpError::NotOnScreen)?;
    if before.is_full_screen() {
        return Err(FrameOpError::FullScreen);
    }
    if !frame.is_usable(MAX_FRAME_COORDINATE) {
        return Err(FrameOpError::InvalidFrame);
    }
    Err(FrameOpError::Unsupported)
}

pub fn set_zoomed(
    coordinator: &AppCoordinator,
    window: &WindowId,
    _on: bool,
) -> Result<WindowGeometry, FrameOpError> {
    let before = geometry(coordinator, window).ok_or(FrameOpError::NotOnScreen)?;
    if before.is_full_screen() {
        return Err(FrameOpError::FullScreen);
    }
    Err(FrameOpError::Unsupported)
}

pub fn is_key_window(coordinator: &AppCoordinator, window: &WindowId) -> Option<bool> {
    geometry(coordinator, window).map(|geometry| geometry.is_key())
}

pub fn key_window_occlusion() -> Option<KeyWindowOcclusion> {
    None
}

pub fn corner_sample(window: &gpui::Window) -> Option<CornerSample> {
    Some(linux_corner_sample(
        window_handle_key(window),
        window.is_fullscreen(),
        window.is_maximized(),
        window.window_decorations(),
    ))
}

pub fn request_hidden_frame(_window: &mut gpui::Window) {}

pub fn keep_above_other_apps(window: &mut gpui::Window) -> bool {
    window.set_keep_on_top(true)
}

pub fn toggle_keep_on_top(window: &mut gpui::Window) -> Option<bool> {
    let on = !window.is_kept_on_top();
    window.set_keep_on_top(on).then_some(on)
}

pub fn floats_above_other_apps(window: &mut gpui::Window) -> bool {
    window.is_kept_on_top()
}

pub fn settle_utility_level(window: &mut gpui::Window, kind: UtilityWindowKind, floating: bool) {
    if let Some(on) =
        crate::window_roles::utility_keeps_on_top(kind, window.is_kept_on_top(), floating)
    {
        window.set_keep_on_top(on);
    }
}

pub fn set_window_role(_handle: HostWindowHandle, _role: WindowRole) {}

pub fn set_window_accessibility_title(_handle: HostWindowHandle) {}

pub fn accessibility_title(_handle: HostWindowHandle) -> Option<String> {
    None
}

pub fn accessibility_subrole(_handle: HostWindowHandle) -> Option<String> {
    None
}

pub fn caller_app_for_link(_sent_by: Option<&str>) -> Option<CallerApp> {
    None
}

pub fn handoff_install(_coordinator: &Arc<AppCoordinator>) {}

pub fn handoff_opened(_window: &WindowId, _link_from: Option<&crate::little_handoff::LinkReturn>) {}

pub fn handoff_close_asked(_coordinator: &AppCoordinator, _window: &WindowId) {}

pub fn handoff_close_cancelled(_window: &WindowId) {}

pub fn handoff_closed(_window: &WindowId) {}

pub fn handoff_disarm(_window: &WindowId) {}

pub fn handoff_app_link_opened_from(_tab: Option<ardia_state::TabId>) {}
