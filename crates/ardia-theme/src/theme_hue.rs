use crate::RgbaColor;
use crate::profile_theme::Theme;

impl Theme {
    pub fn hue(&self) -> RgbaColor {
        self.backdrop.tint.color
    }

    pub fn power_up_hue(&self) -> RgbaColor {
        self.power_up_color.unwrap_or_else(|| self.hue())
    }
}
