use super::{ToolbarInk, dark_site_glass, glass_lit, glass_rest};
use crate::primitives::theme_bridge::hsla;
use crate::scale::px;
use gpui::{Hsla, IntoElement, ParentElement, Styled, div, prelude::*};

#[derive(IntoElement)]
pub(super) struct AddressGlass {
    radius: f32,
    tint: Hsla,
    fallback: Hsla,
    dark: bool,
}

impl gpui::RenderOnce for AddressGlass {
    fn render(self, window: &mut gpui::Window, _: &mut gpui::App) -> impl IntoElement {
        let plate = div().absolute().inset_0().rounded(px(self.radius));
        if window.composites_liquid_glass() {
            return plate.child(crate::primitives::glass::interactive_plate(
                "address-glass",
                self.radius,
                self.tint,
            ));
        }
        plate.bg(self.fallback).when(self.dark, |this| {
            this.shadow(crate::primitives::glass::surface_edge_glow())
                .children(crate::primitives::glass::surface_rim(
                    true,
                    self.radius,
                    crate::primitives::glass::SURFACE_GLASS_RIM_DARK,
                ))
        })
    }
}

pub(super) fn address_glass(
    ink: &ToolbarInk,
    look: &crate::look::Look,
    radius: f32,
    hovered: bool,
) -> AddressGlass {
    use crate::primitives::glass::{GlassState, control_glass_tint};
    let dark = dark_site_glass(ink);
    let state = if hovered {
        GlassState::Lit
    } else {
        GlassState::Rest
    };
    let tint = control_glass_tint(&look.theme, state, look.glass_tint);
    let base = if dark {
        glass_rest(ink)
    } else {
        hsla(ardia_theme::tokens::GLASS_ADDRESS_WASH)
    };
    AddressGlass {
        radius,
        tint: Hsla {
            a: crate::primitives::glass::GlassRole::Command.opacity(),
            ..base.blend(hsla(tint))
        },
        fallback: if hovered {
            glass_lit(ink, look)
        } else {
            glass_rest(ink)
        },
        dark,
    }
}
