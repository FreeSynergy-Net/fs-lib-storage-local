# Changelog

## Unreleased
- `watch`: a listener below a folder is told every change made through the provider (TV-3, first part; outside changes with `notify` are still a card). Written with AI help (Claude Sonnet 5.5).
- First version: `LocalFolder`, the local-folder implementation of `StorageProvider` (roots, list, stat, open, write,
  create, rename, move, copy, trash, restore, purge, scope, changes).
