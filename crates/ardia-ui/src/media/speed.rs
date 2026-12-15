use std::collections::HashMap;
use std::sync::Arc;

use ardia_state::commands::Command;
use ardia_state::omnibox::bar_keywords::keyword_strings;
use ardia_state::omnibox::suggest::CommandAction;
use ardia_state::tabs::Tab;
use ardia_state::{BrowserState, TabId, WindowId};
use ardia_theme::tokens::radius;
use gpui::{
    App, Div, InteractiveElement, MouseButton, ParentElement, SharedString, Stateful,
    StatefulInteractiveElement, Styled, Window, div, prelude::*,
};

use crate::host::{HostCommand, UiHost};
use crate::media::mini_player::{media_tokens, tabular_label};
use crate::media::session::{MediaAction, Playback, Session};
use crate::msg::Msg;
use crate::popovers::context_menu::{MenuEntry, MenuItem};
use crate::primitives::a11y::Accessible;
use crate::primitives::controls::tooltip;
use crate::primitives::{hover_fill::pressed_scale, tokens::press_scale};
use crate::scale::px;
use crate::window::chrome::Chrome;

pub const SPEEDS: [f64; 8] = [0.5, 0.75, 1.0, 1.25, 1.5, 1.75, 2.0, 3.0];
pub const FASTER: &str = "faster";
pub const SLOWER: &str = "slower";
pub const NORMAL: &str = "normal";
pub const MENU_KEY: &str = "playbackSpeed";
pub const MENU_TITLE: &str = "Playback Speed";
pub const SYMBOL: &str = "gauge.with.needle";
const CHIP_WIDTH: f32 = 34.0;
const CHIP_HEIGHT: f32 = 20.0;
const SLOWEST: f64 = 0.0625;
const FASTEST: f64 = 16.0;
const SAME: f64 = 0.01;

crate::window::forget::window_state! {
    static COMMAND_MEDIA: HashMap<WindowId, (TabId, f64)>;
}

pub fn playback_rate(value: f64) -> Option<f64> {
    (value.is_finite() && (SLOWEST..=FASTEST).contains(&value)).then_some(value)
}

pub fn shown_rate(session: &Session) -> Option<f64> {
    let now = &session.now;
    let has_element = now.controllable || now.volume.is_some();
    if now.playback == Playback::None || !has_element {
        return None;
    }
    Some(playback_rate(now.rate).unwrap_or(1.0))
}

pub fn is_normal(rate: f64) -> bool {
    (rate - 1.0).abs() < SAME
}

fn multiplier(rate: f64) -> String {
    let digits = format!("{rate:.2}");
    format!("{}×", digits.trim_end_matches('0').trim_end_matches('.'))
}

pub fn speed_title(rate: f64) -> String {
    if is_normal(rate) {
        "Normal".to_owned()
    } else {
        multiplier(rate)
    }
}

pub fn stepped(rate: f64, step: &str) -> Option<f64> {
    match step {
        FASTER => SPEEDS.iter().copied().find(|speed| *speed > rate + SAME),
        SLOWER => SPEEDS
            .iter()
            .rev()
            .copied()
            .find(|speed| *speed < rate - SAME),
        NORMAL => (!is_normal(rate)).then_some(1.0),
        _ => None,
    }
}

fn cycled(rate: f64, step: &str) -> f64 {
    let wrap = if step == SLOWER {
        SPEEDS[SPEEDS.len() - 1]
    } else {
        SPEEDS[0]
    };
    stepped(rate, step).unwrap_or(wrap)
}

pub fn speed_entries(tab: &Tab, rate: Option<f64>) -> Vec<MenuEntry> {
    let Some(rate) = rate else {
        return Vec::new();
    };
    let speeds = SPEEDS
        .iter()
        .map(|&speed| {
            let title = speed_title(speed);
            let item = MenuItem::new(format!("speed:{speed}"), title)
                .checked((speed - rate).abs() < SAME)
                .msg(Msg::PlaybackSpeed {
                    tab: tab.id.clone(),
                    rate: speed,
                });
            if is_normal(speed) {
                item.entry()
            } else {
                item.verbatim().entry()
            }
        })
        .collect();
    vec![MenuEntry::submenu(MENU_KEY, MENU_TITLE, None, speeds).symbol(SYMBOL)]
}

fn command_tab(state: &BrowserState, window: &str) -> Option<TabId> {
    state.shown_page(window).map(|tab| tab.id.clone())
}

pub fn note_command_media(state: &BrowserState, window: &WindowId, host: &dyn UiHost) -> bool {
    let shown = command_tab(state, window.as_str()).and_then(|tab| {
        let rate = shown_rate(&host.media_session(&tab)?)?;
        Some((tab, rate))
    });
    COMMAND_MEDIA.with_borrow_mut(|media| {
        let before = match shown.clone() {
            Some(shown) => media.insert(window.clone(), shown),
            None => media.remove(window),
        };
        before != shown
    })
}

pub fn command_actions(state: &BrowserState, window: &str) -> Vec<CommandAction> {
    let tab = command_tab(state, window);
    let shown = COMMAND_MEDIA.with_borrow(|media| {
        media
            .get(&WindowId::new(window))
            .filter(|(shown, _)| Some(shown) == tab.as_ref())
            .map(|(_, rate)| *rate)
    });
    let Some(rate) = shown else {
        return Vec::new();
    };
    let spec = Command::PlaybackSpeed.spec();
    spec.variants
        .iter()
        .filter(|variant| stepped(rate, variant.arg).is_some())
        .map(|variant| {
            let id = format!("{}:{}", Command::PlaybackSpeed.id(), variant.arg);
            CommandAction {
                title: spec.command_bar_title(Some(variant.arg)),
                hint: None,
                icon: variant.symbol.or(spec.symbol).map(str::to_owned),
                keywords: keyword_strings(&id),
                id,
            }
        })
        .collect()
}

