use ardia_state::TabId;
use gpui::{Context, Window};

use crate::content::toolbar::shows_extension_new_tab_page;
use crate::primitives::text_input::TextInput;
use crate::window::browser_window::BrowserWindowView;

fn function_key_name(key: &str) -> bool {
    key.strip_prefix('f')
        .filter(|number| !number.is_empty() && !number.starts_with('0'))
        .and_then(|number| number.parse::<u8>().ok())
        .is_some_and(|n| (1..=24).contains(&n))
}

fn typeable_extension_key(key: &gpui::Keystroke) -> Option<&str> {
    if key.modifiers.control
        || key.modifiers.platform
        || key.modifiers.function
        || function_key_name(&key.key)
    {
        return None;
    }
    key.key_char.as_deref().filter(|text| {
        let mut chars = text.chars();
        matches!(
            chars.next(),
            Some(ch) if !ch.is_whitespace() && !ch.is_control() && chars.next().is_none()
        )
    })
}

pub(crate) fn paste_extension_key_on(
    platform: ardia_state::shortcuts::Platform,
    key: &gpui::Keystroke,
) -> bool {
    if key.key != "v" || key.modifiers.function {
        return false;
    }
    if platform.is_mac() {
        key.modifiers.platform
            && !key.modifiers.control
            && (!key.modifiers.alt || key.modifiers.shift)
    } else {
        key.modifiers.control && !key.modifiers.platform && !key.modifiers.alt
    }
}

impl BrowserWindowView {
    fn extension_new_tab_taking_keys(&self, window: &Window) -> Option<TabId> {
        if self.panel.is_open()
            || !self.focus.is_focused(window)
            || self.state.shown_peek(self.window_id.as_str()).is_some()
            || crate::sidebar::tab_switcher::is_open(self.window_id.as_str())
        {
            return None;
        }
        let tab = self.state.active_tab(self.window_id.as_str())?;
        let home = self.host.extension_new_tab_page(&self.window_id, &tab.id);
        shows_extension_new_tab_page(Some(tab.as_ref()), home.as_deref()).then(|| tab.id.clone())
    }

    pub(crate) fn key_opens_extension_bar(
        &mut self,
        event: &gpui::KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let paste = paste_extension_key_on(
            ardia_state::shortcuts::Platform::current(),
            &event.keystroke,
        );
        let typed = typeable_extension_key(&event.keystroke);
        if !paste && typed.is_none() {
            return;
        }
        let Some(pressed_on) = self.extension_new_tab_taking_keys(window) else {
            return;
        };
        cx.stop_propagation();
        if let Some(typed) = typed.map(str::to_owned) {
            self.open_extension_bar(typed.clone(), window, cx, |input, cx| {
                input.set_text(typed, false, cx)
            });
            return;
        }
        cx.spawn_in(window, async move |view, cx| {
            let (send, receive) = futures::channel::oneshot::channel();
            let _ = view.update_in(cx, |_, window, cx| {
                crate::primitives::text_input::with_clipboard_text(
                    window,
                    cx,
                    move |text, _, _| {
                        let _ = send.send(text);
                    },
                );
            });
            let Ok(Some(text)) = receive.await else {
                return;
            };
            if text.trim().is_empty() {
                return;
            }
            let _ = view.update_in(cx, |this, window, cx| {
                if this.extension_new_tab_taking_keys(window) == Some(pressed_on) {
                    ardia_telemetry::counts::count("extension_new_tab_pastes");
                    this.open_extension_bar(String::new(), window, cx, |input, cx| {
                        input.insert_pasted(&text, cx)
                    });
                }
            });
        })
        .detach();
    }

    fn open_extension_bar(
        &mut self,
        seed: String,
        window: &mut Window,
        cx: &mut Context<Self>,
        fill: impl FnOnce(&mut TextInput, &mut Context<TextInput>),
    ) {
        let placement = self.key_placement();
        self.open_panel_placed(false, Some(seed), Some(placement), window, cx);
        self.panel.input.update(cx, fill);
        self.panel.refresh(
            &self.state,
            &self.window_id,
            false,
            ardia_state::store::now_ms(),
            cx,
        );
    }
}
