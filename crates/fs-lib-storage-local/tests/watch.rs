//! Push of changes: told below the watched folder only, nothing after the subscription ended.
//!
//! Pattern: Scenario tests on a temporary folder.

use fs_kernel_storage::{
    Change, ChangeKind, Ctl, EntryName, Kind, Listener, MemSource, OnConflict, StorageProvider,
    WriteOpts, sample,
};
use fs_lib_storage_local::{LocalConfig, LocalFolder};
use std::sync::{Arc, Mutex};

fn collector() -> (Listener, Arc<Mutex<Vec<Change>>>) {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let sink = Arc::clone(&seen);
    (Arc::new(move |c| sink.lock().expect("lock").push(c)), seen)
}

fn name(n: &str) -> EntryName {
    EntryName::new(n).expect("name")
}

async fn put(p: &LocalFolder, at: &fs_kernel_storage::EntryId, n: &str) {
    let opts = WriteOpts {
        on_conflict: OnConflict::Fail,
        media_type: None,
        generator: None,
    };
    p.write(
        at,
        &name(n),
        &mut MemSource::from(b"x".to_vec()),
        opts,
        &Ctl::none(),
    )
    .await
    .expect("write");
}

#[tokio::test]
async fn a_listener_is_told_below_its_folder_only_and_not_after_it_ended() {
    let dir = tempfile::tempdir().expect("dir");
    let p = LocalFolder::open(LocalConfig::new(dir.path(), sample().anna)).expect("open");
    let root = p.roots().await.expect("roots")[0].id.clone();
    let a = p
        .create(&root, &name("a"), Kind::Folder, OnConflict::Fail)
        .await
        .expect("a")
        .id;
    let b = p
        .create(&root, &name("b"), Kind::Folder, OnConflict::Fail)
        .await
        .expect("b")
        .id;
    let (listener, seen) = collector();
    let sub = p.watch(&a, listener).await.expect("watch");

    put(&p, &b, "outside.txt").await;
    assert!(
        seen.lock().expect("lock").is_empty(),
        "a change below b is not told to a listener of a"
    );
    put(&p, &a, "inside.txt").await;
    {
        let told = seen.lock().expect("lock");
        assert_eq!(told.len(), 1);
        assert_eq!(told[0].kind, ChangeKind::Created);
    }
    sub.end();
    put(&p, &a, "later.txt").await;
    assert_eq!(
        seen.lock().expect("lock").len(),
        1,
        "nothing after the subscription ended"
    );
}
