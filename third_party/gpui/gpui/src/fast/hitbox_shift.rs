use crate::{Pixels, Point, Window};

struct ShiftScope<'a> {
    window: &'a mut Window,
    outer: Point<Pixels>,
}

impl Drop for ShiftScope<'_> {
    fn drop(&mut self) {
        self.window.hitbox_shift = self.outer;
    }
}

impl Window {
    #[allow(missing_docs)]
    pub fn with_hitbox_shift<R>(
        &mut self,
        shift: Point<Pixels>,
        f: impl FnOnce(&mut Self) -> R,
    ) -> R {
        let scope = ShiftScope {
            outer: self.hitbox_shift,
            window: self,
        };
        scope.window.hitbox_shift = scope.outer + shift;
        f(&mut *scope.window)
    }
}
