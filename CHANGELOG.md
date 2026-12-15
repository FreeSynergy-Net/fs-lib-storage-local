# Changelog

## 0.1.0 (first version, pre-release: working version, only lightly tested, may change)
- `LocalFolder::watch_outside` (notify 8.2.2): files put in or removed from outside enter the change log and reach `watch` listeners; own changes are not counted twice. Not seen yet: a file EDITED from outside (modify events are ignored, so `changes()` misses it) and an outside rename, which shows as a removal plus a new entry with a new id. Written with AI help (Claude Sonnet 5.5).
- `watch`: a listener below a folder is told every change made through the provider (TV-3, first part; outside changes with `notify` are still a card). Written with AI help (Claude Sonnet 5.5).
- First version: `LocalFolder`, the local-folder implementation of `StorageProvider` (roots, list, stat, open, write,
  create, rename, move, copy, trash, restore, purge, scope, changes).
