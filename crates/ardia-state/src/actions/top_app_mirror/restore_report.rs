use super::*;
use serde_json::{Map, Value, json};

pub(super) const EVENT: &str = "top_apps_restore_parked";

#[derive(Debug, PartialEq, Eq)]
pub(super) struct Parked {
    pub(super) profiles: usize,
    pub(super) tiles: usize,
}

pub(super) fn parked_after_restore(
    s: &BrowserState,
    windows: &[WindowId],
    sharing: &[Vec<ProfileId>],
) -> Parked {
    let mut counted: HashSet<&ProfileId> = HashSet::new();
    let mut parked = Parked {
        profiles: 0,
        tiles: 0,
    };
    for window in windows.iter().filter_map(|id| regular(s.windows.get(id))) {
        let represented = profiles_of(s, window);
        for profile in sharing
            .iter()
            .flatten()
            .filter(|p| represented.contains(*p))
        {
            if !counted.insert(profile) {
                continue;
            }
            let tiles = s.persisted.parked_pins.get(profile).map_or(0, |park| {
                park.tabs.iter().filter(|p| is_parked_tile(p)).count()
            });
            if tiles > 0 {
                parked.profiles += 1;
                parked.tiles += tiles;
            }
        }
    }
    parked
}

fn kind_name(kind: WindowRestore) -> &'static str {
    match kind {
        WindowRestore::Session => "session_load",
        WindowRestore::History => "window_reopen",
    }
}

