use super::{CTRL, DOWN, LEFT, MenuItem, OPT, RIGHT, SHIFT, UP, command, submenu};

pub(super) fn build() -> MenuItem {
    submenu(
        "Split View",
        vec![
            command("Open Split Pane", "openSplitPane")
                .key("=", CTRL | SHIFT)
                .item(),
            command("Open Split Pane Below", "openSplitPaneBelow")
                .key("-", CTRL | SHIFT)
                .item(),
            command("Focus Next Split Pane", "focusNextPane")
                .key("]", CTRL | SHIFT)
                .item(),
            command("Focus Previous Split Pane", "focusPreviousPane")
                .key("[", CTRL | SHIFT)
                .item(),
            command("Move Split Pane Left", "moveSplitPaneLeft")
                .key(LEFT, CTRL | OPT)
                .item(),
            command("Move Split Pane Right", "moveSplitPaneRight")
                .key(RIGHT, CTRL | OPT)
                .item(),
            command("Move Split Pane Up", "moveSplitPaneUp")
                .key(UP, CTRL | OPT)
                .item(),
            command("Move Split Pane Down", "moveSplitPaneDown")
                .key(DOWN, CTRL | OPT)
                .item(),
            command("Remove from Split View", "removeFromSplitView")
                .key("w", CTRL | SHIFT)
                .item(),
            command("Exit Split View", "exitSplitView")
                .key("w", CTRL | OPT | SHIFT)
                .item(),
        ],
    )
}
