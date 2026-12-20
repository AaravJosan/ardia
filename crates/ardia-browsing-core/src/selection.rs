#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CloseSide {
    Above,
    Below,
}

#[must_use]
pub fn after_close<T>(
    remaining: &[T],
    gap: usize,
    preferred: CloseSide,
    group_distance: impl Fn(&T) -> usize,
    visible: impl Fn(&T) -> bool,
) -> Option<&T> {
    let (above, below) = remaining.split_at(gap.min(remaining.len()));
    let above = above.iter().rev();
    let below = below.iter();
    match preferred {
        CloseSide::Above => nearest_visible(above.chain(below), group_distance, visible),
        CloseSide::Below => nearest_visible(below.chain(above), group_distance, visible),
    }
}

fn nearest_visible<'a, T>(
    order: impl Iterator<Item = &'a T>,
    group_distance: impl Fn(&T) -> usize,
    visible: impl Fn(&T) -> bool,
) -> Option<&'a T> {
    let mut nearest = None;
    let mut best = None;
    let mut distance = None;
    for tab in order {
        nearest.get_or_insert(tab);
        let rank = group_distance(tab);
        if distance.is_none_or(|prior| rank < prior) && visible(tab) {
            if rank == 0 {
                return Some(tab);
            }
            best = Some(tab);
            distance = Some(rank);
        }
    }
    best.or(nearest)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReopenFallback {
    First,
    Last,
}

#[must_use]
pub fn after_reopen<'a, T>(
    reopened: &'a [T],
    active_pin: Option<&'a T>,
    selected: Option<&'a T>,
    fallback: ReopenFallback,
) -> Option<&'a T> {
    active_pin.or(selected).or_else(|| match fallback {
        ReopenFallback::First => reopened.first(),
        ReopenFallback::Last => reopened.last(),
    })
}

#[cfg(any(test, kani))]
mod tests {
    use super::*;

    fn check_order(tabs: &[(usize, u8)], gap: usize, side: CloseSide) {
        let expected = tabs.iter().min_by_key(|&&(index, rank)| {
            let above = index < gap;
            let other_side = above != (side == CloseSide::Above);
            let offset = if above { usize::MAX - index } else { index };
            (rank == 0, rank, other_side, offset)
        });
        let actual = after_close(
            tabs,
            gap,
            side,
            |&(_, rank)| usize::from(rank.saturating_sub(1)),
            |&(_, rank)| rank != 0,
        );
        assert_eq!(actual, expected);
    }

    #[test]
    fn every_gap_direction_visibility_and_group_distance() {
        for n in 0..=u8::MAX {
            let tabs = [0, 1, 2, 3].map(|i| (i, (n >> (2 * i)) & 3));
            for len in 0..=tabs.len() {
                for gap in 0..=len + 1 {
                    for side in [CloseSide::Above, CloseSide::Below] {
                        check_order(&tabs[..len], gap, side);
                    }
                }
            }
        }
    }

    #[test]
    fn restored_pin_then_saved_selection_then_batch_edge() {
        let tabs = [1, 2, 3];
        for len in 0..=tabs.len() {
            let reopened = &tabs[..len];
            let choices = || reopened.iter().map(Some).chain([None]);
            for pin in choices() {
                for selected in choices() {
                    let first = after_reopen(reopened, pin, selected, ReopenFallback::First);
                    let last = after_reopen(reopened, pin, selected, ReopenFallback::Last);
                    if let Some(active) = pin.or(selected) {
                        assert_eq!(first, Some(active));
                        assert_eq!(last, Some(active));
                    } else {
                        assert_eq!(first, reopened.first());
                        assert_eq!(last, reopened.last());
                    }
                }
            }
        }
    }

    #[cfg(kani)]
    #[kani::proof]
    #[kani::unwind(6)]
    fn close_selection_matches_rank_order() {
        let [a, b, c]: [u8; 3] = kani::any();
        let tabs = [(0, a), (1, b), (2, c)];
        let side = if kani::any() {
            CloseSide::Above
        } else {
            CloseSide::Below
        };
        check_order(&tabs, kani::any(), side);
    }
}
