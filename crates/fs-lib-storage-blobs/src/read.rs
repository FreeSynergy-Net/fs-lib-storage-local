//! The read path: a blob is verified against its digest before any byte is handed out, then read by range.
//!
//! Pattern: Proxy (the opened blob is the file behind a digest check done once at open; a changed file is `BackendFailed`, never bytes).

use std::io::{Read as _, Seek as _, SeekFrom};
use std::sync::Mutex;

use async_trait::async_trait;
use cap_std::fs::{Dir, File};
use fs_kernel_storage::{Blob, Entry, EntryId, Error, Kind, MAX_READ, PersonRef, Result};
use sha2::{Digest as _, Sha256};

use crate::layout::Digest;

fn io(e: &std::io::Error) -> Error {
    Error::BackendFailed(format!("disk: {}", e.kind()))
}

/// The size of the blob if it is there; `NotFound` (never `Forbidden`) when it is not.
pub(crate) fn size_of(dir: &Dir, digest: Digest) -> Result<u64> {
    dir.metadata(digest.path())
        .map(|m| m.len())
        .map_err(|_| digest.not_found())
}

pub(crate) struct Opened {
    entry: Entry,
    file: Mutex<File>,
}

pub(crate) fn open(dir: &Dir, owner: &PersonRef, digest: Digest) -> Result<Opened> {
    let mut file = dir.open(digest.path()).map_err(|_| digest.not_found())?;
    let mut hasher = Sha256::new();
    let mut size = 0_u64;
    let mut buf = vec![0_u8; 64 * 1024];
    loop {
        let n = file.read(&mut buf).map_err(|e| io(&e))?;
        if n == 0 {
            break;
        }
        size += n as u64;
        hasher.update(&buf[..n]);
    }
    if Digest::of(hasher.finalize().into()) != digest {
        return Err(Error::BackendFailed(
            "the stored bytes differ from their reference".to_owned(),
        ));
    }
    let file_ref = digest.file_ref()?;
    let entry = Entry {
        id: EntryId(digest.hex()),
        name: digest.hex(),
        kind: Kind::File,
        size: Some(size),
        modified: None,
        media_type: Some(file_ref.media_type.clone()),
        file_ref: Some(file_ref),
        owner: owner.clone(),
        etag: None,
        link_target: None,
        generator: None,
    };
    Ok(Opened {
        entry,
        file: Mutex::new(file),
    })
}

#[async_trait]
impl Blob for Opened {
    fn entry(&self) -> &Entry {
        &self.entry
    }

    async fn read(&self, offset: u64, length: u64) -> Result<Vec<u8>> {
        let want = length.min(MAX_READ);
        let mut file = self
            .file
            .lock()
            .map_err(|_| Error::BackendFailed("poisoned".to_owned()))?;
        file.seek(SeekFrom::Start(offset)).map_err(|e| io(&e))?;
        let mut out = Vec::new();
        file.by_ref()
            .take(want)
            .read_to_end(&mut out)
            .map_err(|e| io(&e))?;
        Ok(out)
    }
}
