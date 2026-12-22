//! `fs-lib-storage-blobs`: the content-addressed blob store behind the storage contract (`store_blob`, `open_by_ref`, `stat_by_ref`).
//!
//! Pattern: Strategy (one more `StorageProvider` kind beside the path provider `fs-lib-storage-local`; it answers only the by-reference
//! words, everything path-shaped is `Unsupported`). One root serves ONE owner (the contract: a root that serves several persons answers
//! `Unsupported` to the by-reference words), so the owner scope of Advisor1's M-a is the root itself.
//!
//! STATE: red kit first (23.12.2026). The provider is a stub that answers `Unsupported`; `tests/blob_rows.rs` holds the rows it must pass.

mod provider;

pub use provider::{BlobLimits, LocalBlobs};
