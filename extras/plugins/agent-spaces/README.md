# Agent Spaces

An opt-in Plugins v3 prototype for Ardia's left dock. It runs two scripted research tasks, Learn Rust and Explore web layouts. Each opens three documentation pages at four-second intervals. Progress counts tabs opened, not pages loaded. There is no model or external agent connection.

Copy this folder to `~/.config/ardia/plugins/agent-spaces`, then review and enable Agent Spaces in Settings → Plugins. It requests Chrome UI and Tabs access. Nothing starts until you choose Start.

- Select a group heading to collapse or expand it. The count stays visible while the task continues.
- Take over stops future opens and activates the latest available task tab. Selecting a source does the same for that tab.
- Stop cancels queued work. A tab already requested from Ardia may still open.
- Dismiss removes a finished group. All tabs remain in the standard sidebar.

Tasks live in memory and follow the focused window and profile. Moving a tab out of that scope or closing it removes it from handoff choices. Turning off the plugin clears the groups and leaves the tabs open.

Run `node --test extras/plugins/agent-spaces/task.test.mjs` with Node 24 from the repository root.
