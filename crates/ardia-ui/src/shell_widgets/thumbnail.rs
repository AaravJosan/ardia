use super::*;
use crate::window::viewports::tab_viewport;
use ardia_state::TabId;

pub struct TabViewportWidget {
    pub allowed: bool,
}

impl NativeWidget for TabViewportWidget {
    fn props_type(&self) -> &str {
        "{ tabId: string; radius?: number }"
    }

    fn doc(&self) -> Option<&str> {
        Some(
            "Shows a live browser tab. The first viewport of a tab in a frame gets its page; later ones show a placeholder.",
        )
    }

    fn render(&self, cx: WidgetContext<'_>, _: &mut Window, _: &mut App) -> AnyElement {
        if !self.allowed {
            ardia_telemetry::counts::count("shell_tab_viewports_refused");
            return styled(
                div().debug_selector(|| "tab-viewport-refused".to_owned()),
                cx.style,
            )
            .into_any_element();
        }
        let Some(tab) = cx
            .prop_str("tabId")
            .filter(|tab| !tab.is_empty() && tab.len() <= 256)
        else {
            return styled(div(), cx.style).into_any_element();
        };
        let radius = finite(cx.prop_f64("radius"), 0.0, 64.0, 0.0);
        styled(div().relative(), cx.style)
            .child(tab_viewport(TabId::new(tab)).radius(radius))
            .into_any_element()
    }
}

pub(super) struct TabThumbnailWidget(pub(super) bool);

fn cached_picture(id: &str, window: &Window, app: &App) -> Option<Arc<gpui::RenderImage>> {
    let root = window.root::<crate::BrowserWindowView>()??;
    let view = root.read(app);
    let browser = view.state.window(view.window_id.as_str())?;
    let tab = view.state.tab(id)?;
    if browser.kind == ardia_state::windows::WindowKind::Incognito
        || tab.profile_id.is_incognito()
        || tab.profile_id != browser.profile_id
        || tab.window_id != browser.id
        || tab.url.is_empty()
        || !browser.tab_ids.contains(&tab.id)
    {
        return None;
    }
    view.thumbnail_visible.set(true);
    view.host.tab_picture(&tab.id)
}

impl NativeWidget for TabThumbnailWidget {
    fn props_type(&self) -> &str {
        "{ tabId: string; radius?: number }"
    }

    fn doc(&self) -> Option<&str> {
        Some(
            "Displays a cached preview of a tab in the current non-private window and profile. Empty if unavailable. Requires the same permission as TabViewport.",
        )
    }

    fn render(&self, cx: WidgetContext<'_>, window: &mut Window, app: &mut App) -> AnyElement {
        let picture = cx
            .prop_str("tabId")
            .filter(|tab| self.0 && !tab.is_empty() && tab.len() <= 256)
            .and_then(|id| cached_picture(id, window, app));
        let radius = finite(cx.prop_f64("radius"), 0.0, 64.0, 0.0);
        styled(div().relative().overflow_hidden(), cx.style)
            .when_some(picture, |element, picture| {
                element.debug_selector(|| "tab-thumbnail".into()).child(
                    gpui::img(gpui::ImageSource::Render(picture))
                        .absolute()
                        .inset_0()
                        .size_full()
                        .rounded(px(radius))
                        .object_fit(gpui::ObjectFit::Cover),
                )
            })
            .into_any_element()
    }
}
