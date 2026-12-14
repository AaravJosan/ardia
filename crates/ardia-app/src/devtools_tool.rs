use ardia_state::TabId;
use ardia_ui::{DevToolsPanel, DevToolsTool};

use crate::app_commands::{IDC_DEV_TOOLS_CONSOLE, IDC_DEV_TOOLS_INSPECT, show_web_inspector};
use crate::coordinator::AppCoordinator;
use crate::webkit::page_file::InspectorPanel;

pub fn chrome_command_for_panel(panel: DevToolsPanel) -> i32 {
    match panel {
        DevToolsPanel::Console => IDC_DEV_TOOLS_CONSOLE,
        DevToolsPanel::Inspect => IDC_DEV_TOOLS_INSPECT,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolStep {
    Close,
    Show(&'static str),
    TogglePicker,
}

pub fn devtools_tool_step(tool: DevToolsTool, open: bool, shown: Option<DevToolsTool>) -> ToolStep {
    match tool {
        DevToolsTool::Inspect => ToolStep::TogglePicker,
        DevToolsTool::Console | DevToolsTool::Network if open && shown == Some(tool) => {
            ToolStep::Close
        }
        DevToolsTool::Console => ToolStep::Show("console"),
        DevToolsTool::Network => ToolStep::Show("network"),
    }
}

impl AppCoordinator {
    pub(crate) fn toggle_devtools(&self, tab: TabId) {
        if self.runs_in_webkit(&tab) {
            let _ = crate::app_commands::show_web_inspector(
                &tab,
                crate::webkit::page_file::InspectorPanel::Toggle,
            );
            return;
        }
        let open = self.devtools_open(&tab);
        self.with_engine_tab(&tab, "toggle DevTools", |engine, id| {
            if open {
                engine.close_devtools(id)
            } else {
                engine.show_devtools(id)
            }
        });
    }

    pub fn run_devtools_tool(&self, tab: &TabId, tool: DevToolsTool) -> Result<(), String> {
        if self.runs_in_webkit(tab) {
            return show_web_inspector(
                tab,
                match tool {
                    DevToolsTool::Console => InspectorPanel::Console,
                    DevToolsTool::Network => InspectorPanel::Toggle,
                    DevToolsTool::Inspect => InspectorPanel::Inspect,
                },
            );
        }
        let (Some(engine), Some(engine_tab)) = (self.engine(), self.engine_tab(tab)) else {
            return Err("the page isn't open in the engine".into());
        };
        let step = {
            let bridge = self.bridge.lock();
            devtools_tool_step(
                tool,
                bridge.runtime(tab).engine.devtools_open,
                bridge.runtime(tab).engine.devtools_tool,
            )
        };
        let shown = match step {
            ToolStep::Close => {
                ardia_telemetry::counts::count("devtools_page_bar_closes");
                engine
                    .close_devtools(engine_tab)
                    .map_err(|e| e.to_string())?;
                None
            }
            ToolStep::Show(panel) => {
                ardia_telemetry::counts::count("devtools_page_bar_panel_shows");
                engine
                    .show_devtools_panel(engine_tab, panel)
                    .map_err(|e| e.to_string())?;
                Some(tool)
            }
            ToolStep::TogglePicker => {
                self.show_devtools_for(tab, DevToolsPanel::Inspect)?;
                None
            }
        };
        self.bridge.lock().runtime_mut(tab).engine.devtools_tool = shown;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn page_bar_devtools_buttons_switch_panels_and_close_only_their_own() {
        use super::{ToolStep, devtools_tool_step};
        use ardia_ui::DevToolsTool::{Console, Inspect, Network};
        assert_eq!(
            devtools_tool_step(Console, false, None),
            ToolStep::Show("console")
        );
        assert_eq!(
            devtools_tool_step(Console, true, Some(Console)),
            ToolStep::Close
        );
        assert_eq!(
            devtools_tool_step(Network, true, Some(Console)),
            ToolStep::Show("network")
        );
        assert_eq!(
            devtools_tool_step(Network, true, Some(Network)),
            ToolStep::Close
        );
        assert_eq!(
            devtools_tool_step(Console, true, Some(Network)),
            ToolStep::Show("console")
        );
        assert_eq!(
            devtools_tool_step(Console, false, Some(Console)),
            ToolStep::Show("console")
        );
        assert_eq!(
            devtools_tool_step(Network, true, Some(Inspect)),
            ToolStep::Show("network")
        );
        assert_eq!(
            devtools_tool_step(Inspect, true, Some(Console)),
            ToolStep::TogglePicker
        );
    }
}
