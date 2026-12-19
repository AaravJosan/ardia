use gpui::{Point, point};
use wayland_client::protocol::wl_pointer::Axis;

use crate::linux::SCROLL_LINES;

const WHEEL_AXIS_STEP: f32 = 10.0;

#[derive(Default)]
pub(crate) struct WheelScroll {
    motion: Option<Point<f32>>,
    has_value120: bool,
    use_motion: bool,
}

impl WheelScroll {
    pub(crate) fn axis(&mut self, axis: Axis, delta: f32) {
        let motion = self.motion.get_or_insert(point(0.0, 0.0));
        match axis {
            Axis::VerticalScroll => motion.y += delta,
            Axis::HorizontalScroll => motion.x += delta,
            _ => unreachable!(),
        }
    }

    pub(crate) fn mark_value120(&mut self) {
        self.has_value120 = true;
    }

    pub(crate) fn frame(&mut self, notch_lines: Option<Point<f32>>) -> Option<Point<f32>> {
        let exact = std::mem::take(&mut self.has_value120);
        let Some(motion) = self.motion.take().filter(|_| !exact) else {
            return notch_lines;
        };
        let counted = notch_lines.is_some_and(|lines| lines.x != 0.0 || lines.y != 0.0);
        if !counted && (motion.x != 0.0 || motion.y != 0.0) {
            self.use_motion = true;
        }
        if self.use_motion {
            Some(point(
                motion.x / WHEEL_AXIS_STEP * SCROLL_LINES,
                motion.y / WHEEL_AXIS_STEP * SCROLL_LINES,
            ))
        } else {
            notch_lines
        }
    }
}

#[cfg(test)]
mod tests {
    use gpui::{Point, point};

    use super::{Axis, WheelScroll};
    use crate::linux::SCROLL_LINES;

    fn wheel_frame(
        wheel: &mut WheelScroll,
        discrete: Option<i32>,
        value120: Option<i32>,
        value: f64,
    ) -> Option<Point<f32>> {
        let mut lines = None;
        if let Some(discrete) = discrete {
            lines = Some(point(0.0, -(discrete as f32) * SCROLL_LINES));
        }
        if let Some(value120) = value120 {
            lines = Some(point(0.0, -(value120 as f32) / 120.0 * SCROLL_LINES));
            wheel.mark_value120();
        }
        if value != 0.0 {
            wheel.axis(Axis::VerticalScroll, -(value as f32));
        }
        wheel.frame(lines)
    }

    #[test]
    fn every_wslg_wheel_notch_scrolls_even_when_its_count_is_zero() {
        let frames = [
            (0, -10.0),
            (-1, -10.0),
            (-1, -10.0),
            (0, 9.0),
            (1, 10.0),
            (1, 10.0),
            (1, 9.0),
            (1, 10.0),
        ];
        let mut wheel = WheelScroll::default();
        for (discrete, value) in frames {
            let lines = wheel_frame(&mut wheel, Some(discrete), None, value)
                .expect("a wheel frame scrolls");
            assert!(
                (lines.y + value as f32 * 0.3).abs() < 1e-4,
                "notch {discrete}/{value} scrolled {lines:?}"
            );
        }
    }

    #[test]
    fn a_high_resolution_wheel_scrolls_each_part_of_a_notch_once() {
        let mut wheel = WheelScroll::default();
        let total: f32 = [(0, 3.0), (0, 3.0), (0, 2.0), (1, 2.0)]
            .into_iter()
            .filter_map(|(discrete, value)| wheel_frame(&mut wheel, Some(discrete), None, value))
            .map(|lines| lines.y)
            .sum();
        assert!(
            (total + SCROLL_LINES).abs() < 1e-4,
            "one notch down scrolled {total} lines"
        );
    }

    #[test]
    fn whole_notches_keep_their_count() {
        let mut wheel = WheelScroll::default();
        for _ in 0..3 {
            assert_eq!(
                wheel_frame(&mut wheel, Some(1), None, 15.0),
                Some(point(0.0, -SCROLL_LINES))
            );
        }
    }

    #[test]
    fn exact_notches_override_motion_only_for_their_frame() {
        let mut wheel = WheelScroll::default();
        wheel.axis(Axis::HorizontalScroll, 6.0);
        wheel.axis(Axis::HorizontalScroll, 4.0);
        assert_eq!(wheel.frame(None), Some(point(SCROLL_LINES, 0.0)));
        assert_eq!(
            wheel_frame(&mut wheel, None, Some(60), 7.5),
            Some(point(0.0, -SCROLL_LINES / 2.0))
        );
        assert_eq!(
            wheel_frame(&mut wheel, None, Some(0), 1.0),
            Some(point(0.0, 0.0))
        );
        assert_eq!(
            wheel_frame(&mut wheel, Some(0), None, 10.0),
            Some(point(0.0, -SCROLL_LINES))
        );
        assert_eq!(wheel.frame(None), None);
    }
}
