# Changelog

## 0.2.0

- Changed (breaking): the minimum Rust version is now 1.95 (the 0.8.6 kernel crates require it; AI-assisted by Claude Sonnet 5.5, C12). Held for the next bundle, not pushed alone.

- Data loss fixed: with a missing, broken or unreadable `index.toml` the folder opened with an empty index, ids started again at `e1` and moving a file to the trash could overwrite an earlier trashed file. Written with AI help (Claude Sonnet 5.5).
- Changed (behaviour): `open` refuses an index that exists but cannot be read or does not parse, and leaves the file as it is. Files in the trash that the index does not know are entries again (`recovered-<id>`), ids start above theirs, and no move ever replaces an existing file.
- Auf Deutsch: Ein kaputter oder verlorener Index kann keine Datei im Papierkorb mehr kosten; ein unlesbarer Index wird gemeldet statt überschrieben.

## 0.1.0

- First version, a working version: only lightly tested, may change.
- `LocalFolder::watch_outside` (notify 8.2.2): files put in or removed from outside enter the change log and reach `watch` listeners; own changes are not counted twice. Not seen yet: a file EDITED from outside (modify events are ignored, so `changes()` misses it) and an outside rename, which shows as a removal plus a new entry with a new id. Written with AI help (Claude Sonnet 5.5).
- `watch`: a listener below a folder is told every change made through the provider (TV-3, first part; outside changes with `notify` are still a card). Written with AI help (Claude Sonnet 5.5).
- First version: `LocalFolder`, the local-folder implementation of `StorageProvider` (roots, list, stat, open, write,
  create, rename, move, copy, trash, restore, purge, scope, changes).
