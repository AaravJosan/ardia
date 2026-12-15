use super::*;
use crate::primitives::tokens::capsule;

const SAMPLE_HEIGHT: f32 = space::HUGE * 2.;

fn specimen(p: &Palette, name: &'static str, usage: String, corner: f32) -> Div {
    let value = if corner == capsule(SAMPLE_HEIGHT) {
        "Pill".to_owned()
    } else {
        format!("{corner} pt")
    };
    stack()
        .flex_1()
        .min_w(px(216.))
        .max_w_full()
        .gap(px(space::L))
        .child(
            div()
                .h(px(SAMPLE_HEIGHT))
                .rounded(px(corner))
                .border_1()
                .border_color(p.control_border)
                .bg(gpui::linear_gradient(
                    45.,
                    gpui::linear_color_stop(p.control, 0.),
                    gpui::linear_color_stop(p.group_fill, 0.75),
                )),
        )
        .child(
            stack()
                .gap(px(space::XXS))
                .child(
                    row()
                        .justify_between()
                        .child(div().font_weight(FontWeight::MEDIUM).child(name))
                        .child(caption(p, value).font_family(crate::look::mono_font())),
                )
                .child(caption(p, usage).text_color(p.panel_text.supporting)),
        )
}

impl Gallery {
    pub(super) fn radii(&self, p: &Palette) -> Div {
        let roles = [
            ("Checkboxes", radius::CONTROL, radius::control()),
            ("Buttons", radius::TILE, radius::tile()),
            ("Text inputs", radius::TILE, radius::field()),
            ("Toolbar", radius::TOOLBAR, radius::toolbar()),
            ("Tabs", radius::CHROME, radius::chrome()),
            ("Pinned tabs", radius::PINNED, radius::pinned()),
            ("Popovers", radius::PANEL, radius::panel()),
            ("Dialogs and sheets", radius::SHEET, radius::sheet()),
        ];
        let samples = [
            ("Small", radius::CONTROL),
            ("Medium", radius::TILE),
            ("Chrome", radius::CHROME),
            ("Large", radius::PANEL),
            ("Extra large", radius::SHEET),
            ("Full", capsule(SAMPLE_HEIGHT)),
        ];
        let cards = samples.map(|(name, corner)| {
            let usage = if name == "Full" {
                "Chips, switches and capsules".to_owned()
            } else {
                roles
                    .iter()
                    .filter(|(_, base, _)| *base == corner)
                    .map(|(label, base, actual)| {
                        if base == actual {
                            (*label).to_owned()
                        } else {
                            format!("{label} ({actual} pt)")
                        }
                    })
                    .collect::<Vec<_>>()
                    .join(" · ")
            };
            specimen(p, name, usage, corner)
        });
        stack()
            .debug_selector(|| "gallery-radius".into())
            .gap(px(space::XXL))
            .child(titled(p,"Corner radius","Theme overrides appear beside each component",
                row().items_start().gap(px(space::XXL)).children(cards)))
            .child(caption(p, "Leave square edges unrounded. For nested corners, subtract the inset from the outer radius."))
    }
}
