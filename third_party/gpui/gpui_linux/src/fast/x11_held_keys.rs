use std::collections::HashMap;

use x11rb::protocol::xkb::{self, ConnectionExt as _};
use x11rb::xcb_ffi::XCBConnection;

const LONGEST_REPEAT_GAP_MS: u32 = 1_200;

#[derive(Default)]
pub(crate) struct HeldKeys {
    last_press: HashMap<u8, u32>,
}

impl HeldKeys {
    pub(crate) fn pressed(&mut self, key: u8, at: u32) -> bool {
        self.last_press
            .insert(key, at)
            .is_some_and(|before| at.wrapping_sub(before) <= LONGEST_REPEAT_GAP_MS)
    }

    pub(crate) fn released(&mut self, key: u8) {
        self.last_press.remove(&key);
    }

    pub(crate) fn forget(&mut self) {
        self.last_press.clear();
    }
}

pub(crate) fn hold_release<E>(pending: &mut Option<E>, release: E, events: &mut Vec<E>) {
    if let Some(earlier) = pending.replace(release) {
        events.push(earlier);
    }
}

pub(crate) fn report_repeats_without_releases(xcb: &XCBConnection) {
    let detectable = xkb::PerClientFlag::DETECTABLE_AUTO_REPEAT;
    let answer = xcb
        .xkb_per_client_flags(
            xkb::ID::USE_CORE_KBD.into(),
            detectable,
            detectable,
            0u32.into(),
            0u32.into(),
            0u32.into(),
        )
        .map_err(anyhow::Error::from)
        .and_then(|cookie| cookie.reply().map_err(anyhow::Error::from));
    match answer {
        Ok(reply) if reply.value.contains(detectable) => {}
        Ok(_) => log::info!("the X server keeps sending a release before each key repeat"),
        Err(problem) => log::warn!("asking X11 for detectable key repeat failed: {problem}"),
    }
}

#[cfg(test)]
mod tests {
    use super::{HeldKeys, hold_release};

    #[test]
    fn a_press_without_a_release_between_is_a_repeat() {
        let mut keys = HeldKeys::default();
        assert!(!keys.pressed(24, 1_000));
        assert!(keys.pressed(24, 1_660));
        assert!(keys.pressed(24, 1_700));
        assert!(!keys.pressed(25, 1_710), "another key is its own press");
        keys.released(24);
        assert!(!keys.pressed(24, 1_800), "a press after a release is fresh");
    }

    #[test]
    fn a_key_whose_release_went_to_another_window_is_fresh_once_its_repeats_would_have_stopped() {
        let mut keys = HeldKeys::default();
        assert!(!keys.pressed(36, 0));
        assert!(!keys.pressed(36, 5_000));
        assert!(keys.pressed(36, 5_000 + super::LONGEST_REPEAT_GAP_MS));
        assert!(
            !keys.pressed(36, u32::MAX),
            "server time wrapping around is a long gap"
        );
        assert!(
            keys.pressed(36, 10),
            "and repeats across the wrap still count"
        );
    }

    #[test]
    fn a_release_waiting_for_its_repeat_check_is_kept_when_another_release_follows() {
        let mut pending = None;
        let mut events = Vec::new();
        hold_release(&mut pending, "q up", &mut events);
        hold_release(&mut pending, "shift up", &mut events);
        assert_eq!(events, ["q up"]);
        assert_eq!(pending, Some("shift up"));
    }

    #[test]
    fn losing_focus_forgets_keys_whose_release_went_elsewhere() {
        let mut keys = HeldKeys::default();
        assert!(!keys.pressed(24, 0));
        keys.forget();
        assert!(!keys.pressed(24, 10));
    }
}
