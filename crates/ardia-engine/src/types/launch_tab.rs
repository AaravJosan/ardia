use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::{EngineProfileId, EngineTabId, EngineWindowId};
use crate::EngineResult;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenTab {
    pub url: String,
    pub profile: EngineProfileId,
    pub foreground: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub container: Option<String>,
}

pub trait LaunchTabs {
    fn prepare_launch_tab(&self, request: &OpenTab, history: Option<&str>) -> EngineResult<bool>;
    fn adopt_launch_tab(
        &self,
        window: EngineWindowId,
        request: &OpenTab,
    ) -> EngineResult<Option<EngineTabId>>;
    fn discard_launch_tab(&self, profile: EngineProfileId) -> EngineResult<()>;
}

impl OpenTab {
    pub(crate) fn prepare_request(&self, history: Option<&str>) -> Value {
        json!({"op": "prepareLaunchTab", "url": self.url, "container": self.container, "state": history})
    }

    pub(crate) fn adopt_request(&self) -> Value {
        json!({"op": "adoptLaunchTab", "profile": self.profile, "container": self.container})
    }
}
