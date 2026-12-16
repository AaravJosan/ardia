use std::collections::HashMap;
use std::time::{Duration, Instant};

use ardia_state::ProfileId;
use ardia_theme::layout::sidebar;
use gpui::{
    Animation, AnimationExt, AnyElement, ElementId, InteractiveElement, IntoElement, ParentElement,
    SharedString, Styled, deferred, div,
};

use crate::scale::px;
use crate::sidebar::footer::{
    DOT_SETTLE, DOT_TOOLTIP_LIFT, SWITCHER_ICON, SWITCHER_ICON_CELL, TOOLTIP_DELAY, TOOLTIP_FADE,
    dot_size, switcher_levels,
};
use crate::window::chrome::Chrome;

pub const HOVER_ICON_GROW_FROM: f32 = 0.8;

#[derive(Clone, Copy, Debug)]
pub(crate) struct Tween {
    pub(crate) from: f32,
    pub(crate) to: f32,
    pub(crate) start: Instant,
}

impl Tween {
    pub(crate) fn value(&self, now: Instant) -> f32 {
        let t = (now.saturating_duration_since(self.start).as_secs_f32()
            / DOT_SETTLE.as_secs_f32())
        .clamp(0.0, 1.0);
        let eased = 1.0 - (1.0 - t).powi(3);
        self.from + (self.to - self.from) * eased
    }

    pub(crate) fn done(&self, now: Instant) -> bool {
        now.saturating_duration_since(self.start) >= DOT_SETTLE
    }
}

crate::window::forget::window_state! {
    static MORPHS: HashMap<String, HashMap<ProfileId, Tween>>;
}

pub fn note_dot_hover(window: &str, id: &ProfileId, hovered: bool, now: Instant) {
    let to = if hovered { 1.0 } else { 0.0 };
    MORPHS.with(|all| {
        let mut all = all.borrow_mut();
        let s = all.entry(window.to_owned()).or_default();
        let unchanged = s.get(id).is_some_and(|t| (t.to - to).abs() <= f32::EPSILON);
        if unchanged || (!hovered && !s.contains_key(id)) {
            return;
        }
        let from = s.get(id).map_or(0.0, |t| t.value(now));
        s.insert(
            id.clone(),
            Tween {
                from,
                to,
                start: now,
            },
        );
    });
}

pub fn hover_icon_progress(window: &str, id: &ProfileId, now: Instant) -> f32 {
    MORPHS.with(|all| {
        all.borrow()
            .get(window)
            .and_then(|s| s.get(id))
            .map_or(0.0, |t| t.value(now))
    })
}

pub fn hover_icon<'a>(shown: Option<&'a str>, saved: Option<&'a str>) -> Option<&'a str> {
    match shown {
        Some(_) => None,
        None => saved,
    }
}

pub fn revealing(window: &str, now: Instant) -> bool {
    MORPHS.with(|all| {
        all.borrow()
            .get(window)
            .is_some_and(|s| s.values().any(|t| !t.done(now)))
    })
}

pub fn forget_settled(window: &str, ids: &[ProfileId], now: Instant) {
    MORPHS.with(|all| {
        if let Some(s) = all.borrow_mut().get_mut(window) {
            s.retain(|id, t| ids.contains(id) && !(t.to == 0.0 && t.done(now)));
        }
    });
}

pub struct Reveal {
    pub icon: String,
    pub progress: f32,
}

pub fn reveal(
    window: &str,
    id: &ProfileId,
    shown: Option<&str>,
    saved: Option<&str>,
    now: Instant,
) -> Option<Reveal> {
    let icon = hover_icon(shown, saved)?.to_owned();
    let progress = hover_icon_progress(window, id, now);
    (progress > 0.0).then_some(Reveal { icon, progress })
}

pub fn revealed_icon(
    host: &dyn crate::host::UiHost,
    id: &ProfileId,
    reveal: &Reveal,
    cell: f32,
    color: gpui::Hsla,
    distance: f32,
    pressed: bool,
) -> AnyElement {
    let icons = switcher_levels(true);
    let opacity = icons.at(distance, icons.hovered) * reveal.progress;
    let grown = HOVER_ICON_GROW_FROM + (1.0 - HOVER_ICON_GROW_FROM) * reveal.progress;
    let press = if pressed {
        crate::primitives::tokens::press_scale::ICON
    } else {
        1.0
    };
    let selector = format!("profile-dot-icon:{id}");
    div()
        .debug_selector(move || selector)
        .absolute()
        .top_0()
        .left(px((cell - SWITCHER_ICON_CELL) / 2.0))
        .w(px(SWITCHER_ICON_CELL))
        .h(px(sidebar::SWITCHER_BAND_HEIGHT))
        .flex()
        .items_center()
        .justify_center()
        .scale(grown * press)
        .child(mark(
            host,
            Some(&reveal.icon),
            SWITCHER_ICON_CELL,
            color,
            opacity,
        ))
        .into_any_element()
}

