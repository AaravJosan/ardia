use std::sync::Arc;
use std::time::Duration;

use ardia_state::model::{TabLayout, TabPin, TileFolder};
use ardia_state::settings::SettingsPatch;
use ardia_state::{Action, PageUpdate, TabId};
use gpui::{AppContext as _, TestAppContext};

use super::support::Browser;
use crate::sidebar::{folders, motion_clock, row_look};

const FOLDER: &str = "fade-folder";
const ICON: &str = "https://icons.example/folder-member.png";

struct Members {
    live: TabId,
    asleep: TabId,
    closed: TabId,
    outside: TabId,
}

fn red_icon() -> Arc<gpui::RenderImage> {
    crate::primitives::favicon::favicon_from_rgba(image::RgbaImage::from_pixel(
        16,
        16,
        image::Rgba([230, 40, 40, 255]),
    ))
}

fn folder_with_quiet_members(
    cx: &mut TestAppContext,
    appearance: &str,
    layout: TabLayout,
) -> (Browser, Members) {
    let browser = Browser::open(cx);
    browser.act(
        cx,
        Action::UpdateSettings {
            patch: SettingsPatch::new()
                .set("appearance", appearance)
                .set("fadeUnloadedTabs", true),
            from_sync: false,
        },
    );
    browser.host.set_favicon_image(ICON, red_icon());
    let outside = browser.active();
    let tabs: Vec<TabId> = [
        "https://live.example/",
        "https://asleep.example/",
        "https://closed.example/",
    ]
    .iter()
    .map(|url| browser.new_tab(cx, url))
    .collect();
    for tab in &tabs {
        browser.act(
            cx,
            Action::UpdatePage {
                tab: tab.clone(),
                update: PageUpdate {
                    favicon: Some(Some(ICON.to_owned())),
                    ..Default::default()
                },
            },
        );
    }
    browser.act(
        cx,
        Action::PinTabs {
            tabs: tabs.clone(),
            pin: Some(TabPin::Tile {
                folder: Some(TileFolder {
                    id: FOLDER.into(),
                    name: "Fade".into(),
                    renamed_at: None,
                }),
            }),
        },
    );
    let members = Members {
        live: tabs[0].clone(),
        asleep: tabs[1].clone(),
        closed: tabs[2].clone(),
        outside,
    };
    browser.act(
        cx,
        Action::ActivateTab {
            tab: members.outside.clone(),
        },
    );
    browser.act(
        cx,
        Action::SleepTabs {
            tabs: vec![members.asleep.clone()],
        },
    );
    browser.act(
        cx,
        Action::UnloadTopApp {
            tab: members.closed.clone(),
        },
    );
    browser.act(
        cx,
        Action::SetTabLayout {
            window: Some(browser.window.clone()),
            layout,
        },
    );
    browser.settle_rows(cx);
    browser.redraw(cx);
    let state = browser.state();
    let faded =
        |tab: &TabId| row_look::row_marks(&state, state.tab(tab.as_str()).expect("member")).faded;
    assert!(
        !faded(&members.live),
        "{appearance}: the live member is not unloaded"
    );
    assert!(
        faded(&members.asleep),
        "{appearance}: the sleeping member is unloaded"
    );
    assert!(
        faded(&members.closed),
        "{appearance}: the closed member is unloaded"
    );
    (browser, members)
}

fn icon_opacity(browser: &Browser, cx: &mut TestAppContext, selector: String) -> f32 {
    let bounds = browser
        .bounds(cx, Box::leak(selector.clone().into_boxed_str()))
        .unwrap_or_else(|| panic!("{selector} is on screen"));
    cx.update_window(browser.handle.into(), |_, window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
        let scale = window.scale_factor();
        let at = bounds.center().scale(scale);
        window
            .rendered_scene()
            .flatten_groups()
            .polychrome_sprites
            .iter()
            .filter(|sprite| sprite.bounds.contains(&at))
            .map(|sprite| sprite.opacity)
            .next_back()
            .unwrap_or_else(|| panic!("{selector} paints its favicon"))
    })
    .expect("the window is open")
}

