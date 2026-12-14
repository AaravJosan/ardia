use super::Frame;

pub fn menu_bar_between(screen: Frame, visible: Frame) -> f64 {
    (screen.max_y - visible.max_y).max(0.0)
}

#[cfg(target_os = "macos")]
pub fn pointer_in_window(window: &gpui::Window) -> Option<[f32; 2]> {
    use objc2::{class, msg_send};
    use objc2_foundation::NSPoint;

    use super::mac::{shown, window_frame, window_number, window_with_number};
    use super::root_point;

    let ns_window = window_with_number(window_number(window)?)?;
    if !shown(&ns_window) {
        return None;
    }
    let point: NSPoint = unsafe { msg_send![class!(NSEvent), mouseLocation] };
    Some(root_point(point.x, point.y, window_frame(&ns_window)))
}

#[cfg(target_os = "macos")]
pub fn menu_bar_height(window: &gpui::Window) -> f32 {
    use objc2::msg_send;
    use objc2::rc::Retained;
    use objc2::runtime::AnyObject;

    use super::mac::{frame_of, window_number, window_with_number};

    let Some(ns_window) = window_number(window).and_then(window_with_number) else {
        return 0.0;
    };
    let screen: Option<Retained<AnyObject>> = unsafe { msg_send![&*ns_window, screen] };
    screen.map_or(0.0, |screen| {
        menu_bar_between(
            frame_of(unsafe { msg_send![&*screen, frame] }),
            frame_of(unsafe { msg_send![&*screen, visibleFrame] }),
        ) as f32
    })
}

#[cfg(not(target_os = "macos"))]
pub fn pointer_in_window(_window: &gpui::Window) -> Option<[f32; 2]> {
    None
}

#[cfg(not(target_os = "macos"))]
pub fn menu_bar_height(_window: &gpui::Window) -> f32 {
    0.0
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: Frame = Frame {
        min_x: 0.0,
        min_y: 0.0,
        max_x: 1512.0,
        max_y: 982.0,
    };

    #[test]
    fn the_menu_bar_is_what_the_visible_frame_leaves_at_the_top_of_the_screen() {
        let under_notch_bar = Frame {
            max_y: SCREEN.max_y - 37.0,
            ..SCREEN
        };
        assert_eq!(menu_bar_between(SCREEN, under_notch_bar), 37.0);
        assert_eq!(menu_bar_between(SCREEN, SCREEN), 0.0);
        let past_the_screen = Frame {
            max_y: SCREEN.max_y + 5.0,
            ..SCREEN
        };
        assert_eq!(menu_bar_between(SCREEN, past_the_screen), 0.0);
    }
}
