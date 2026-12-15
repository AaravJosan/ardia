use std::rc::Rc;

use ardia_state::{Action, TabId};
use gpui::{
    AnyElement, FontWeight, Hsla, IntoElement, ParentElement, SharedString, Styled, div, prelude::*,
};

use crate::look::Palette;
use crate::msg::Msg;
use crate::primitives::fade_label::fade_label;
use crate::primitives::favicon::{Favicon, render_favicon};
use crate::primitives::icons::{Icon, icon};
use crate::scale::px;
use crate::sidebar::drag;
use crate::sidebar::tab_row::{
    PANE_CLOSE_INSET, PANE_GAP, PANE_ICON, PANE_INSET, PANE_LABEL_GAP, PANE_LEADING,
    PANE_SPEAKER_PAD, pane_leads, pane_title_size, split_pane_shape, split_pane_width,
};
use crate::window::chrome::{Chrome, tab_title};

pub fn pane_close_msg(tab: &TabId, pull_out: bool, empty: bool) -> Msg {
    if pull_out {
        return Msg::Store(Action::RemoveFromSplit { tab: tab.clone() });
    }
    if empty {
        ardia_telemetry::counts::count("split_empty_pane_close_clicks");
        return Msg::Store(Action::RemoveEmptySplitPane { tab: tab.clone() });
    }
    Msg::PressTabClose(tab.clone())
}

#[derive(Clone)]
pub struct GhostPane {
    pub title: SharedString,
    pub favicon: Favicon,
    pub speaker: Option<bool>,
    pub fill: Hsla,
}

#[derive(Clone)]
pub struct GhostPanes {
    pub panes: Rc<Vec<GhostPane>>,
    pub icon: f32,
    pub speaker_size: f32,
    pub title_size: f32,
}

pub fn ghost_panes(c: &Chrome, ids: &[TabId]) -> drag::GhostArt {
    let tones = drag::split_pane_tones(c, true);
    let panes = ids
        .iter()
        .filter_map(|id| c.state.tab(id.as_str()))
        .map(|tab| {
            let muted = ardia_state::mute::mute_state(c.state, tab).is_some();
            GhostPane {
                title: tab_title(tab),
                favicon: c.favicon(tab),
                speaker: (tab.live.audible || muted).then_some(muted),
                fill: if c.is_active(&tab.id) {
                    tones.selected
                } else {
                    tones.rest
                },
            }
        })
        .collect();
    drag::GhostArt::Panes(GhostPanes {
        panes: Rc::new(panes),
        icon: c.look.icon_points(PANE_ICON),
        speaker_size: c.points(11.),
        title_size: c.points(pane_title_size()),
    })
}

pub fn ghost_pane_chips(panes: &GhostPanes, row_width: f32, ink: Hsla, p: &Palette) -> AnyElement {
    let shape = split_pane_shape();
    let pane_width = split_pane_width(row_width, panes.panes.len());
    div()
        .debug_selector(|| "drag-ghost-panes".into())
        .size_full()
        .px(px(PANE_INSET))
        .flex()
        .items_center()
        .gap(px(PANE_GAP))
        .children(panes.panes.iter().map(|pane| {
            let leads = pane_leads(pane_width, panes.icon, pane.speaker.is_some(), shape);
            div()
                .flex_1()
                .min_w_0()
                .h(px(shape.height))
                .rounded(px(shape.corner))
                .bg(pane.fill)
                .pl(px(PANE_LEADING))
                .pr(px(PANE_CLOSE_INSET))
                .flex()
                .items_center()
                .when(leads.favicon, |d| {
                    d.child(
                        div()
                            .debug_selector(|| "drag-ghost-pane-favicon".into())
                            .flex_none()
                            .mr(px(PANE_LABEL_GAP))
                            .child(render_favicon(&pane.favicon, panes.icon, p)),
                    )
                })
                .when_some(pane.speaker.filter(|_| leads.speaker), |d, muted| {
                    let glyph = if muted {
                        Icon::SpeakerSlash
                    } else {
                        Icon::Speaker
                    };
                    d.child(
                        div()
                            .debug_selector(|| "drag-ghost-pane-speaker".into())
                            .flex_none()
                            .w(px(panes.icon + PANE_SPEAKER_PAD))
                            .h(px(panes.icon))
                            .mr(px(PANE_LABEL_GAP))
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(icon(glyph, panes.speaker_size, ink)),
                    )
                })
                .child(
                    div().flex_1().min_w_0().flex().items_center().child(
                        fade_label(pane.title.clone(), ink, panes.title_size)
                            .weight(FontWeight::NORMAL),
                    ),
                )
        }))
        .into_any_element()
}
