use super::SlotId;

impl SlotId {
    pub const fn accepts_key(self) -> bool {
        matches!(
            self,
            Self::SidebarPinned
                | Self::SidebarTabs
                | Self::SidebarTabRow
                | Self::SidebarGroupRow
                | Self::TabStripTab
                | Self::ToolbarRoot
                | Self::ToolbarLeading
                | Self::ToolbarOmnibox
                | Self::ToolbarTrailing
                | Self::ToolbarExtensions
                | Self::OmniboxResultRow
                | Self::ContentRoot
                | Self::ContentTopBar
                | Self::ContentBottomBar
                | Self::ContentStatusBar
                | Self::ContentSplitDivider
                | Self::ContentOverlay
                | Self::NewTabRoot
                | Self::MenusTab
                | Self::MenusGroup
                | Self::MenusPage
        )
    }

    pub const fn horizontal(self) -> bool {
        matches!(
            self,
            SlotId::SidebarGroupRow
                | SlotId::TabStripTab
                | SlotId::OmniboxInput
                | SlotId::OmniboxResultRow
                | SlotId::ContentTopBar
                | SlotId::ContentBottomBar
                | SlotId::ContentStatusBar
                | SlotId::TabStripRoot
                | SlotId::TabStripLeading
                | SlotId::TabStripTrailing
                | SlotId::ToolbarRoot
                | SlotId::ToolbarLeading
                | SlotId::ToolbarOmnibox
                | SlotId::ToolbarTrailing
                | SlotId::ToolbarExtensions
                | SlotId::DockTop
                | SlotId::DockBottom
        )
    }

    pub const fn layered(self) -> bool {
        matches!(
            self,
            SlotId::WindowRoot
                | SlotId::ContentOverlay
                | SlotId::ContentRoot
                | SlotId::ContentSplitDivider
                | SlotId::NewTabRoot
        )
    }
}
