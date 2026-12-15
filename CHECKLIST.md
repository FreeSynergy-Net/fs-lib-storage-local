# Checklist of fs-lib-storage-local

- [ ] Run the conformance kit with a group root and several persons once the contract can model a single-person folder (today 197 of 211 rules are named skips).
- [ ] `watch` with the `notify` crate (push of outside changes) and outside changes in the change log.
- [ ] Do the disk work off the async executor (`spawn_blocking`) for big copies and hashes.
- [ ] Persist the change log or give it a bound (it grows while the provider runs).
- [ ] Detect renames done outside (id by file identity) so ids survive them.
- [ ] Media type by file content (`infer`) as a second guess after the extension.
- [ ] Store the caller's `media_type` of a write.
- [ ] Copy a link as a link when the contract says how to name its target.
- [x] Windows CI job (done 15.12.: the `windows` caller runs next to `check`; the code uses no unix-only paths; only a symlink test is unix-only).
- [ ] The dev patch (git rev of fs-kernel-interfaces next/0.7.0) out before the tag.
