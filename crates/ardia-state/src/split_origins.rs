use crate::groups::{GroupColor, MAX_GROUP_DEPTH, TabGroup};
use crate::ids::{GroupId, TabId, is_own_id};
use crate::json;
use crate::model::{Millis, TabPin};
use indexmap::IndexMap;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use std::collections::HashSet;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OriginGroup {
    pub id: GroupId,
    #[serde(default, deserialize_with = "json::lenient")]
    pub name: String,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "json::lenient"
    )]
    pub icon: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "group_color"
    )]
    pub color: Option<GroupColor>,
    #[serde(
        default,
        skip_serializing_if = "json::is_false",
        deserialize_with = "json::lenient"
    )]
    pub collapsed: bool,
    #[serde(
        default,
        skip_serializing_if = "json::is_false",
        deserialize_with = "json::lenient"
    )]
    pub pinned: bool,
    #[serde(default, deserialize_with = "json::millis")]
    pub created_at: Millis,
    #[serde(
        default,
        skip_serializing_if = "json::is_false",
        serialize_with = "json::serialize_true",
        deserialize_with = "json::true_flag"
    )]
    pub auto_ungroup: bool,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "json::lenient"
    )]
    pub pinned_opener_id: Option<TabId>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "json::lenient"
    )]
    pub pin_key: Option<String>,
}

impl OriginGroup {
    pub fn from_group(group: &TabGroup) -> Self {
        Self {
            id: group.id.clone(),
            name: group.name.clone(),
            icon: group.icon.clone(),
            color: group.color,
            collapsed: group.collapsed,
            pinned: group.pinned,
            created_at: group.created_at,
            auto_ungroup: group.auto_ungroup,
            pinned_opener_id: group.pinned_opener_id.clone(),
            pin_key: group.pin_key.clone(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PaneOrigin {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "deserialize_pin"
    )]
    pub pin: Option<TabPin>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "json::lenient"
    )]
    pub pinned_url: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "json::lenient"
    )]
    pub pin_key: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Vec::is_empty",
        deserialize_with = "deserialize_origin_groups"
    )]
    pub groups: Vec<OriginGroup>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "json::lenient"
    )]
    pub before: Option<TabId>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "json::lenient"
    )]
    pub after: Option<TabId>,
    #[serde(default, deserialize_with = "json::lenient")]
    pub index: usize,
}

pub type PaneOrigins = IndexMap<TabId, PaneOrigin>;

fn deserialize_pin<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<TabPin>, D::Error> {
    let value = Value::deserialize(deserializer)?;
    Ok(TabPin::from_value(&value))
}

fn group_color<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<GroupColor>, D::Error> {
    let value = Value::deserialize(deserializer)?;
    Ok(value.as_str().and_then(GroupColor::from_key))
}

fn deserialize_origin_groups<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Vec<OriginGroup>, D::Error> {
    let value = Value::deserialize(deserializer)?;
    let Some(items) = value.as_array() else {
        return Ok(Vec::new());
    };
    let mut out = Vec::new();
    for item in items.iter().take(MAX_GROUP_DEPTH + 1) {
        let Some(id_ok) = item.as_object().map(|o| json::own_id(o.get("id"))) else {
            continue;
        };
        if !id_ok {
            continue;
        }
        if let Ok(group) = serde_json::from_value::<OriginGroup>(item.clone()) {
            out.push(group);
        }
    }
    Ok(out)
}

pub(crate) fn deserialize_origins<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<PaneOrigins, D::Error> {
    let value = Value::deserialize(deserializer)?;
    let Some(map) = value.as_object() else {
        return Ok(PaneOrigins::new());
    };
    let mut out = PaneOrigins::new();
    for (key, entry) in map {
        if !is_own_id(key) {
            continue;
        }
        if let Ok(origin) = serde_json::from_value::<PaneOrigin>(entry.clone()) {
            out.insert(TabId::new(key), origin);
        }
    }
    Ok(out)
}

pub(crate) fn mirror_split(
    view: &crate::splits::SplitView,
    slots: Vec<crate::splits::SplitSlot>,
) -> crate::splits::SplitView {
    crate::splits::SplitView::new(
        view.id.clone(),
        view.window_id.clone(),
        view.orientation,
        slots,
    )
}

pub(crate) fn pruned_origins(origins: &PaneOrigins, gone: &HashSet<TabId>) -> PaneOrigins {
    if origins.is_empty() {
        return PaneOrigins::new();
    }
    let mut kept = origins.clone();
    kept.retain(|tab, _| !gone.contains(tab));
    kept
}
