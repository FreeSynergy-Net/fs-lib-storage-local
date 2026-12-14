//! Push of changes: who listens below which folder.
//!
//! Pattern: Observer – a listener is told every change made through this provider that lies below the folder it watches.
//! The pull side (`changes(since)`) stays the truth; a push is only a hint that lets the receiver ask sooner.

use crate::relpath::RelPath;
use crate::store::{LocalFolder, State};
use fs_kernel_storage::{Change, ChangeKind, EntryId, Listener, Result, Subscription};

/// One listener and where it listens.
pub struct Watcher {
    at: RelPath,
    listener: Listener,
    sub: Subscription,
}

impl std::fmt::Debug for Watcher {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Watcher")
            .field("at", &self.at)
            .finish_non_exhaustive()
    }
}

impl State {
    /// Note one change in the log and tell every listener below whose folder it lies. A listener whose subscription
    /// ended is dropped here.
    pub(crate) fn note(&mut self, id: &EntryId, kind: ChangeKind) {
        self.log.note(id, kind);
        self.watchers.retain(|w| !w.sub.has_ended());
        let places: Vec<RelPath> = self.index.get(id).map_or_else(Vec::new, |r| {
            std::iter::once(r.path.clone())
                .chain(r.trash.iter().map(|t| t.from.clone()))
                .collect()
        });
        for w in &self.watchers {
            if places.iter().any(|p| p.is_within(&w.at)) {
                (w.listener)(Change {
                    id: id.clone(),
                    kind,
                });
            }
        }
    }
}

impl LocalFolder {
    /// Listen below `at` (a live folder, or "My files").
    pub(crate) fn do_watch(&self, at: &EntryId, listener: Listener) -> Result<Subscription> {
        let mut st = self.lock();
        let folder = self.live_folder(&st, at)?;
        let sub = Subscription::new();
        st.watchers.push(Watcher {
            at: folder,
            listener,
            sub: sub.clone(),
        });
        Ok(sub)
    }
}
