use super::{SelectedTabGlowSetting, Settings, SleepUnusedTabsAfter, UnloadProfilesAfter};

impl SelectedTabGlowSetting {
    pub const fn glow(self) -> ardia_theme::SelectedTabGlow {
        match self {
            SelectedTabGlowSetting::Full => ardia_theme::SelectedTabGlow::Full,
            SelectedTabGlowSetting::Soft => ardia_theme::SelectedTabGlow::Soft,
            SelectedTabGlowSetting::Off => ardia_theme::SelectedTabGlow::Off,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OnLaunch {
    KeepWindowsAndTabs,
    KeepTabsUnloaded,
    StartFresh,
}

impl Settings {
    pub const fn on_launch(&self) -> OnLaunch {
        match (self.restore_session, self.restore_tabs_unloaded) {
            (false, _) => OnLaunch::StartFresh,
            (true, true) => OnLaunch::KeepTabsUnloaded,
            (true, false) => OnLaunch::KeepWindowsAndTabs,
        }
    }
}

impl SleepUnusedTabsAfter {
    pub const fn hours(self) -> Option<u64> {
        match self {
            SleepUnusedTabsAfter::Never => None,
            SleepUnusedTabsAfter::OneHour => Some(1),
            SleepUnusedTabsAfter::FourHours => Some(4),
            SleepUnusedTabsAfter::TwelveHours => Some(12),
            SleepUnusedTabsAfter::OneDay => Some(24),
        }
    }
}

impl UnloadProfilesAfter {
    pub const fn minutes(self) -> Option<u32> {
        match self {
            UnloadProfilesAfter::Never => None,
            UnloadProfilesAfter::FiveMinutes => Some(5),
            UnloadProfilesAfter::FifteenMinutes => Some(15),
            UnloadProfilesAfter::OneHour => Some(60),
            UnloadProfilesAfter::TwoHours => Some(120),
        }
    }
}
