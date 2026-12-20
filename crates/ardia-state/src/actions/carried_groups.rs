use super::*;
use crate::group_carry::{Carry, carry_plan, held_by};

impl Tx<'_> {
    pub(super) fn groups_held_by(&self, tabs: &[TabId]) -> Vec<Arc<TabGroup>> {
        let moving: HashSet<&TabId> = tabs.iter().collect();
        self.s
            .groups
            .values()
            .filter(|g| !g.pinned && held_by(&g.tab_ids, &moving))
            .cloned()
            .collect()
    }

    pub(super) fn move_tabs_across(
        &mut self,
        tabs: &[TabId],
        window: &WindowId,
        index: usize,
    ) -> Result<(), ActionError> {
        let carried = self.groups_held_by(tabs);
        for (i, tab) in tabs.iter().enumerate() {
            self.move_tab(tab, window, index.saturating_add(i))?;
        }
        self.land_carried_groups(window, &carried);
        Ok(())
    }

    pub(super) fn land_carried_groups(&mut self, window: &WindowId, carried: &[Arc<TabGroup>]) {
        if carried.is_empty() {
            return;
        }
        let covered: Vec<bool> = {
            let arrived: HashSet<&TabId> = self
                .s
                .windows
                .get(window)
                .map(|w| w.tab_ids.iter().collect())
                .unwrap_or_default();
            carried
                .iter()
                .map(|g| held_by(&g.tab_ids, &arrived))
                .collect()
        };
        let parents: Vec<Option<usize>> = carried
            .iter()
            .map(|g| {
                g.parent_id
                    .as_ref()
                    .and_then(|p| carried.iter().position(|c| c.id == *p))
            })
            .collect();
        let mut blocks: Vec<Vec<TabId>> = Vec::new();
        let mut landed: Vec<TabGroup> = Vec::new();
        for (group, plan) in carried.iter().zip(carry_plan(&covered, &parents)) {
            let Carry::Lands { parent } = plan else {
                continue;
            };
            let mut moved = (**group).clone();
            moved.window_id = window.clone();
            moved.parent_id = parent.map(|p| carried[p].id.clone());
            if moved.parent_id.is_none() {
                blocks.push(moved.tab_ids.clone());
            }
            landed.push(moved);
        }
        if landed.is_empty() {
            return;
        }
        let all = Arc::make_mut(&mut self.s.groups);
        for moved in landed {
            push_unique(&mut self.out.changes.groups, &moved.id);
            all.insert(moved.id.clone(), Arc::new(moved));
        }
        self.out.changes.note(Topics::GROUPS, false);
        if let Some(w) = self.window_mut(window) {
            for block in &blocks {
                w.tab_ids = groups::place_block(&w.tab_ids, block);
            }
        }
        self.reorder_window(window);
    }
}
