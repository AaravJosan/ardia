use crate::msg::Msg;
use crate::primitives::{
    a11y::Accessible,
    controls::TextButton,
    tokens::{radius, space, type_size},
};
use crate::scale::px;
use crate::sidebar::{group_list, tab_switcher};
use crate::window::chrome::{Chrome, display_title};
use ardia_state::{GroupId, TabId};
use gpui::{AnyElement, FontWeight, div, prelude::*};
use std::collections::HashMap;

pub type Activities = HashMap<GroupId, Activity>;

#[derive(Clone, Debug, PartialEq)]
pub struct Activity {
    pub session: String,
    pub plan: String,
    pub steps: Vec<(TabId, String)>,
    pub phase: Phase,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ActivityControl {
    Stop,
    TakeOver,
    Dismiss,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase {
    Working,
    Stopped,
    Complete,
}

impl Phase {
    pub fn label(self) -> &'static str {
        match self {
            Self::Working => "Working",
            Self::Stopped => "Stopped",
            Self::Complete => "Complete",
        }
    }
}

pub fn page(c: &Chrome) -> Option<AnyElement> {
    let id = c.ui.activity_page.as_ref()?;
    let group = c.state.group(id.as_str())?;
    if group.window_id != c.window.id
        || group.profile_id != c.window.profile_id
        || c.layout.page_full_screen
    {
        return None;
    }
    let activity = c.ui.activities.as_ref()?.get(id)?;
    let rect = c.layout.page();
    let p = c.p;
    let gap = space::XL;
    let width = (rect.w - gap * 3.).max(0.);
    let left = (width / 3.).max(210.).min(width * 0.55);
    let right = width - left;
    let columns = if right >= 480. { 2 } else { 1 };
    let tile = (right - gap * (columns - 1) as f32) / columns as f32;
    let working = activity.phase == Phase::Working;
    let caption = || {
        div()
            .text_size(px(type_size::caption()))
            .text_color(p.text_secondary)
    };
    let heading = || {
        div()
            .font_weight(FontWeight::SEMIBOLD)
            .text_size(px(type_size::body()))
    };
    let panel = || {
        div()
            .rounded(px(radius::panel()))
            .bg(p.tab_hover)
            .border_1()
            .border_color(p.hairline)
            .overflow_hidden()
    };
    let control = |label: &'static str, command| {
        TextButton::new(label, label, p).on_click(c.emit.click(Msg::EndActivity(
            id.clone(),
            activity.session.clone(),
            command,
        )))
    };
    let actions = activity.steps.iter().rev().filter_map(|(tab, action)| {
        if !group.tab_ids.contains(tab) {
            return None;
        }
        let tab = c.state.tab(tab.as_str())?;
        Some(
            div()
                .flex()
                .flex_col()
                .gap(px(space::XS))
                .child(caption().truncate().child(display_title(tab)))
                .child(action.clone()),
        )
    });
    let plan = panel()
        .w(px(left))
        .h_full()
        .flex_none()
        .flex()
        .flex_col()
        .p(px(gap))
        .gap(px(gap))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    caption()
                        .text_color(if working { p.text } else { p.text_secondary })
                        .child(activity.phase.label()),
                )
                .child(
                    TextButton::new("close-activity", "Back", p)
                        .on_click(c.emit.click(Msg::ActivityPage(None))),
                ),
        )
        .child(
            div()
                .id("activity-log")
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .flex()
                .flex_col()
                .gap(px(gap))
                .child(
                    div()
                        .text_size(px(type_size::title()))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(group_list::label_of(c, group)),
                )
                .child(heading().child("Plan"))
                .child(activity.plan.clone())
                .child(div().h(px(1.)).flex_none().bg(p.divider))
                .child(heading().child("Activity"))
                .when(activity.steps.is_empty(), |el| {
                    el.child(caption().child("No actions yet"))
                })
                .children(actions),
        )
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap(px(space::S))
                .when(working, |el| {
                    el.child(control("Take over", ActivityControl::TakeOver).tone(p.text))
                        .child(control("Stop", ActivityControl::Stop))
                })
                .when(!working, |el| {
                    el.child(control("Dismiss", ActivityControl::Dismiss))
                }),
        );
    let colors = tab_switcher::switcher_colors(c.look.dark);
    let mut tiles = group.tab_ids.iter().filter_map(|id| {
        let tab = c.state.tab(id.as_str())?;
        let title = display_title(tab);
        let domain = ardia_state::omnibox::url::host_of(&tab.url);
        let action = activity
            .steps
            .iter()
            .rev()
            .find(|(t, _)| t == id)
            .map(|(_, a)| a.clone());
        let preview =
            tab_switcher::render_pane_shot(c, tab, &colors, c.host.tab_picture(id), radius::tile());
        Some(
            panel()
                .id(gpui::SharedString::from(format!(
                    "activity-{}",
                    id.as_str()
                )))
                .a11y_button(title.clone())
                .w(px(tile))
                .flex_none()
                .flex()
                .flex_col()
                .p(px(space::M))
                .gap(px(space::S))
                .cursor_pointer()
                .hover(|el| el.bg(p.tab_pressed))
                .on_click(c.emit.click(Msg::SwitchToTab(id.clone())))
                .child(
                    div()
                        .flex()
                        .h(px((tile * 0.56).clamp(96., 260.)))
                        .child(preview),
                )
                .child(heading().truncate().child(title))
                .child(caption().truncate().child(domain))
                .child(
                    caption()
                        .text_color(p.text)
                        .truncate()
                        .child(action.unwrap_or_else(|| {
                            if tab.live.loading {
                                "Loading…".into()
                            } else {
                                "Ready".into()
                            }
                        })),
                ),
        )
    });
    let grid = div()
        .id("activity-grid")
        .flex_1()
        .min_w_0()
        .h_full()
        .overflow_y_scroll();
    let rows = std::iter::from_fn(|| {
        let first = tiles.next()?;
        Some(
            div()
                .flex()
                .gap(px(gap))
                .child(first)
                .children(tiles.by_ref().take(columns - 1)),
        )
    });
    let shell = div()
        .id("group-activity")
        .absolute()
        .left(px(rect.x))
        .top(px(rect.y))
        .w(px(rect.w))
        .h(px(rect.h))
        .occlude()
        .overflow_hidden()
        .rounded(px(radius::chrome()))
        .bg(p.card.alpha(1.))
        .text_color(p.text)
        .text_size(px(type_size::body()))
        .flex()
        .gap(px(gap))
        .p(px(gap))
        .child(plan)
        .child(grid.child(div().flex().flex_col().gap(px(gap)).children(rows)));
    Some(shell.into_any_element())
}
