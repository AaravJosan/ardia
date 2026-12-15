use ardia_state::shortcuts::Platform;
use gpui::{App, MouseDownEvent, Window};

pub fn desktop_owns_titlebar_menu(
    platform: Platform,
    titled_by_desktop: bool,
    full_screen: bool,
    supports_menu: bool,
) -> bool {
    platform == Platform::Linux && supports_menu && !titled_by_desktop && !full_screen
}

pub fn show(event: &MouseDownEvent, window: &mut Window, cx: &mut App) -> bool {
    if !desktop_owns_titlebar_menu(
        Platform::current(),
        crate::window::caption_buttons::titled_by_desktop(window),
        window.is_fullscreen(),
        window.window_controls().window_menu,
    ) {
        return false;
    }
    cx.stop_propagation();
    window.show_window_menu(event.position);
    true
}

pub fn toolbar(upper: bool) -> gpui::Div {
    use gpui::{InteractiveElement, MouseButton, div};
    let bar = super::window_drag(div());
    if !upper {
        return bar;
    }
    bar.on_mouse_down(MouseButton::Right, |event, window, cx| {
        show(event, window, cx);
    })
}
