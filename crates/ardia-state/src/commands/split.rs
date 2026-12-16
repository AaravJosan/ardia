use super::Command;
use crate::splits::PaneDirection;
use crate::{Action, BrowserState, TabId, WindowId};

impl Command {
    pub fn split_action(
        self,
        state: &BrowserState,
        window: Option<WindowId>,
        tab: Option<TabId>,
    ) -> Result<Action, &'static str> {
        use Command::*;
        let direction = match self {
            FocusNextPane | FocusPreviousPane => {
                return Ok(Action::FocusPane {
                    window: window.ok_or("there's no window")?,
                    delta: if self == FocusNextPane { 1 } else { -1 },
                });
            }
            RemoveFromSplitView | ExitSplitView => {
                let tab = tab.ok_or("there's no tab")?;
                let split = state
                    .split_of(tab.as_str())
                    .ok_or("the tab isn't in a split view")?;
                return Ok(if self == RemoveFromSplitView {
                    Action::RemoveFromSplit { tab }
                } else {
                    Action::Unsplit {
                        split: split.id.clone(),
                    }
                });
            }
            MoveSplitPaneLeft => PaneDirection::Left,
            MoveSplitPaneRight => PaneDirection::Right,
            MoveSplitPaneUp => PaneDirection::Up,
            MoveSplitPaneDown => PaneDirection::Down,
            _ => return Err("not a split pane command"),
        };
        Ok(Action::MovePane {
            tab: tab.ok_or("there's no tab")?,
            direction,
        })
    }
}
