# Checklist of fs-lib-storage-local

- [ ] Run the conformance kit with a group root and several persons once the contract can model a single-person folder (today 197 of 211 rules are named skips).
- [x] `watch` with the `notify` crate (8.2.2) for changes made OUTSIDE the provider (created, gone) 15.12.2026; a changed file's content is not told yet (own writes also fire events; needs a checksum compare) and the watch needs a caller: the files module must start `watch_outside` (card there).
- [ ] Do the disk work off the async executor (`spawn_blocking`) for big copies and hashes.
- [ ] Persist the change log or give it a bound (it grows while the provider runs).
- [ ] Detect renames done outside (id by file identity) so ids survive them.
- [ ] Media type by file content (`infer`) as a second guess after the extension.
- [ ] Store the caller's `media_type` of a write.
- [ ] Copy a link as a link when the contract says how to name its target.
- [ ] Windows CI job (the code uses no unix-only paths; only a symlink test is unix-only).
- [ ] Release metadata (metainfo) and the dev patch (git rev of fs-kernel-interfaces next/0.7.0) out before the tag.
- [ ] CI callers (`check.yml`, `windows.yml`) pin fs-tool-release e531a4a1 like fs-lib-document; raise the pin to the tool head once `scripts/pin-refs.sh --dir . <sha>` passes the pin chain, and add `release.yml` (and `semver.yml`) before the first tag.
- [ ] Outside changes not seen yet: edited files (note `Updated`, deduped against own writes by size, mtime or hash), an outside rename (today remove + create, new id), children of an outside-deleted folder (note them too), event storms (debounce, e.g. notify-debouncer-full).
- [ ] `Delete::Purge` itself refuses an entry that is not in the trash, so check and delete are one step.
- [ ] Between the free-name check and the rename another program can create the target: use a no-replace rename where the system has one.
- [ ] `list` builds every entry before paging and reads files for their checksum under the lock; `roots` walks the whole tree. Compute checksums on demand and the usage apart.
- [ ] Keep name and old place beside the trashed file (freedesktop `.trashinfo`), so a lost index costs no names.
