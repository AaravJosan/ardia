use super::*;

impl Tx<'_> {
    pub fn run_batch_action(&mut self, action: Action) -> Result<&Outcome, ActionError> {
        if matches!(action, Action::TearOffTabs { .. }) {
            return Err(ActionError::Invalid(
                "tear-off requires a separate transaction",
            ));
        }
        let inserted = match &action {
            Action::NewTab { window, tab } if tab.background && tab.opener.is_none() => {
                Some(window.clone())
            }
            _ => None,
        };
        if inserted.is_none() {
            self.batch_tail = None;
        }
        let clear_origins = self.affected_origin_tabs(&action);
        self.run(action)?;
        self.clear_split_origins_for(&clear_origins);
        if let Some(window) = inserted
            && self.batch_tail.is_none()
            && let Some(id) = &self.out.tab
            && let Some(index) = self.s.windows[&window].tab_ids.iter().position(|t| t == id)
        {
            self.batch_tail = Some((id.clone(), index));
        }
        Ok(&self.out)
    }
}

impl BrowserState {
    pub fn reduce(
        &self,
        action: Action,
        now: Millis,
        ids: &IdGen,
    ) -> Result<(BrowserState, Outcome), ActionError> {
        if let Action::TearOffTabs { tabs, frame } = &action {
            return self.tear_off(tabs, *frame, now, ids);
        }
        let activation = self.is_fast_activate(&action);
        let mut next = self.clone();
        let mut tx = Tx::new(&mut next, now, ids);
        if self.is_fast_live_update(&action) {
            let out = tx.run_live_update(action)?;
            return Ok((next, out));
        }
        let clear_origins = tx.affected_origin_tabs(&action);
        tx.run(action)?;
        tx.clear_split_origins_for(&clear_origins);
        let out = std::mem::take(&mut tx.out);
        if activation && out.changes.tabs.len() == 1 && out.changes.cosmetic_only {
            let out = next.finish_settling(self, now, out, true);
            return Ok((next, out));
        }
        let moved = std::mem::take(&mut tx.sidebar_moves);
        let restore = tx.window_restore;
        Ok(next.settled_with(self, now, ids, Some(out), &moved, restore))
    }

    pub(crate) fn reduce_batch(
        &self,
        build: impl FnOnce(&mut Tx<'_>) -> Result<(), ActionError>,
        now: Millis,
        ids: &IdGen,
    ) -> Result<(BrowserState, Outcome), ActionError> {
        let mut next = self.clone();
        let mut tx = Tx::new(&mut next, now, ids);
        build(&mut tx)?;
        let Tx {
            out,
            sidebar_moves,
            window_restore,
            ..
        } = tx;
        if out.changes.is_empty() {
            return Ok((next, out));
        }
        Ok(next.settled_with(self, now, ids, Some(out), &sidebar_moves, window_restore))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::BrowserStore;

    #[test]
    fn a_failed_batch_never_publishes_partial_state() {
        let store = BrowserStore::in_memory(BrowserState::default(), IdGen::with_launch("batch"));
        let snapshot = store.snapshot();
        let result = store.dispatch_batch(vec![
            Action::OpenWindow {
                kind: WindowKind::Main,
                profile: None,
                url: None,
                frame: None,
            },
            Action::CreateGroup {
                tabs: Vec::new(),
                name: "empty".into(),
            },
        ]);
        assert!(result.is_err());
        assert!(Arc::ptr_eq(&snapshot, &store.snapshot()));
    }
}
