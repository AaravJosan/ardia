use super::*;
use crate::icon_picker::symbols::SymbolWeight;
use crate::primitives::controls::{glass_panel, hover_glass_panel};

impl Gallery {
    pub(super) fn profile_swatches(&self, cx: &Context<Self>) -> Div {
        row()
            .gap(px(ardia_theme::tokens::swatch::GAP))
            .children(ProfileColor::ALL.into_iter().map(|color| {
                profile_swatch(color.key(), color, self.profile == color).on_click(cx.listener(
                    move |this, _, _, cx| {
                        this.profile = color;
                        cx.notify();
                    },
                ))
            }))
    }

    pub(super) fn typography(&self, p: &Palette) -> Div {
        let roles = TextRole::ALL.map(|role| {
            let example = match role {
                TextRole::Hero => "Welcome to Ardia",
                TextRole::Display => "Settings",
                TextRole::Heading => "Privacy and security",
                TextRole::Title => "Site permissions",
                TextRole::Label => "Location",
                TextRole::Body => "Ask before sharing your location",
                TextRole::Supporting => "Change this for individual sites.",
                TextRole::Caption => "Updated 2 minutes ago",
                TextRole::Tiny => "⌘ K",
                TextRole::Badge => "12",
            };
            let (size, line, weight) = role.metrics();
            row()
                .justify_between()
                .py(px(space::L))
                .border_b(px(HAIRLINE))
                .border_color(p.group_border)
                .child(
                    caption(p, format!("{role:?}"))
                        .text_color(p.text_tab)
                        .w(px(100.)),
                )
                .child(role.apply(div()).flex_1().min_w(px(160.)).child(example))
                .child(metric(p, format!("{size} / {line} pt   ·   {}", weight.0)))
        });
        stack()
            .gap(px(space::XXXL))
            .debug_selector(|| "gallery-typography".into())
            .child(titled(
                p,
                "Text styles",
                "Size / line height   ·   Weight",
                stack().gap_0().children(roles),
            ))
            .child(group(
                p,
                "Monospace",
                "Code, shortcuts and token values",
                row()
                    .justify_between()
                    .child(
                        div()
                            .font_family(crate::look::mono_font())
                            .child("TextRole::Body"),
                    )
                    .child(caption(p, "Use the system face for interface text.")),
            ))
    }

    pub(super) fn glyphs(&self, look: &Look) -> Div {
        let p = &look.p;
        let weights = [
            SymbolWeight::Regular,
            SymbolWeight::Medium,
            SymbolWeight::Semibold,
            SymbolWeight::Bold,
        ];
        let brand = row()
            .justify_around()
            .child(sample(
                "Winter app icon",
                gpui::img(crate::winter_icon::themed_app_icon_svg(
                    look.theme.roles.accent,
                    p.dark,
                ))
                .size(px(space::HUGE + space::XL))
                .rounded(px(radius::panel())),
                p,
            ))
            .child(sample(
                "New Tab mark",
                gpui::img(crate::ntp::mark_image()).size(px(space::HUGE + space::XL)),
                p,
            ))
            .child(sample(
                "Monochrome glyph",
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(px(space::HUGE + space::XL))
                    .child(icon(Icon::ArdiaMark, space::XXL, p.text)),
                p,
            ));
        let glyphs = row()
            .gap(px(space::XL))
            .children(Icon::ALL.iter().map(|glyph| {
                stack()
                    .items_center()
                    .w(px(space::HUGE * 4.))
                    .child(icon(*glyph, type_size::large(), p.icon))
                    .child(caption(p, format!("{glyph:?}")))
            }));
        stack()
            .gap(px(space::XXXL))
            .debug_selector(|| "gallery-glyphs".into())
            .child(group(
                p,
                "Brand mark",
                "Winter icon adapts to the active profile color and appearance",
                brand,
            ))
            .child(group(
                p,
                "Symbol weight",
                "Regular by default   ·   Match nearby text for emphasis",
                row().justify_around().children(weights.map(|weight| {
                    stack()
                        .items_center()
                        .child(icon(Icon::Bookmark, type_size::large(), p.text).weight(weight))
                        .child(metric(p, format!("{weight:?}  {}", weight.value())))
                })),
            ))
            .child(group(
                p,
                "Icon library",
                format!("{} built-in glyphs", Icon::ALL.len()),
                glyphs,
            ))
    }

    pub(super) fn materials(&self, look: &Look) -> Div {
        let p = &look.p;
        let previews = [
            ("Solid", "Forms and settings", "solid-material", false),
            ("Translucent", "Classic popovers", "classic-material", false),
            (
                "Liquid Glass",
                "Folder hover previews",
                "glass-material",
                p.glass,
            ),
        ];
        let samples = previews
            .into_iter()
            .enumerate()
            .map(|(i, (label, usage, id, glass))| {
                let face = stack()
                    .p(px(space::XL))
                    .gap(px(space::M))
                    .child(icon(Icon::Bookmark, type_size::large(), p.text))
                    .child(TextRole::Title.apply(div()).child("Reading list"))
                    .child(caption(p, "12 saved pages").text_color(p.text_tab));
                let plate = if i == 0 {
                    face.w_full()
                        .rounded(px(radius::panel()))
                        .bg(p.panel)
                        .into_any_element()
                } else {
                    let panel = if i == 1 {
                        glass_panel((id, 0usize), glass, radius::panel(), p)
                    } else {
                        hover_glass_panel((id, 0usize), glass, radius::panel(), p)
                    };
                    panel.w_full().child(face).into_any_element()
                };
                stack()
                    .min_w(px(218.))
                    .max_w_full()
                    .flex_1()
                    .child(self.preview_stage(id, p, row().child(plate)))
                    .child(TextRole::Label.apply(div()).child(label))
                    .child(caption(
                        p,
                        if i == 2 && !glass {
                            "Classic fallback"
                        } else {
                            usage
                        },
                    ))
            });
        let rules = [
            (
                "Reading and editing",
                "Keep text, fields and actions on stable fills.",
            ),
            (
                "Floating controls",
                "Use a single glass layer for navigation or a popover.",
            ),
            (
                "Nested controls",
                "Group related actions. Keep the buttons inside the panel solid.",
            ),
            (
                "High contrast",
                "Use the classic surface when glass is unavailable or contrast is increased.",
            ),
        ];
        stack()
            .gap(px(space::XXXL))
            .debug_selector(|| "gallery-materials".into())
            .child(titled(
                p,
                "Surface materials",
                "Same content and backdrop",
                row().items_start().children(samples),
            ))
            .child(group(
                p,
                "Usage",
                "",
                stack()
                    .gap(px(space::XL))
                    .children(rules.map(|(name, rule)| {
                        row()
                            .items_start()
                            .child(TextRole::Label.apply(div()).w(px(165.)).child(name))
                            .child(div().flex_1().text_color(p.text_tab).child(rule))
                    })),
            ))
    }
}

pub(super) fn metric(p: &Palette, value: impl Into<SharedString>) -> Div {
    caption(p, value)
        .font_family(crate::look::mono_font())
        .text_color(p.text_tab)
}
