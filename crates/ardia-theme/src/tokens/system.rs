use super::RgbaColor;

pub const SPECULAR: RgbaColor = RgbaColor::WHITE;
pub const SHADE: RgbaColor = RgbaColor::BLACK;

pub const READER_PAPER_DARK: RgbaColor = RgbaColor::hex(0x1C1C1E);
pub const WINDOW_GROUND_DARK: RgbaColor = RgbaColor::hex(0x1E1E1E);
pub const WINDOW_GROUND_LIGHT: RgbaColor = RgbaColor::hex(0xF4F4F4);
pub const CAUTION_AMBER: RgbaColor = RgbaColor::hex(0xF2B33D);
pub const MASTERCARD_RED: RgbaColor = RgbaColor::hex(0xEB001B);
pub const MASTERCARD_ORANGE: RgbaColor = RgbaColor::hex(0xF79E1B);

pub const KNOB_OUTLINE: RgbaColor = RgbaColor::hexa(0x0000_0040);
pub const THUMB_BORDER: RgbaColor = RgbaColor::hexa(0x0000_0033);
pub const STACK_RING_DARK: u32 = 0x0000_0059;
pub const STACK_RING_LIGHT: u32 = 0xFFFF_FFFF;
pub const BADGE_EDGE: u32 = 0x0000_001F;
pub const UNKNOWN_SWATCH: u32 = 0x8888_88FF;
pub const CELL_HOVER_DARK: RgbaColor = RgbaColor::hexa(0xFFFF_FF40);
pub const CELL_HOVER_LIGHT: RgbaColor = RgbaColor::hexa(0x8688_8D40);
pub const KNOB_FILL: RgbaColor = RgbaColor::WHITE;
pub const BADGE_INK: RgbaColor = RgbaColor::WHITE;
