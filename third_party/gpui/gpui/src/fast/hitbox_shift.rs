use crate::{ContentMask, Pixels, Point, Window};

#[derive(Clone, Default)]
pub(crate) struct HitboxShift {
    pub(crate) by: Point<Pixels>,
    stationary: Option<ContentMask<Pixels>>,
}

impl HitboxShift {
    pub(crate) fn clip(&self, mask: ContentMask<Pixels>) -> ContentMask<Pixels> {
        match &self.stationary {
            Some(stationary) if *stationary != mask => ContentMask {
                bounds: (mask.bounds + self.by).intersect(&stationary.bounds),
            },
            _ => mask,
        }
    }
}

struct ShiftScope<'a> {
    window: &'a mut Window,
    outer: HitboxShift,
}

impl Drop for ShiftScope<'_> {
    fn drop(&mut self) {
        self.window.hitbox_shift = self.outer.clone();
    }
}

impl Window {
    #[allow(missing_docs)]
    pub fn with_hitbox_shift<R>(
        &mut self,
        shift: Point<Pixels>,
        f: impl FnOnce(&mut Self) -> R,
    ) -> R {
        let outer = self.hitbox_shift.clone();
        let stationary = outer
            .stationary
            .clone()
            .unwrap_or_else(|| self.content_mask());
        self.hitbox_shift = HitboxShift {
            by: outer.by + shift,
            stationary: Some(stationary),
        };
        let scope = ShiftScope {
            window: self,
            outer,
        };
        f(&mut *scope.window)
    }
}