fn assert_quiet_members_fade(
    browser: &Browser,
    cx: &mut TestAppContext,
    members: &Members,
    label: &str,
    selector: impl Fn(&TabId) -> String,
) {
    let live = icon_opacity(browser, cx, selector(&members.live));
    let asleep = icon_opacity(browser, cx, selector(&members.asleep));
    let closed = icon_opacity(browser, cx, selector(&members.closed));
    assert!(live > 0.0, "{label}: the live member's icon is painted");
    let expected = live * row_look::SLEEPING_ICON_OPACITY;
    for (what, opacity) in [("sleeping", asleep), ("closed", closed)] {
        assert!(
            (opacity - expected).abs() < 1e-3,
            "{label}: the {what} member's icon draws at {opacity}, expected the unloaded fade {expected} (live {live})"
        );
    }
}

#[gpui::test]
fn closed_and_sleeping_top_apps_fade_in_a_closed_folder_tile(cx: &mut TestAppContext) {
    for appearance in ["light", "dark"] {
        let (browser, members) = folder_with_quiet_members(cx, appearance, TabLayout::Sidebar);
        assert_quiet_members_fade(
            &browser,
            cx,
            &members,
            &format!("{appearance} folder tile"),
            |tab| format!("folder-mosaic-icon:{}", tab.as_str()),
        );
    }
}

#[gpui::test]
fn closed_and_sleeping_top_apps_fade_in_an_open_folder_panel(cx: &mut TestAppContext) {
    for appearance in ["light", "dark"] {
        let (browser, members) = folder_with_quiet_members(cx, appearance, TabLayout::Sidebar);
        motion_clock::step_by_hand();
        folders::toggle_folder_panel(
            browser.window.clone(),
            FOLDER.into(),
            Some(members.outside.clone()),
        );
        motion_clock::advance(Duration::from_secs(2));
        browser.redraw(cx);
        assert_quiet_members_fade(
            &browser,
            cx,
            &members,
            &format!("{appearance} folder panel"),
            |tab| format!("folder-member-icon:{}", tab.as_str()),
        );
        folders::close_folder_panel();
        motion_clock::run_freely();
    }
}

#[gpui::test]
fn closed_and_sleeping_top_apps_fade_in_a_horizontal_folder_cell(cx: &mut TestAppContext) {
    for appearance in ["light", "dark"] {
        let (browser, members) = folder_with_quiet_members(cx, appearance, TabLayout::Top);
        assert_quiet_members_fade(
            &browser,
            cx,
            &members,
            &format!("{appearance} horizontal folder"),
            |tab| format!("strip-mosaic-icon:{}", tab.as_str()),
        );
    }
}

#[gpui::test]
fn a_closed_top_app_fades_in_the_horizontal_dock(cx: &mut TestAppContext) {
    for appearance in ["light", "dark"] {
        let browser = Browser::open(cx);
        browser.act(
            cx,
            Action::UpdateSettings {
                patch: SettingsPatch::new()
                    .set("appearance", appearance)
                    .set("fadeUnloadedTabs", true),
                from_sync: false,
            },
        );
        browser.host.set_favicon_image(ICON, red_icon());
        let outside = browser.active();
        let tiles: Vec<TabId> = ["https://live.example/", "https://closed.example/"]
            .iter()
            .map(|url| browser.new_tab(cx, url))
            .collect();
        for tab in &tiles {
            browser.act(
                cx,
                Action::UpdatePage {
                    tab: tab.clone(),
                    update: PageUpdate {
                        favicon: Some(Some(ICON.to_owned())),
                        ..Default::default()
                    },
                },
            );
        }
        browser.act(
            cx,
            Action::PinTabs {
                tabs: tiles.clone(),
                pin: Some(TabPin::TILE),
            },
        );
        browser.act(cx, Action::ActivateTab { tab: outside });
        browser.act(
            cx,
            Action::UnloadTopApp {
                tab: tiles[1].clone(),
            },
        );
        browser.act(
            cx,
            Action::SetTabLayout {
                window: Some(browser.window.clone()),
                layout: TabLayout::Top,
            },
        );
        browser.settle_rows(cx);
        browser.redraw(cx);
        let live = icon_opacity(&browser, cx, format!("strip-pin-icon:{}", tiles[0]));
        let closed = icon_opacity(&browser, cx, format!("strip-pin-icon:{}", tiles[1]));
        let expected = live * row_look::SLEEPING_ICON_OPACITY;
        assert!(
            live > 0.0 && (closed - expected).abs() < 1e-3,
            "{appearance}: a closed dock Top App draws at {closed}, expected {expected} (live {live})"
        );
    }
}
