use ardia_engine::{BrowserEngine, CapturedImage, EngineTabId, Reply};
use ardia_state::TabId;

use crate::capture::{PageCapture, png_size};
use crate::coordinator::AppCoordinator;

pub(crate) static PAGES: AppCopies = AppCopies;

pub(crate) struct AppCopies;

impl PageCapture for AppCopies {
    fn takes_frames(&self) -> bool {
        false
    }

    fn begin_copy(&self, _: &dyn BrowserEngine, _: EngineTabId, _: u64) -> bool {
        true
    }

    fn copy_is_live(&self, _: &dyn BrowserEngine, _: u64) -> bool {
        true
    }

    fn copy_image(
        &self,
        app: &AppCoordinator,
        png: Vec<u8>,
        _: (f64, f64),
        _: u64,
    ) -> Reply<CapturedImage> {
        copy_png_here(app, png)
    }

    fn forward_current_scroll(&self, _: &AppCoordinator, _: &TabId) {}
}

fn copy_png_here(app: &AppCoordinator, png: Vec<u8>) -> Reply<CapturedImage> {
    let Some((width, height)) = png_size(&png) else {
        return Reply::err(ardia_engine::EngineError::bad_argument(
            "the captured page isn't a PNG",
        ));
    };
    app.effect(crate::coordinator::ShellEffect::CopyImage(png.clone()));
    Reply::ok(CapturedImage { width, height, png })
}
