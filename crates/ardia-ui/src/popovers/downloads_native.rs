use std::borrow::Cow;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

use ardia_engine::DownloadCommand;
use ardia_state::downloads::{Download, DownloadState};
use ardia_state::windows::Popover;
use ardia_state::{Action, WindowId};

use super::downloads::{
    FALLBACK_SIDEBAR_LEFT, FALLBACK_TOP, PROGRESS_MIN, awaits_keep, button_rect, danger_warning,
    placement_for, show_all_msg, show_all_plan, status_line,
};
use crate::msg::{MenuTarget, Msg};
use crate::native_popover::{Answers, Edge, Wanted, envelope, menu_msg};
use crate::pages::OpenPlan;
use crate::pages::downloads::file_exists;
use crate::window::chrome::Chrome;
use crate::window::layout::Rect;

#[derive(serde::Serialize)]
struct NativeRow<'a> {
    id: &'a str,
    name: &'a str,
    status: &'a str,
    path: &'a str,
    progress: Option<f32>,
    #[serde(flatten)]
    held: &'a Held,
    #[serde(flatten)]
    file: &'a FileState,
}

#[derive(PartialEq, Eq, serde::Serialize)]
struct Held {
    paused: bool,
    blocked: bool,
    downloading: bool,
}

#[derive(serde::Serialize)]
struct FileState {
    done: bool,
    exists: bool,
}

#[derive(serde::Serialize)]
struct NativeList<'a> {
    items: &'a [CachedRow],
    clearable: bool,
    clear: &'static str,
    all: &'static str,
}

const CLEAR: &str = "downloads-clear";
const ALL: &str = "downloads-all";

#[derive(Default)]
struct NativeMemo {
    plan: Option<OpenPlan>,
    rows: Vec<CachedRow>,
    presses: Rc<Answers>,
    menus: Rc<Answers>,
}

crate::window::forget::window_state! {
    static NATIVE: HashMap<WindowId, NativeMemo>;
}

struct CachedRow {
    download: Arc<Download>,
    status: Cow<'static, str>,
    progress: Option<f32>,
    held: Held,
    file: FileState,
}

impl NativeMemo {
    fn rebuild_answers(&mut self, c: &Chrome, plan: OpenPlan) {
        self.plan = Some(plan.clone());
        let mut presses = Answers::new();
        let mut menus = Answers::new();
        let command = |id: &str, command: DownloadCommand| Msg::Download {
            id: id.to_owned(),
            command,
        };
        for row in &self.rows {
            let download = &row.download;
            let id = download.id.to_string();
            if row.file.done {
                presses.insert(
                    format!("open:{id}"),
                    vec![Msg::OpenDownload(download.path.clone())],
                );
                presses.insert(
                    format!("reveal:{id}"),
                    vec![Msg::Reveal(download.path.clone())],
                );
            }
            if row.held.blocked {
                presses.insert(
                    format!("keep:{id}"),
                    vec![command(&id, DownloadCommand::Keep)],
                );
                presses.insert(
                    format!("discard:{id}"),
                    vec![command(&id, DownloadCommand::Cancel)],
                );
            } else if row.held.downloading {
                let toggle = if download.paused {
                    DownloadCommand::Resume
                } else {
                    DownloadCommand::Pause
                };
                presses.insert(format!("toggle:{id}"), vec![command(&id, toggle)]);
                presses.insert(
                    format!("cancel:{id}"),
                    vec![command(&id, DownloadCommand::Cancel)],
                );
            }
            menus.insert(
                format!("row:{id}"),
                vec![menu_msg(MenuTarget::Download(id))],
            );
        }
        presses.insert(
            CLEAR.to_owned(),
            vec![
                Msg::TogglePopover(Popover::Downloads),
                Msg::Store(Action::ClearDownloads {
                    window: Some(c.window.id.clone()),
                }),
            ],
        );
        presses.insert(
            ALL.to_owned(),
            vec![
                Msg::TogglePopover(Popover::Downloads),
                show_all_msg(c, plan),
            ],
        );
        self.presses = Rc::new(presses);
        self.menus = Rc::new(menus);
    }

    fn sync_rows(&mut self, c: &Chrome, downloads: &[Arc<Download>]) {
        let plan = show_all_plan(c);
        let mut rebuild = self.plan.as_ref() != Some(&plan) || self.rows.len() != downloads.len();
        self.rows.truncate(downloads.len());
        for (index, download) in downloads.iter().enumerate() {
            let exists = file_exists(download);
            let old = self.rows.get_mut(index);
            if let Some(row) = &old
                && Arc::ptr_eq(download, &row.download)
                && row.file.exists == exists
            {
                continue;
            }
            let blocked = awaits_keep(download);
            let downloading = download.is_active();
            let done = download.state == DownloadState::Finished && exists;
            let progress = if download.total > 0.0 {
                (download.received / download.total) as f32
            } else {
                0.0
            };
            let row = CachedRow {
                download: Arc::clone(download),
                status: if blocked {
                    Cow::Borrowed(danger_warning(download, true))
                } else {
                    Cow::Owned(status_line(download, exists))
                },
                progress: (downloading && !blocked).then_some(progress.max(PROGRESS_MIN)),
                held: Held {
                    paused: download.paused,
                    blocked,
                    downloading,
                },
                file: FileState { done, exists },
            };
            if let Some(old) = old {
                rebuild |= old.download.id != download.id
                    || old.download.path != download.path
                    || old.held != row.held
                    || old.file.done != done;
                *old = row;
            } else {
                self.rows.push(row);
            }
        }
        if rebuild {
            self.rebuild_answers(c, plan);
        }
    }
}

impl serde::Serialize for CachedRow {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let download = &self.download;
        NativeRow {
            id: download.id.as_str(),
            name: if download.filename.is_empty() {
                "Preparing…"
            } else {
                &download.filename
            },
            status: &self.status,
            path: &download.path,
            progress: self.progress,
            held: &self.held,
            file: &self.file,
        }
        .serialize(serializer)
    }
}

pub fn native_wanted(c: &Chrome) -> Wanted {
    let shown = crate::pages::downloads::shown_downloads(c.state, &c.window.id);
    let edge = if placement_for(c).bottom.is_some() {
        Edge::Above
    } else {
        Edge::Below
    };
    let anchor = button_rect(c).unwrap_or_else(|| {
        Rect::new(
            c.layout.width - FALLBACK_SIDEBAR_LEFT,
            FALLBACK_TOP,
            1.0,
            1.0,
        )
    });
    NATIVE.with_borrow_mut(|memos| {
        let memo = memos.entry(c.window.id.clone()).or_default();
        memo.sync_rows(c, &shown.items);
        let body = NativeList {
            items: &memo.rows,
            clearable: memo.rows.iter().any(|row| !row.held.downloading),
            clear: CLEAR,
            all: ALL,
        };
        Wanted {
            popover: Popover::Downloads,
            json: envelope("downloads", c, anchor, edge, &body),
            presses: Rc::clone(&memo.presses),
            menus: Rc::clone(&memo.menus),
        }
    })
}
