use super::PanelKey;
use super::{CommandPanel, IndexCache, IndexKey, IndexedState, sorted_index_hosts};
use ardia_state::history::History;
use ardia_state::{BrowserState, WindowId};
use std::sync::{Arc, OnceLock};

pub(crate) struct IndexReady;

impl gpui::EventEmitter<IndexReady> for super::TextInput {}

#[derive(Default)]
pub(super) struct PendingIndex {
    keys: Vec<PanelKey>,
    pub selection: Option<usize>,
    pub keyword: Option<ardia_state::omnibox::site_search::KeywordBySpace>,
}

const BACKGROUND_ROWS: usize = 2048;

impl IndexCache {
    fn refresh_history(&mut self, current: &Arc<History>) -> bool {
        let Some(changed) = self
            .key
            .history
            .as_ref()
            .and_then(|seen| current.changed_since(seen))
        else {
            return false;
        };
        let Some(data) = Arc::get_mut(&mut self.data).and_then(OnceLock::get_mut) else {
            return false;
        };
        let rows: Vec<_> = changed.into_iter().map(|entry| entry.row()).collect();
        if !Arc::get_mut(&mut data.index).is_some_and(|index| index.refresh_history_rows(&rows)) {
            return false;
        }
        self.key.history = Some(Arc::clone(current));
        true
    }
}

impl IndexedState {
    fn build(state: &BrowserState, profile: &ardia_state::ProfileId) -> Self {
        let index = Arc::new(state.suggestion_index(profile));
        let hosts = sorted_index_hosts(&index);
        Self { index, hosts }
    }
}

impl CommandPanel {
    fn prepare_index(
        &mut self,
        state: &BrowserState,
        window: &WindowId,
    ) -> (&IndexCache, Option<IndexCache>) {
        let profile = Self::profile_of(state, window);
        let data_store = state.engine_profile(&profile);
        let history = state.suggestion_history(&profile);
        let bookmarks = state.suggestion_bookmarks(&profile);
        let redirects =
            (!state.suggestion_redirects(&profile).is_empty()).then_some(&state.typed_redirects);
        let stale = self.index.take_if(|cached| {
            let same_inputs = cached
                .key
                .same_inputs(&profile, &data_store, bookmarks, redirects);
            if same_inputs
                && cached.key.history.as_ref().map(Arc::as_ptr) == history.map(Arc::as_ptr)
            {
                return false;
            }
            if cached.key.profile != profile || cached.key.data_store != data_store {
                self.pending_index = None;
            }
            self.hosts = None;
            !same_inputs || !history.is_some_and(|current| cached.refresh_history(current))
        });
        let cache = self.index.get_or_insert_with(|| IndexCache {
            key: IndexKey::of(profile, data_store, history, bookmarks, redirects),
            data: Arc::default(),
        });
        (cache, stale)
    }

    pub(crate) fn warm_active_index(
        &mut self,
        state: &BrowserState,
        window: &WindowId,
        cx: &gpui::App,
    ) {
        if self.open
            || (state.focus_order.first() == Some(window)
                && self.index.as_ref().is_none_or(|cache| {
                    cache.data.get().is_none()
                        || cache.key.profile != Self::profile_of(state, window)
                }))
        {
            self.warm_index(state, window, cx);
        }
    }

    pub(crate) fn warm_index(&mut self, state: &BrowserState, window: &WindowId, cx: &gpui::App) {
        self.prepare_suggestions(state, window, false, cx);
    }

    pub(super) fn prepare_suggestions(
        &mut self,
        state: &BrowserState,
        window: &WindowId,
        query: bool,
        cx: &gpui::App,
    ) -> Option<IndexedState> {
        let input = self.input.downgrade();
        let (cache, old) = self.prepare_index(state, window);
        if let Some(old) = old {
            cx.background_executor()
                .spawn(async move { drop(old) })
                .detach();
        }
        if let Some(data) = cache.data.get() {
            return Some(data.clone());
        }
        if Arc::strong_count(&cache.data) > 1 {
            return None;
        }
        let profile = cache.key.profile.clone();
        let rows = cache.key.history.as_ref().map_or(0, |h| h.len())
            + state.suggestion_bookmarks(&profile).map_or(0, |b| b.len());
        if rows < BACKGROUND_ROWS {
            return query.then(|| {
                cache
                    .data
                    .get_or_init(|| IndexedState::build(state, &profile))
                    .clone()
            });
        }
        if let Some(data) = cache.data.get() {
            return Some(data.clone());
        }
        let data = Arc::clone(&cache.data);
        let source = state.clone();
        let build = cx.background_executor().spawn(async move {
            if Arc::strong_count(&data) > 1 {
                let _ = data.set(IndexedState::build(&source, &profile));
            }
        });
        cx.spawn(async move |cx| {
            build.await;
            let _ = input.update(cx, |_, cx| cx.emit(IndexReady));
        })
        .detach();
        None
    }

    pub(super) fn defer_rows(&mut self) {
        self.pending_index.get_or_insert_default();
        if self.shown_rows_key.is_none() {
            self.result = Default::default();
            self.set_selection(None);
            self.waiting_rows = None;
            self.completion.clear();
            self.offered = None;
        }
    }

    pub(crate) fn queue_key(&mut self, key: PanelKey) -> bool {
        let Some(pending) = &mut self.pending_index else {
            return false;
        };
        pending.keys.push(key);
        true
    }

    pub(crate) fn resume_index(
        &mut self,
        state: &BrowserState,
        window: &WindowId,
        cx: &mut gpui::App,
    ) -> Option<Vec<PanelKey>> {
        if !self.open || self.pending_index.is_none() {
            return None;
        }
        self.prepare_suggestions(state, window, true, cx)?;
        let pending = self.pending_index.as_mut()?;
        let keys = std::mem::take(&mut pending.keys);
        let selection = pending.selection;
        let now = ardia_state::store::now_ms();
        if pending.keyword.is_some() {
            self.refresh(state, window, self.prevent_inline, now, cx);
        } else {
            let _span = ardia_profile::span(ardia_profile::Span::OmniboxQuery);
            self.pending_index = None;
            self.rebuild_for_remote(state, window, now, cx);
        }
        if let Some(selection) = selection {
            self.select(selection, cx);
        }
        Some(keys)
    }

    pub(crate) fn waiting_for_keyword(&self) -> bool {
        self.pending_index
            .as_ref()
            .is_some_and(|p| p.keyword.is_some())
    }
}
