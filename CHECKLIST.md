# Checklist of fs-lib-storage-local

- [ ] Run the conformance kit with a group root and several persons once the contract can model a single-person folder (today 197 of 211 rules are named skips).
- [ ] `watch` with the `notify` crate (8.2.2) for changes made OUTSIDE the provider and put into the change log (push of changes made through the provider is done, 15.12.2026).
- [ ] A listener is called while the provider holds its lock: it must only hand the change on, never call the provider; queue the calls and send them after the lock (then say so in the contract).
- [ ] Do the disk work off the async executor (`spawn_blocking`) for big copies and hashes.
- [ ] Persist the change log or give it a bound (it grows while the provider runs).
- [ ] Detect renames done outside (id by file identity) so ids survive them.
- [ ] Media type by file content (`infer`) as a second guess after the extension.
- [ ] Store the caller's `media_type` of a write.
- [ ] Copy a link as a link when the contract says how to name its target.
- [ ] Windows CI job (the code uses no unix-only paths; only a symlink test is unix-only).
- [ ] Release metadata (metainfo) and the dev patch (git rev of fs-kernel-interfaces next/0.7.0) out before the tag.
- [ ] CI callers (`check.yml`, `windows.yml`) pin fs-tool-release e531a4a1 like fs-lib-document; raise the pin to the tool head once `scripts/pin-refs.sh --dir . <sha>` passes the pin chain, and add `release.yml` (and `semver.yml`) before the first tag.
