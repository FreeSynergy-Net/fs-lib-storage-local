# fs-lib-storage-local

The local-folder provider of the FreeSynergy storage contract (`StorageProvider` of `fs-kernel-storage`): the real files of
one folder, under their real names. The files module sits on it.

Status: working version, only lightly tested, may change. Not released; it depends on `fs-kernel-storage` by path until that
crate is renamed and published.

What it does: roots (My files, Trash), paged and sorted list, stat, range reads, write, create folder, rename, move,
copy, trash, restore, purge, scope by generator, change log of its own calls. Every disk access is confined to the
root with `cap-std`. Files put in from outside show up at the next list.

What it does not do (honest): watch (push), changes made outside this provider in the change log, groups, rights,
sharing, versions, encryption, previews, links as copy targets. See CHECKLIST.md and DESIGN.md.

Default root: `~/FreeSynergy/Files` (`LocalConfig::in_home`); everything else is a field of `LocalConfig`.

Licence: MIT OR Apache-2.0.
