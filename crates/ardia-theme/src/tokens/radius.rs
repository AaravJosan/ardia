pub const NONE: f32 = 0.;
pub const CONTROL: f32 = 4.;
pub const TILE: f32 = 8.;
pub const CHROME: f32 = TILE;
pub const PANEL: f32 = 12.;
pub const SHEET: f32 = PANEL;

pub const TOOLBAR: f32 = TILE;
pub const PINNED: f32 = PANEL;

fn themed(name: &str, base: f32) -> f32 {
    crate::theme_look::themed_radius(name).unwrap_or(base)
}

pub fn control() -> f32 {
    themed("control", CONTROL)
}

pub fn field() -> f32 {
    tile()
}

pub fn tile() -> f32 {
    themed("tile", TILE)
}

pub fn panel() -> f32 {
    themed("panel", PANEL)
}

pub fn sheet() -> f32 {
    themed("sheet", SHEET)
}

pub fn toolbar() -> f32 {
    themed("toolbar", TOOLBAR)
}

pub fn chrome() -> f32 {
    themed("row", CHROME)
}

pub fn pinned() -> f32 {
    themed("pinned", PINNED)
}
