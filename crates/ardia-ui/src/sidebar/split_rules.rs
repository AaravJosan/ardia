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
    PANE_SPEAKER_PAD, PaneLeads, PaneSpeaker, pane_speaker_of, pane_title_size, split_pane_leads,
    split_pane_shape, split_pane_width,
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
    pub tab: TabId,
    pub title: SharedString,
    pub favicon: Favicon,
    pub fill: Hsla,
    pub leads: PaneLeads,
    pub speaker: Option<PaneSpeaker>,
}

#[derive(Clone)]
pub struct GhostPanes {
    pub panes: Rc<Vec<GhostPane>>,
    pub icon: f32,
    pub glyph: f32,
    pub title_size: f32,
}

pub fn ghost_panes(c: &Chrome, ids: &[TabId], row_width: f32) -> drag::GhostArt {
    let tones = drag::split_pane_tones(c, true);
    let tabs: Vec<_> = ids
        .iter()
        .filter_map(|id| c.state.tab(id.as_str()))
        .collect();
    let icon = c.look.icon_points(PANE_ICON);
    let pane_width = split_pane_width(row_width, tabs.len());
    let panes = tabs
        .into_iter()
        .map(|tab| {
            let speaker = pane_speaker_of(c, tab);
            GhostPane {
                tab: tab.id.clone(),
                title: tab_title(tab),
                favicon: c.favicon(tab),
                fill: if c.is_active(&tab.id) {
                    tones.selected
                } else {
                    tones.rest
                },
                leads: split_pane_leads(pane_width, icon, speaker.is_some()),
                speaker,
            }
        })
        .collect();
    drag::GhostArt::Panes(GhostPanes {
        panes: Rc::new(panes),
        icon,
        glyph: c.points(11.),
        title_size: c.points(pane_title_size()),
    })
}

fn ghost_pane_speaker(
    pane: &GhostPane,
    speaker: PaneSpeaker,
    panes: &GhostPanes,
    ink: Hsla,
) -> AnyElement {
    let (glyph, name) = match speaker {
        PaneSpeaker::Playing => (Icon::Speaker, "drag-ghost-pane-speaker"),
        PaneSpeaker::Muted => (Icon::SpeakerSlash, "drag-ghost-pane-speaker-slash"),
    };
    let tab = pane.tab.clone();
    div()
        .debug_selector(move || format!("{name}:{}", tab.as_str()))
        .flex_none()
        .w(px(panes.icon + PANE_SPEAKER_PAD))
        .h(px(panes.icon))
        .mr(px(PANE_LABEL_GAP))
        .flex()
        .items_center()
        .justify_center()
        .child(icon(glyph, panes.glyph, ink))
        .into_any_element()
}

pub fn ghost_pane_chips(panes: &GhostPanes, ink: Hsla, p: &Palette) -> AnyElement {
    let shape = split_pane_shape();
    div()
        .debug_selector(|| "drag-ghost-panes".into())
        .size_full()
        .px(px(PANE_INSET))
        .flex()
        .items_center()
        .gap(px(PANE_GAP))
        .children(panes.panes.iter().map(|pane| {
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
                .when(pane.leads.favicon, |this| {
                    let tab = pane.tab.clone();
                    this.child(
                        div()
                            .debug_selector(move || {
                                format!("drag-ghost-pane-favicon:{}", tab.as_str())
                            })
                            .flex_none()
                            .mr(px(PANE_LABEL_GAP))
                            .child(render_favicon(&pane.favicon, panes.icon, p)),
                    )
                })
                .when_some(
                    pane.speaker.filter(|_| pane.leads.speaker),
                    |this, speaker| this.child(ghost_pane_speaker(pane, speaker, panes, ink)),
                )
                .child(
                    div().flex_1().min_w_0().flex().items_center().child(
                        fade_label(pane.title.clone(), ink, panes.title_size)
                            .weight(FontWeight::NORMAL),
                    ),
                )
        }))
        .into_any_element()
}