pub fn tooltip_above(c: &Chrome, name: SharedString, cell: f32, key: String) -> AnyElement {
    let p = *c.surface().p;
    let delay = TOOLTIP_DELAY.as_secs_f32();
    let total = delay + TOOLTIP_FADE.as_secs_f32();
    deferred(
        div()
            .absolute()
            .left(px(cell / 2.0 - 140.0))
            .w(px(280.0))
            .bottom(px(sidebar::SWITCHER_BAND_HEIGHT / 2.0 + DOT_TOOLTIP_LIFT))
            .flex()
            .justify_center()
            .child(
                crate::primitives::controls::tooltip_above_plate_raw(name.clone(), &p)
                    .relative()
                    .children(crate::sidebar::paint_log::probe(|| {
                        crate::sidebar::paint_log::Probe {
                            mark: crate::sidebar::paint_log::Mark::ProfileTooltip,
                            key: name.clone(),
                            text: name,
                            icon: false,
                            active: false,
                            stand_in: false,
                        }
                    })),
            )
            .with_animation(
                ElementId::Name(SharedString::from(key)),
                Animation::new(Duration::from_secs_f32(total)),
                move |this, delta| {
                    let at = delta * total;
                    this.opacity(((at - delay) / (total - delay)).clamp(0.0, 1.0))
                },
            ),
    )
    .into_any_element()
}

pub fn mark(
    host: &dyn crate::host::UiHost,
    icon: Option<&str>,
    cell: f32,
    color: gpui::Hsla,
    opacity: f32,
) -> AnyElement {
    if let Some(name) = crate::icon_picker::symbols::icon_symbol(icon) {
        return div()
            .opacity(opacity)
            .child(crate::icon_picker::symbols::symbol(
                host,
                name,
                SWITCHER_ICON,
                SWITCHER_ICON_CELL,
                crate::icon_picker::symbols::SymbolWeight::Semibold,
                color,
            ))
            .into_any_element();
    }
    match icon {
        Some(text) => div()
            .w(px(SWITCHER_ICON_CELL))
            .flex()
            .justify_center()
            .text_size(px(SWITCHER_ICON))
            .line_height(px(SWITCHER_ICON_CELL))
            .text_color(color)
            .opacity(opacity)
            .child(SharedString::from(text.to_owned()))
            .into_any_element(),
        None => div()
            .size(px(dot_size(cell)))
            .rounded_full()
            .bg(color.opacity(opacity))
            .into_any_element(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sidebar::footer::footer_moving;

    #[test]
    fn a_hovered_dot_eases_into_its_icon_and_back_without_overshoot() {
        let window = "hover-icon-test";
        let id = ProfileId::new("work");
        let start = Instant::now();
        assert_eq!(hover_icon_progress(window, &id, start), 0.0);
        note_dot_hover(window, &id, true, start);
        let mut last = 0.0;
        for step in 1..=10 {
            let at = start + DOT_SETTLE * step / 10;
            let progress = hover_icon_progress(window, &id, at);
            assert!(
                progress >= last && progress <= 1.0,
                "{progress} after {last}"
            );
            last = progress;
        }
        assert_eq!(last, 1.0);
        assert!(!footer_moving(window, start + DOT_SETTLE));
        let left = start + DOT_SETTLE * 2;
        note_dot_hover(window, &id, false, left);
        assert!(footer_moving(window, left));
        assert_eq!(hover_icon_progress(window, &id, left + DOT_SETTLE), 0.0);
        note_dot_hover(window, &ProfileId::new("never-hovered"), false, left);
        assert_eq!(
            hover_icon_progress(window, &ProfileId::new("never-hovered"), left),
            0.0
        );
    }

    #[test]
    fn only_a_dot_reveals_an_icon_on_hover() {
        assert_eq!(hover_icon(None, Some("🏠")), Some("🏠"));
        assert_eq!(hover_icon(Some("🏠"), Some("🏠")), None);
        assert_eq!(hover_icon(None, None), None);
    }
}
