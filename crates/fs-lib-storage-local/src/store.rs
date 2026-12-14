//! `LocalFolder`: the provider's state and the few helpers every operation shares.
//!
//! Pattern: Adapter – the real files of one folder behind the storage contract (`StorageProvider`), with the id index
//! and the trash kept in a hidden folder inside the root.

use crate::checksum::Checksums;
use crate::config::LocalConfig;
use crate::delta::ChangeLog;
use crate::disk::Disk;
use crate::error;
use crate::index::Index;
use crate::names::numbered;
use crate::relpath::RelPath;
use fs_kernel_storage::{Error, OnConflict, Result};
use std::sync::atomic::AtomicU64;
use std::sync::{Mutex, PoisonError};

/// Id of the "My files" root.
pub const MINE_ID: &str = "root:mine";
/// Id of the trash root.
pub const TRASH_ID: &str = "root:trash";
/// The index file inside the hidden folder.
const INDEX_FILE: &str = "index.toml";
/// Trash and staging folders inside the hidden folder.
const TRASH_DIR: &str = "trash";
const STAGE_DIR: &str = "stage";

/// What changes under the lock.
#[derive(Default)]
pub struct State {
    pub(crate) index: Index,
    pub(crate) log: ChangeLog,
    pub(crate) sums: Checksums,
    pub(crate) watchers: Vec<crate::watch::Watcher>,
    /// Listener calls waiting for the lock to be released.
    pub(crate) pending: Vec<(fs_kernel_storage::Listener, fs_kernel_storage::Change)>,
}

impl std::fmt::Debug for State {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("State")
            .field("index", &self.index)
            .finish_non_exhaustive()
    }
}

/// The local-folder provider. One instance serves one root for one person.
#[derive(Debug)]
pub struct LocalFolder {
    pub(crate) cfg: LocalConfig,
    pub(crate) disk: Disk,
    pub(crate) hidden: RelPath,
    pub(crate) trash_dir: RelPath,
    pub(crate) stage_dir: RelPath,
    pub(crate) stage_seq: AtomicU64,
    state: Mutex<State>,
}

impl LocalFolder {
    /// Open the root (it is created when missing) and read the id index.
    ///
    /// # Errors
    /// `InvalidName` for a hidden folder name that is not one plain name; `BackendFailed` when the disk says no.
    pub fn open(cfg: LocalConfig) -> Result<Self> {
        if cfg.hidden_dir.is_empty()
            || cfg.hidden_dir.contains(['/', '\\'])
            || cfg.hidden_dir == ".."
        {
            return Err(Error::InvalidName {
                name: cfg.hidden_dir.clone(),
                reason: fs_kernel_storage::NameProblem::Separator,
            });
        }
        let disk = Disk::open(&cfg.root).map_err(|e| error::backend(&e))?;
        let hidden = RelPath::root().join(&cfg.hidden_dir);
        let trash_dir = hidden.join(TRASH_DIR);
        let stage_dir = hidden.join(STAGE_DIR);
        for d in [&trash_dir, &stage_dir] {
            disk.mkdir_all(d).map_err(|e| error::backend(&e))?;
        }
        let index_file = hidden.join(INDEX_FILE);
        let index = disk
            .read_small(&index_file)
            .map(|t| Index::parse(&t))
            .unwrap_or_default();
        Ok(Self {
            cfg,
            disk,
            hidden,
            trash_dir,
            stage_dir,
            stage_seq: AtomicU64::new(0),
            state: Mutex::new(State {
                index,
                ..State::default()
            }),
        })
    }

    pub(crate) fn lock(&self) -> crate::watch::Locked<'_> {
        crate::watch::Locked::new(self.state.lock().unwrap_or_else(PoisonError::into_inner))
    }

    /// Save the index.
    pub(crate) fn persist(&self, st: &State) -> Result<()> {
        let text = st.index.render().map_err(Error::BackendFailed)?;
        self.disk
            .write_small(&self.hidden.join(INDEX_FILE), &text)
            .map_err(|e| error::backend(&e))
    }

    /// Whether `p` is a place of the tree a person sees (not the hidden folder: trash, staging, index).
    pub(crate) fn is_live(&self, p: &RelPath) -> bool {
        !p.is_within(&self.hidden)
    }

    /// The name to use in `dir` for `wanted` under the conflict mode.
    pub(crate) fn free_name(&self, dir: &RelPath, wanted: &str, on: OnConflict) -> Result<String> {
        if !self.disk.exists(&dir.join(wanted)) {
            return Ok(wanted.to_owned());
        }
        match on {
            OnConflict::Fail => Err(Error::NameConflict {
                name: wanted.to_owned(),
            }),
            OnConflict::KeepBoth => Ok(numbered(wanted, |n| self.disk.exists(&dir.join(n)))),
        }
    }

    /// Move `from` to `to` on disk and in the index; when the index cannot be saved the move is undone, so disk and
    /// index never disagree. `tweak` changes the index before it is saved.
    pub(crate) fn relocate(
        &self,
        st: &mut State,
        from: &RelPath,
        to: &RelPath,
        tweak: impl FnOnce(&mut Index),
    ) -> Result<()> {
        self.disk.rename(from, to).map_err(|e| error::backend(&e))?;
        let before = st.index.clone();
        st.index.rebase(from, to);
        tweak(&mut st.index);
        if let Err(e) = self.persist(st) {
            st.index = before;
            let _ = self.disk.rename(to, from);
            return Err(e);
        }
        Ok(())
    }
}