pub(super) fn report(
    s: &BrowserState,
    windows: &[WindowId],
    sharing: &[Vec<ProfileId>],
    kind: WindowRestore,
    emit: impl FnOnce(&'static str, Map<String, Value>),
) {
    let parked = parked_after_restore(s, windows, sharing);
    if parked.tiles == 0 {
        return;
    }
    let mut props = Map::new();
    props.insert("level".into(), json!("warn"));
    props.insert("restore".into(), json!(kind_name(kind)));
    props.insert("profiles".into(), json!(parked.profiles));
    props.insert("parked_tiles".into(), json!(parked.tiles));
    emit(EVENT, props);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::TabId;
    use crate::actions::{Action, NewTab, Tx};
    use crate::closed::{ParkedPins, ParkedTab};
    use crate::ids::IdGen;
    use crate::model::TabPin;
    use crate::persistence::session::{LoadOptions, SessionData};
    use crate::profiles::Profile;
    use crate::tabs::Tab;

    const NOW: i64 = 1_800_000_000_000;

    struct Scene {
        state: BrowserState,
        window: WindowId,
        work: ProfileId,
        ids: IdGen,
    }

    fn add_sharing_profile(state: &mut BrowserState, id: &str) -> ProfileId {
        let id = ProfileId::new(id);
        let mut profile = Profile::new(id.clone(), id.as_str(), ardia_theme::ProfileColor::Plum, 0);
        profile.share_top_apps = true;
        profile.data_id = Some(ProfileId::default_profile().to_string());
        Arc::make_mut(&mut state.profiles).insert(id.clone(), Arc::new(profile));
        Arc::make_mut(&mut state.profile_order).push(id.clone());
        id
    }

    fn scene() -> Scene {
        let ids = IdGen::with_launch("report");
        let mut state = BrowserState::from_session(SessionData::fresh(LoadOptions::default()), NOW);
        let work = add_sharing_profile(&mut state, "work");
        let default = ProfileId::default_profile();
        let personal = Arc::make_mut(&mut state.profiles)
            .get_mut(&default)
            .expect("the default profile");
        Arc::make_mut(personal).share_top_apps = true;
        let window = state
            .apply(
                Action::OpenWindow {
                    kind: WindowKind::Main,
                    profile: None,
                    url: None,
                    frame: None,
                },
                NOW,
                &ids,
            )
            .expect("a window")
            .window
            .expect("a window id");
        state
            .apply(
                Action::SwitchProfile {
                    window: window.clone(),
                    profile: work.clone(),
                },
                NOW,
                &ids,
            )
            .expect("switch to work");
        state
            .apply(
                Action::NewTab {
                    window: window.clone(),
                    tab: NewTab {
                        url: Some("https://work.example/".into()),
                        ..NewTab::default()
                    },
                },
                NOW,
                &ids,
            )
            .expect("a work tab");
        let represented = profiles_of(&state, &state.windows[&window]);
        assert!(represented.contains(&default) && represented.contains(&work));
        Scene {
            state,
            window,
            work,
            ids,
        }
    }

    fn parked(profile: &ProfileId, key: &str, pin: TabPin) -> ParkedTab {
        let mut tab = Tab::new(
            TabId::from(key),
            WindowId::from(""),
            profile.clone(),
            format!("https://{key}.example/"),
            0,
        );
        tab.pinned_url = Some(tab.url.clone());
        tab.pin = Some(pin);
        ParkedTab {
            snapshot: tab.snapshot(),
            id: key.to_owned(),
            group_id: None,
            restore_from: None,
        }
    }

    fn park(state: &mut BrowserState, profile: &ProfileId, tabs: Vec<ParkedTab>) {
        Arc::make_mut(&mut state.persisted).parked_pins.insert(
            profile.clone(),
            ParkedPins {
                tabs,
                groups: Vec::new(),
                splits: None,
            },
        );
    }

    fn reported(
        scene: &Scene,
        windows: &[WindowId],
        kind: WindowRestore,
    ) -> Vec<(&'static str, Value)> {
        let mut sent = Vec::new();
        report(
            &scene.state,
            windows,
            &top_app_circles(&scene.state),
            kind,
            |event, props| sent.push((event, Value::Object(props))),
        );
        sent
    }

    #[test]
    fn tiles_still_parked_for_a_represented_sharing_profile_are_reported_once() {
        let mut scene = scene();
        let work = scene.work.clone();
        let tiles = vec![
            parked(&work, "mail", TabPin::TILE),
            parked(&work, "news", TabPin::TILE),
            parked(&work, "notes", TabPin::Row),
        ];
        park(&mut scene.state, &work, tiles);
        let window = scene.window.clone();
        let both = [window.clone(), window];
        let session = reported(&scene, &both, WindowRestore::Session);
        assert_eq!(
            session,
            [(
                "top_apps_restore_parked",
                json!({
                    "level": "warn",
                    "restore": "session_load",
                    "profiles": 1,
                    "parked_tiles": 2,
                })
            )]
        );
        let reopened = reported(&scene, &both, WindowRestore::History);
        assert_eq!(reopened[0].1["restore"], json!("window_reopen"));
    }

    #[test]
    fn the_report_names_no_page_tile_or_profile() {
        let mut scene = scene();
        let work = scene.work.clone();
        park(
            &mut scene.state,
            &work,
            vec![parked(&work, "mail", TabPin::TILE)],
        );
        let sent = reported(&scene, &[scene.window.clone()], WindowRestore::Session);
        let text = sent[0].1.to_string();
        for private in ["mail", "example", "work", "default", "https"] {
            assert!(!text.contains(private), "{private} leaked into {text}");
        }
    }

    #[test]
    fn nothing_is_reported_when_no_represented_sharing_profile_has_a_parked_tile() {
        let mut scene = scene();
        let work = scene.work.clone();
        park(
            &mut scene.state,
            &work,
            vec![parked(&work, "notes", TabPin::Row)],
        );
        let away = add_sharing_profile(&mut scene.state, "away");
        park(
            &mut scene.state,
            &away,
            vec![parked(&away, "mail", TabPin::TILE)],
        );
        let window = scene.window.clone();
        assert!(reported(&scene, &[window], WindowRestore::Session).is_empty());
        assert!(reported(&scene, &[], WindowRestore::Session).is_empty());
        assert!(reported(&scene, &[WindowId::from("gone")], WindowRestore::Session).is_empty());
    }

    #[test]
    fn a_restore_leaves_no_parked_tile_to_report() {
        let mut scene = scene();
        let work = scene.work.clone();
        let tiles = vec![
            parked(&work, "mail", TabPin::TILE),
            parked(&work, "news", TabPin::TILE),
        ];
        park(&mut scene.state, &work, tiles);
        let sharing = top_app_circles(&scene.state);
        let window = scene.window.clone();
        let waiting = parked_after_restore(&scene.state, std::slice::from_ref(&window), &sharing);
        assert_eq!(
            waiting,
            Parked {
                profiles: 1,
                tiles: 2
            }
        );
        let before = BrowserState::from_session(SessionData::fresh(LoadOptions::default()), NOW);
        let mut after = scene.state.clone();
        let mut tx = Tx::new(&mut after, NOW, &scene.ids);
        tx.window_restore = Some(WindowRestore::Session);
        assert_eq!(tx.restore_shared_top_apps(&before), vec![work]);
        let left = parked_after_restore(tx.s, &[window], &sharing);
        assert_eq!(
            left,
            Parked {
                profiles: 0,
                tiles: 0
            }
        );
    }
}