pub fn command_msg(tab: TabId, session: Option<&Session>, step: &str) -> Option<Msg> {
    let rate = stepped(shown_rate(session?)?, step)?;
    Some(Msg::PlaybackSpeed { tab, rate })
}

pub fn chip_room(rate: Option<f64>, gap: f32) -> f32 {
    rate.map_or(0.0, |_| CHIP_WIDTH + gap)
}

fn send_rate(
    host: &Arc<dyn UiHost>,
    tab: &TabId,
    rate: f64,
) -> impl Fn(&mut Window, &mut App) + use<> {
    let (host, tab) = (Arc::clone(host), tab.clone());
    move |window, cx| {
        cx.stop_propagation();
        host.send(HostCommand::Media(tab.clone(), MediaAction::SetRate(rate)));
        window.refresh();
    }
}

pub fn chip_id(key: &str) -> SharedString {
    format!("{key}:speed").into()
}

pub fn speed_chip(c: &Chrome, key: &str, tab: &TabId, rate: f64, enabled: bool) -> Stateful<Div> {
    let id = chip_id(key);
    let selector = id.to_string();
    let group = SharedString::from(format!("{id}-hover"));
    let (hover, pressed) = (c.p.toolbar_hover, c.p.toolbar_pressed);
    let faster = send_rate(c.host, tab, cycled(rate, FASTER));
    let slower = send_rate(c.host, tab, cycled(rate, SLOWER));
    div()
        .id(id)
        .a11y_button(MENU_TITLE)
        .aria_value(multiplier(rate))
        .aria_disabled(!enabled)
        .debug_selector(move || selector)
        .group(group.clone())
        .flex_none()
        .w(px(CHIP_WIDTH))
        .h(px(CHIP_HEIGHT))
        .rounded(px(radius::control()))
        .flex()
        .items_center()
        .justify_center()
        .when(enabled, |this| {
            this.hover(move |s| s.bg(hover))
                .active(move |s| pressed_scale(s.bg(pressed), press_scale::ICON))
                .tooltip(tooltip(MENU_TITLE.into(), c.p))
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_mouse_down(MouseButton::Right, move |_, window, cx| slower(window, cx))
                .on_click(move |_, window, cx| faster(window, cx))
        })
        .child(
            div()
                .opacity(0.6)
                .group_hover(group, |s| s.opacity(1.0))
                .child(tabular_label(
                    multiplier(rate),
                    10.0,
                    13.0,
                    media_tokens(c).label,
                )),
        )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::media::session::NowPlaying;

    fn playing(rate: f64) -> Session {
        Session {
            now: NowPlaying {
                playback: Playback::Playing,
                controllable: true,
                rate,
                ..NowPlaying::default()
            },
            played_at: 0.0,
        }
    }

    #[test]
    fn speeds_read_as_multipliers_and_one_reads_as_normal() {
        let titles: Vec<String> = SPEEDS.iter().map(|&s| speed_title(s)).collect();
        assert_eq!(
            titles,
            [
                "0.5×", "0.75×", "Normal", "1.25×", "1.5×", "1.75×", "2×", "3×"
            ]
        );
        assert_eq!(speed_title(1.1), "1.1×");
    }

    #[test]
    fn faster_and_slower_step_through_the_offered_speeds_and_stop_at_the_ends() {
        assert_eq!(stepped(1.0, FASTER), Some(1.25));
        assert_eq!(stepped(1.0, SLOWER), Some(0.75));
        assert_eq!(stepped(1.1, FASTER), Some(1.25));
        assert_eq!(stepped(1.1, SLOWER), Some(1.0));
        assert_eq!(stepped(2.0, FASTER), Some(3.0));
        assert_eq!(stepped(3.0, FASTER), None);
        assert_eq!(stepped(0.5, SLOWER), None);
        assert_eq!(stepped(4.0, SLOWER), Some(3.0));
        assert_eq!(stepped(1.5, NORMAL), Some(1.0));
        assert_eq!(stepped(1.0, NORMAL), None);
        assert_eq!(stepped(1.0, "sideways"), None);
    }

    #[test]
    fn a_rate_outside_what_browsers_play_is_refused() {
        assert_eq!(playback_rate(2.0), Some(2.0));
        assert_eq!(playback_rate(0.0), None);
        assert_eq!(playback_rate(17.0), None);
        assert_eq!(playback_rate(f64::NAN), None);
    }

    #[test]
    fn only_media_with_an_element_offers_a_speed_and_a_paused_rate_reads_as_normal() {
        assert_eq!(shown_rate(&playing(1.5)), Some(1.5));
        assert_eq!(shown_rate(&playing(0.0)), Some(1.0));
        let mut stopped = playing(1.5);
        stopped.now.playback = Playback::None;
        assert_eq!(shown_rate(&stopped), None);
        let mut fixed = playing(1.5);
        fixed.now.controllable = false;
        assert_eq!(shown_rate(&fixed), None);
    }

    #[test]
    fn the_commands_step_from_the_rate_the_page_reports() {
        let tab = TabId::new("t1");
        let expected = Some(Msg::PlaybackSpeed {
            tab: tab.clone(),
            rate: 1.75,
        });
        assert_eq!(
            command_msg(tab.clone(), Some(&playing(1.5)), FASTER),
            expected
        );
        assert_eq!(command_msg(tab.clone(), None, FASTER), None);
        assert_eq!(command_msg(tab, Some(&playing(3.0)), FASTER), None);
    }
}
