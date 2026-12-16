use super::*;
use crate::bookmarks::{BookmarkNode, MAX_BOOKMARK_DEPTH, RemovedBookmarks};
use crate::omnibox::site_search::{ScopeSources, built_in_shortcut, find_scope};
use serde_json::{Value, json};

impl BrowserState {
    pub fn bookmark_keyword(&self, engine: &str, id: &BookmarkId) -> Option<&str> {
        self.keyword_rows(engine)?.get(id.as_str())?.as_str()
    }

    pub fn keyword_rows(&self, engine: &str) -> Option<&crate::json::Fields> {
        self.persisted
            .extra
            .get(groups::BOOKMARK_KEYWORDS)?
            .get(engine)?
            .as_object()
    }

    pub fn bookmark_with_keyword(&self, engine: &str, keyword: &str) -> Option<&BookmarkNode> {
        let tree = self.bookmarks.get(engine)?;
        let keyword = keyword.trim().to_lowercase();
        let (id, _) = self
            .keyword_rows(engine)?
            .iter()
            .find(|(_, word)| word.as_str() == Some(keyword.as_str()))?;
        tree.get(id)
    }
}

impl Tx<'_> {
    fn bookmark_tree(&self, profile: &ProfileId) -> Option<&BookmarkTree> {
        let key = self.s.engine_profile(profile);
        self.s.bookmarks.get(&key).map(|tree| tree.as_ref())
    }

    fn require_bookmark(&self, profile: &ProfileId, id: &BookmarkId) -> Result<(), ActionError> {
        match self.bookmark_tree(profile) {
            Some(tree) if tree.get(id.as_str()).is_some() => Ok(()),
            _ => Err(BookmarkError::Missing.into()),
        }
    }

    fn folder_room(&self, profile: &ProfileId, parent: &BookmarkId, height: usize) -> bool {
        self.bookmark_tree(profile)
            .is_none_or(|tree| tree.depth_of(parent.as_str()) + 1 + height < MAX_BOOKMARK_DEPTH)
    }

    pub(super) fn rename_bookmark(
        &mut self,
        profile: ProfileId,
        id: BookmarkId,
        title: String,
    ) -> Result<(), ActionError> {
        self.require_bookmark(&profile, &id)?;
        self.bookmarks_mut(&profile).rename(id.as_str(), &title)?;
        Ok(())
    }

    pub(super) fn update_bookmark(
        &mut self,
        profile: ProfileId,
        id: BookmarkId,
        title: Option<String>,
        url: Option<String>,
    ) -> Result<(), ActionError> {
        self.require_bookmark(&profile, &id)?;
        let folder = self
            .bookmark_tree(&profile)
            .is_some_and(|tree| tree.is_folder(id.as_str()));
        let tree = self.bookmarks_mut(&profile);
        if let Some(title) = title {
            tree.rename(id.as_str(), &title)?;
        }
        if let Some(url) = url.filter(|_| !folder) {
            tree.set_url(id.as_str(), &url)?;
        }
        Ok(())
    }

    pub(super) fn set_bookmark_keyword(
        &mut self,
        profile: &ProfileId,
        id: &BookmarkId,
        keyword: &str,
        move_keyword: bool,
    ) -> Result<(), ActionError> {
        let engine = self.s.engine_profile(profile);
        let tree = self
            .s
            .bookmarks
            .get(&engine)
            .ok_or(BookmarkError::Missing)?;
        let node = tree.get(id.as_str()).ok_or(BookmarkError::Missing)?;
        if matches!(node, BookmarkNode::Folder { .. }) {
            return Err(ActionError::Invalid("Folders can't have keywords."));
        }
        let keyword = keyword.trim().to_lowercase();
        if !groups::valid_bookmark_keyword(&keyword) {
            return Err(ActionError::Invalid(
                "Use one word of up to 64 characters without a leading !, ? or @.",
            ));
        }
        if keyword.is_empty() && self.s.bookmark_keyword(&engine, id).is_none() {
            return Ok(());
        }
        let sources = ScopeSources {
            engines: &self.s.search_engines(),
            custom_sites: &self.s.settings.custom_site_searches,
            hosts: &[],
            providers: &[],
            hosts_sorted: false,
        };
        if !keyword.is_empty()
            && (built_in_shortcut(&keyword) || find_scope(&keyword, &sources).is_some())
        {
            return Err(ActionError::Invalid(
                "A search engine or site search already uses that keyword.",
            ));
        }
        if !move_keyword
            && let Some(other) = self.s.bookmark_with_keyword(&engine, &keyword)
            && other.id() != id
        {
            return Err(ActionError::KeywordTaken {
                id: other.id().clone(),
                title: other.title().to_owned(),
            });
        }
        let extra = &mut Arc::make_mut(&mut self.s.persisted).extra;
        let rows = extra
            .entry(groups::BOOKMARK_KEYWORDS)
            .or_insert_with(|| json!({}))
            .as_object_mut()
            .and_then(|table| {
                table
                    .entry(engine)
                    .or_insert_with(|| json!({}))
                    .as_object_mut()
            })
            .ok_or(ActionError::Invalid("Invalid bookmark keyword table."))?;
        if keyword.is_empty() {
            rows.remove(id.as_str());
        } else {
            rows.retain(|_, word| word.as_str() != Some(keyword.as_str()));
            rows.insert(id.to_string(), Value::String(keyword));
        }
        self.out.changes.note(Topics::BOOKKEEPING, false);
        Ok(())
    }

    pub(super) fn add_bookmark_folder(
        &mut self,
        profile: ProfileId,
        parent: Option<BookmarkId>,
        title: String,
        index: Option<usize>,
    ) -> Result<(), ActionError> {
        let parent = parent.unwrap_or_else(|| self.bookmarks_mut(&profile).bar());
        if !self.folder_room(&profile, &parent, 0) {
            return Err(ActionError::Invalid(
                "bookmark folders can't nest that deep",
            ));
        }
        let now = self.now;
        let ids = self.ids;
        let made = self
            .bookmarks_mut(&profile)
            .add_folder(ids, &parent, index, &title, now)?;
        self.out.bookmark = Some(made);
        Ok(())
    }

    pub(super) fn add_bookmark_at(
        &mut self,
        profile: ProfileId,
        parent: Option<BookmarkId>,
        index: Option<usize>,
        title: String,
        url: String,
    ) -> Result<(), ActionError> {
        let now = self.now;
        let ids = self.ids;
        let tree = self.bookmarks_mut(&profile);
        let parent = parent.unwrap_or_else(|| tree.bar());
        let made = tree.add_url(ids, &parent, index, &title, &url, now)?;
        self.out.bookmark = Some(made);
        Ok(())
    }

    pub(super) fn move_bookmarks(
        &mut self,
        profile: ProfileId,
        ids: Vec<BookmarkId>,
        parent: BookmarkId,
        index: Option<usize>,
    ) -> Result<(), ActionError> {
        let height = self
            .bookmark_tree(&profile)
            .map(|tree| {
                ids.iter()
                    .filter(|id| tree.is_folder(id.as_str()))
                    .map(|id| tree.height_of(id.as_str()))
                    .max()
                    .unwrap_or(0)
            })
            .unwrap_or(0);
        let folders = self
            .bookmark_tree(&profile)
            .is_some_and(|tree| ids.iter().any(|id| tree.is_folder(id.as_str())));
        if folders && !self.folder_room(&profile, &parent, height) {
            return Err(ActionError::Invalid(
                "bookmark folders can't nest that deep",
            ));
        }
        let moved = self
            .bookmarks_mut(&profile)
            .move_many(&ids, &parent, index)?;
        if moved == 0 {
            return Err(ActionError::Invalid(
                "nothing there can move into that folder",
            ));
        }
        Ok(())
    }

    pub(super) fn remove_bookmarks(
        &mut self,
        profile: ProfileId,
        ids: Vec<BookmarkId>,
    ) -> Result<(), ActionError> {
        let removable = self
            .bookmark_tree(&profile)
            .is_some_and(|tree| !tree.removal_of(&ids).places.is_empty());
        if !removable {
            return Err(BookmarkError::Missing.into());
        }
        self.bookmarks_mut(&profile).remove_many(&ids);
        Ok(())
    }

    pub(super) fn restore_bookmarks(
        &mut self,
        profile: ProfileId,
        removed: RemovedBookmarks,
    ) -> Result<(), ActionError> {
        if removed.places.is_empty() {
            return Ok(());
        }
        self.bookmarks_mut(&profile).restore_removed(&removed);
        self.remember_folder_looks(removed.looks);
        for (id, keyword) in removed.keywords {
            let _ = self.set_bookmark_keyword(&profile, &id, &keyword, false);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::bookmarks::{BookmarkNode, MAX_BOOKMARK_DEPTH};
    use crate::groups::{FolderLook, GroupColor};
    use crate::ids::IdGen;
    use crate::{Action, BookmarkId, BrowserState, BrowserStore, ProfileId};

    fn store() -> (BrowserStore, ProfileId) {
        let store = BrowserStore::in_memory(BrowserState::default(), IdGen::with_launch("t"));
        let profile = ProfileId::new("default");
        (store, profile)
    }

    fn add(store: &BrowserStore, profile: &ProfileId, title: &str) -> BookmarkId {
        store
            .dispatch(Action::AddBookmarkAt {
                profile: profile.clone(),
                parent: None,
                index: None,
                title: title.into(),
                url: format!("https://{title}.example/"),
            })
            .unwrap()
            .bookmark
            .unwrap()
    }

    fn folder(
        store: &BrowserStore,
        profile: &ProfileId,
        parent: Option<BookmarkId>,
        title: &str,
    ) -> BookmarkId {
        store
            .dispatch(Action::AddBookmarkFolder {
                profile: profile.clone(),
                parent,
                title: title.into(),
                index: None,
            })
            .unwrap()
            .bookmark
            .unwrap()
    }

    fn titles(store: &BrowserStore, profile: &ProfileId, parent: &BookmarkId) -> Vec<String> {
        let state = store.snapshot();
        let tree = state.bookmarks_of(profile).unwrap();
        tree.children(parent.as_str())
            .iter()
            .map(|id| tree.get(id.as_str()).unwrap().title().to_owned())
            .collect()
    }

    fn bar(store: &BrowserStore, profile: &ProfileId) -> BookmarkId {
        store.snapshot().bookmarks_of(profile).unwrap().bar()
    }

    #[test]
    fn moving_a_keyword_requires_consent_from_the_caller() {
        let (store, profile) = store();
        let first = add(&store, &profile, "first");
        let second = add(&store, &profile, "second");
        let set = |id: &BookmarkId, keyword: &str, move_keyword| {
            store.dispatch(Action::SetBookmarkKeyword {
                profile: profile.clone(),
                id: id.clone(),
                keyword: keyword.into(),
                move_keyword,
            })
        };
        let before = store.snapshot();
        let engine = before.engine_profile(&profile);
        for reserved in ["drive", "github", "youtube.com", "!a", "?a", "@a"] {
            assert!(set(&first, reserved, false).is_err());
        }
        set(&first, " GD ", false).unwrap();
        assert_eq!(
            set(&second, "gd", false).unwrap_err(),
            super::ActionError::KeywordTaken {
                id: first.clone(),
                title: "first".into()
            }
        );
        set(&second, "gd", true).unwrap();
        let state = store.snapshot();
        assert!(std::sync::Arc::ptr_eq(&before.bookmarks, &state.bookmarks));
        assert_eq!(state.bookmark_keyword(&engine, &first), None);
        assert_eq!(state.bookmark_keyword(&engine, &second), Some("gd"));
        set(&second, "", false).unwrap();
        assert_eq!(store.snapshot().bookmark_keyword(&engine, &second), None);
    }

    #[test]
    fn rename_and_update_change_only_what_they_name() {
        let (store, profile) = store();
        let a = add(&store, &profile, "a");
        let work = folder(&store, &profile, None, "Work");
        store
            .dispatch(Action::RenameBookmark {
                profile: profile.clone(),
                id: a.clone(),
                title: "Alpha".into(),
            })
            .unwrap();
        store
            .dispatch(Action::UpdateBookmark {
                profile: profile.clone(),
                id: a.clone(),
                title: None,
                url: Some("https://alpha.example/".into()),
            })
            .unwrap();
        store
            .dispatch(Action::UpdateBookmark {
                profile: profile.clone(),
                id: work.clone(),
                title: Some("Jobs".into()),
                url: Some("https://ignored.example/".into()),
            })
            .unwrap();
        let state = store.snapshot();
        let tree = state.bookmarks_of(&profile).unwrap();
        match tree.get(a.as_str()) {
            Some(BookmarkNode::Url { title, url, .. }) => {
                assert_eq!(title, "Alpha");
                assert_eq!(url, "https://alpha.example/");
            }
            other => panic!("{other:?}"),
        }
        assert_eq!(tree.get(work.as_str()).unwrap().title(), "Jobs");
    }

    #[test]
    fn edits_to_missing_ids_fail_and_change_nothing() {
        let (store, profile) = store();
        add(&store, &profile, "a");
        let before = store.snapshot();
        let missing = BookmarkId::new("nope");
        for action in [
            Action::RenameBookmark {
                profile: profile.clone(),
                id: missing.clone(),
                title: "x".into(),
            },
            Action::UpdateBookmark {
                profile: profile.clone(),
                id: missing.clone(),
                title: Some("x".into()),
                url: None,
            },
            Action::MoveBookmarks {
                profile: profile.clone(),
                ids: vec![missing.clone()],
                parent: bar(&store, &profile),
                index: None,
            },
            Action::RemoveBookmarks {
                profile: profile.clone(),
                ids: vec![missing.clone()],
            },
            Action::AddBookmarkFolder {
                profile: profile.clone(),
                parent: Some(missing),
                title: "x".into(),
                index: None,
            },
        ] {
            assert!(store.dispatch(action).is_err());
        }
        assert_eq!(
            before.bookmarks_of(&profile),
            store.snapshot().bookmarks_of(&profile)
        );
    }

    #[test]
    fn roots_never_move_or_leave() {
        let (store, profile) = store();
        let work = folder(&store, &profile, None, "Work");
        let state = store.snapshot();
        let tree = state.bookmarks_of(&profile).unwrap();
        let (bar, other) = (tree.bar(), tree.other());
        assert!(
            store
                .dispatch(Action::MoveBookmarks {
                    profile: profile.clone(),
                    ids: vec![other.clone()],
                    parent: work,
                    index: None,
                })
                .is_err()
        );
        assert!(
            store
                .dispatch(Action::RemoveBookmarks {
                    profile: profile.clone(),
                    ids: vec![bar.clone(), other.clone()],
                })
                .is_err()
        );
        let after = store.snapshot();
        let tree = after.bookmarks_of(&profile).unwrap();
        assert!(tree.get(bar.as_str()).is_some() && tree.get(other.as_str()).is_some());
    }

    #[test]
    fn folders_stop_at_the_depth_limit() {
        let (store, profile) = store();
        let mut parent = None;
        let mut made = 0;
        while let Ok(outcome) = store.dispatch(Action::AddBookmarkFolder {
            profile: profile.clone(),
            parent: parent.clone(),
            title: format!("level {made}"),
            index: None,
        }) {
            parent = outcome.bookmark;
            made += 1;
            assert!(made <= MAX_BOOKMARK_DEPTH);
        }
        assert_eq!(made, MAX_BOOKMARK_DEPTH - 1);
        let top = folder(&store, &profile, None, "Second");
        let child = folder(&store, &profile, Some(top.clone()), "Child");
        assert!(
            store
                .dispatch(Action::MoveBookmarks {
                    profile,
                    ids: vec![top],
                    parent: parent.unwrap(),
                    index: None,
                })
                .is_err()
        );
        let _ = child;
    }

    #[test]
    fn moves_keep_order_and_clamp_the_index() {
        let (store, profile) = store();
        let ids: Vec<BookmarkId> = ["a", "b", "c", "d"]
            .iter()
            .map(|t| add(&store, &profile, t))
            .collect();
        let bar = bar(&store, &profile);
        store
            .dispatch(Action::MoveBookmarks {
                profile: profile.clone(),
                ids: vec![ids[3].clone(), ids[0].clone()],
                parent: bar.clone(),
                index: Some(1),
            })
            .unwrap();
        assert_eq!(titles(&store, &profile, &bar), ["b", "d", "a", "c"]);
        store
            .dispatch(Action::MoveBookmarks {
                profile: profile.clone(),
                ids: vec![ids[1].clone()],
                parent: bar.clone(),
                index: Some(99),
            })
            .unwrap();
        assert_eq!(titles(&store, &profile, &bar), ["d", "a", "c", "b"]);
        let work = folder(&store, &profile, None, "Work");
        store
            .dispatch(Action::AddBookmarkAt {
                profile: profile.clone(),
                parent: Some(work.clone()),
                index: Some(42),
                title: "inside".into(),
                url: "https://inside.example/".into(),
            })
            .unwrap();
        assert!(
            store
                .dispatch(Action::MoveBookmarks {
                    profile: profile.clone(),
                    ids: vec![work.clone()],
                    parent: work.clone(),
                    index: None,
                })
                .is_err()
        );
        assert_eq!(titles(&store, &profile, &work), ["inside"]);
    }

    #[test]
    fn removed_bookmarks_come_back_in_their_places() {
        let (store, profile) = store();
        let ids: Vec<BookmarkId> = ["a", "b", "c", "d"]
            .iter()
            .map(|t| add(&store, &profile, t))
            .collect();
        let work = folder(&store, &profile, None, "Work");
        let inner = store
            .dispatch(Action::AddBookmarkAt {
                profile: profile.clone(),
                parent: Some(work.clone()),
                index: None,
                title: "inner".into(),
                url: "https://inner.example/".into(),
            })
            .unwrap()
            .bookmark
            .unwrap();
        let bar = bar(&store, &profile);
        let doomed = vec![ids[2].clone(), ids[0].clone(), work.clone(), inner];
        let removed = store
            .snapshot()
            .bookmarks_of(&profile)
            .unwrap()
            .removal_of(&doomed);
        assert_eq!(removed.places.len(), 3);
        store
            .dispatch(Action::RemoveBookmarks {
                profile: profile.clone(),
                ids: doomed,
            })
            .unwrap();
        assert_eq!(titles(&store, &profile, &bar), ["b", "d"]);
        store
            .dispatch(Action::RestoreBookmarks {
                profile: profile.clone(),
                removed,
            })
            .unwrap();
        assert_eq!(titles(&store, &profile, &bar), ["a", "b", "c", "d", "Work"]);
        assert_eq!(titles(&store, &profile, &work), ["inner"]);
    }

    #[test]
    fn a_deleted_folders_look_goes_only_once_gone_and_comes_back_on_undo() {
        let (store, profile) = store();
        let folder = store
            .dispatch(Action::AddBookmarkFolder {
                profile: profile.clone(),
                parent: None,
                title: "Work".into(),
                index: None,
            })
            .unwrap()
            .bookmark
            .unwrap();
        let look =
            FolderLook::new(Some("symbol:star.fill".into()), Some(GroupColor::Blue)).unwrap();
        store
            .dispatch(Action::RememberFolderLooks {
                looks: vec![(folder.clone(), look.clone())],
            })
            .unwrap();
        let engine = store.snapshot().engine_profile(&profile);
        let forget = |engine: &str| {
            store
                .dispatch(Action::ForgetFolderLooks {
                    engine: engine.into(),
                    folders: vec![folder.clone()],
                })
                .unwrap();
        };
        forget(&engine);
        assert_eq!(
            store.snapshot().folder_look(&folder),
            Some(look.clone()),
            "still in the tree"
        );
        let state = store.snapshot();
        let mut removed = state
            .bookmarks_of(&profile)
            .unwrap()
            .removal_of(std::slice::from_ref(&folder));
        removed.looks = state.folder_looks_of(removed.nodes.iter().map(|n| n.id()));
        store
            .dispatch(Action::RemoveBookmarks {
                profile: profile.clone(),
                ids: vec![folder.clone()],
            })
            .unwrap();
        forget("another engine");
        assert!(store.snapshot().folder_look(&folder).is_some());
        forget(&engine);
        assert_eq!(store.snapshot().folder_look(&folder), None);
        store
            .dispatch(Action::RestoreBookmarks { profile, removed })
            .unwrap();
        assert_eq!(store.snapshot().folder_look(&folder), Some(look));
        assert!(store.snapshot().orphaned_folder_looks(&engine).is_empty());
    }
}
