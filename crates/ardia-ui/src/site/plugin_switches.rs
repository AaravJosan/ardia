use ardia_state::tabs::Tab;

use crate::plugins::page_bars::{set_switch, switch_rows};
use crate::site::spec::{RowSpec, Run};
use crate::window::chrome::Chrome;

pub fn rows(c: &Chrome, tab: &Tab, url: &str) -> Vec<RowSpec> {
    if tab.profile_id.is_incognito() {
        return Vec::new();
    }
    switch_rows(&c.host.plugin_site_controls(), c.state, url)
        .into_iter()
        .map(|row| RowSpec {
            id: format!("site-switch:{}/{}", row.plugin, row.switch.key),
            symbol: row.switch.icon.clone().into(),
            title: row.switch.title.clone(),
            value: if row.on { "On" } else { "Off" }.to_owned(),
            on: row.on,
            run: Some(Run::Msgs(set_switch(
                c.state,
                &row.plugin,
                &row.switch.key,
                url,
                !row.on,
            ))),
        })
        .collect()
}
