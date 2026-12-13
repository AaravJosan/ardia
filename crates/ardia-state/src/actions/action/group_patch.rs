use super::*;

const CHROMIUM_GROUP_ID: &str = "chromiumGroupId";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GroupPatch {
    pub chromium_group_id: Option<String>,
    pub name: Option<String>,
    pub icon: Option<Option<String>>,
    pub color: Option<Option<GroupColor>>,
    pub collapsed: Option<bool>,
    pub pinned: Option<bool>,
    pub shown_tab_ids: Option<Vec<TabId>>,
}

impl TabGroup {
    pub fn chromium_group_id(&self) -> Option<&str> {
        self.extra.get(CHROMIUM_GROUP_ID)?.as_str()
    }

    pub(crate) fn set_chromium_group_id(&mut self, id: String) {
        self.extra.insert(CHROMIUM_GROUP_ID.into(), id.into());
    }
}
