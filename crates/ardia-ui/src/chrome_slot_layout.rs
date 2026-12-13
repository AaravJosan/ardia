use super::SlotId;

impl SlotId {
    pub const fn accepts_key(self) -> bool {
        matches!(
            self,
            Self::PageRoot
                | Self::BookmarksRoot
                | Self::DownloadsRoot
                | Self::HistoryRoot
                | Self::SettingsRoot
                | Self::SettingsSection
                | Self::TabHoverCard
                | Self::FindBar
                | Self::PeekRoot
                | Self::ComponentButton
                | Self::SidebarPinned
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
            SlotId::ComponentButton
                | SlotId::BookmarksBar
                | SlotId::SidebarGroupRow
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
            SlotId::PageRoot
                | SlotId::BookmarksRoot
                | SlotId::DownloadsRoot
                | SlotId::HistoryRoot
                | SlotId::SettingsRoot
                | SlotId::OnboardingRoot
                | SlotId::TabSwitcherRoot
                | SlotId::ToastRoot
                | SlotId::PeekRoot
                | SlotId::SidebarLayout
                | SlotId::WindowRoot
                | SlotId::ContentOverlay
                | SlotId::ContentRoot
                | SlotId::ContentSplitDivider
                | SlotId::NewTabRoot
        )
    }
}
