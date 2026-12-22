//! Where a blob lives below the root, and the one reference it has.
//!
//! Pattern: Value object (a digest parsed once at the edge; no path is ever joined from caller input, only from 64 hex digits).

use fs_kernel_storage::{EntryId, Error, FileRef, MediaType, Result};
use fs_types::{BasicValue as _, Reference};

/// The digest of a blob: 32 bytes, written as 64 lower-case hex digits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Digest([u8; 32]);

impl Digest {
    pub(crate) fn of(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }

    pub(crate) fn from_ref(file: &FileRef) -> Self {
        Self(file.sha256)
    }

    pub(crate) fn hex(self) -> String {
        use std::fmt::Write as _;
        self.0.iter().fold(String::with_capacity(64), |mut s, b| {
            let _ = write!(s, "{b:02x}");
            s
        })
    }

    /// `blobs/<first two digits>/<64 digits>`: made from hex only.
    pub(crate) fn path(self) -> String {
        let hex = self.hex();
        format!("{BLOBS}/{}/{hex}", &hex[..2])
    }

    pub(crate) fn not_found(self) -> Error {
        Error::NotFound(EntryId(self.hex()))
    }

    /// The reference of the bytes: `urn:sha256:<hex>`, the type the contract has no way to sniff here (see the card in CHECKLIST.md).
    pub(crate) fn file_ref(self) -> Result<FileRef> {
        let iri = Reference::parse(&format!("urn:sha256:{}", self.hex()))
            .map_err(|_| Error::BackendFailed("a digest gave no reference".to_owned()))?;
        let media_type = MediaType::new("application/octet-stream")
            .ok_or_else(|| Error::BackendFailed("no default media type".to_owned()))?;
        Ok(FileRef {
            iri,
            sha256: self.0,
            media_type,
        })
    }
}

/// Final blobs.
pub(crate) const BLOBS: &str = "blobs";
/// Files being written; empty after every call.
pub(crate) const STAGING: &str = "staging";
/// The file that names the one owner of the root.
pub(crate) const OWNER: &str = "owner";
