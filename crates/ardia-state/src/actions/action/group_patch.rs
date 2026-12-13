use super::*;
use crate::json::Fields;

const CLOSED_CHROMIUM_IDS: &str = "chromiumGroupIds";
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
    pub(crate) fn reopened_id(taken: &groups::Groups, id: &GroupId, ids: &IdGen) -> GroupId {
        if taken.contains_key(id) {
            ids.group()
        } else {
            id.clone()
        }
    }

    pub(crate) fn closed_chromium_ids<'a>(
        groups: &groups::Groups,
        ids: impl Iterator<Item = &'a GroupId>,
    ) -> Fields {
        let tokens: Fields = ids
            .filter_map(|id| {
                let token = groups.get(id)?.chromium_group_id()?;
                Some((id.to_string(), token.into()))
            })
            .collect();
        let mut extra = Fields::new();
        if !tokens.is_empty() {
            extra.insert(CLOSED_CHROMIUM_IDS.into(), tokens.into());
        }
        extra
    }

    pub(crate) fn restore_chromium_id(&mut self, extra: &Fields, original: &GroupId) {
        if let Some(token) = extra
            .get(CLOSED_CHROMIUM_IDS)
            .and_then(|tokens| tokens.get(original.as_str()))
            .and_then(|token| token.as_str())
        {
            self.set_chromium_group_id(token.to_owned());
        }
    }

    pub fn chromium_group_id(&self) -> Option<&str> {
        self.extra.get(CHROMIUM_GROUP_ID)?.as_str()
    }

    pub(crate) fn set_chromium_group_id(&mut self, id: String) {
        self.extra.insert(CHROMIUM_GROUP_ID.into(), id.into());
    }
}
