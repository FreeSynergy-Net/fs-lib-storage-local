//! The provider object: stub until the red rows of `tests/blob_rows.rs` are made green.
//!
//! Pattern: Strategy (a `StorageProvider` that answers only the by-reference words).

use std::path::Path;

use async_trait::async_trait;
use fs_kernel_storage::provider::not_possible;
use fs_kernel_storage::{
    Blob, BlobOpts, ByteSource, Ctl, Entry, EntryId, FileRef, PageReq, PersonRef, Result, Root,
    StorageCaps, StorageFacts, StorageProvider,
};

/// What a person may set about the store: the most one blob may have and how long one store may take. DATA with a default; the provider
/// keeps its own ceiling above it that no caller raises.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BlobLimits {
    /// The most bytes one blob may have.
    pub max_bytes: u64,
}

/// The blob store of ONE owner below ONE root.
#[derive(Debug)]
pub struct LocalBlobs {
    _owner: PersonRef,
}

impl LocalBlobs {
    /// Opens (and makes, if missing) the store at `root` for `owner`.
    ///
    /// # Errors
    /// What the disk refuses.
    pub fn open(_root: &Path, owner: PersonRef, _limits: BlobLimits) -> Result<Self> {
        Ok(Self { _owner: owner })
    }
}

#[async_trait]
impl StorageProvider for LocalBlobs {
    fn capabilities(&self) -> StorageCaps {
        StorageCaps::default()
    }
    async fn roots(&self) -> Result<Vec<Root>> {
        not_possible("storage.roots")
    }
    async fn list(&self, _at: &EntryId, _page: PageReq) -> Result<fs_types::Page<Entry>> {
        not_possible("storage.list")
    }
    async fn stat(&self, _id: &EntryId) -> Result<Entry> {
        not_possible("storage.stat")
    }
    async fn open(&self, _id: &EntryId, _ctl: &Ctl) -> Result<Box<dyn Blob>> {
        not_possible("storage.open")
    }
    async fn stat_by_ref(&self, _file: &FileRef) -> Result<StorageFacts> {
        not_possible("storage.stat_by_ref")
    }
    async fn open_by_ref(&self, _file: &FileRef, _ctl: &Ctl) -> Result<Box<dyn Blob>> {
        not_possible("storage.open_by_ref")
    }
    async fn store_blob(
        &self,
        _src: &mut dyn ByteSource,
        _opts: &BlobOpts,
        _ctl: &Ctl,
    ) -> Result<StorageFacts> {
        not_possible("storage.store_blob")
    }
}
