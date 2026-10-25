# Glossary

Shared vocabulary for JWA-Merge. Use these terms exactly in code, tickets, tests and docs.
Source of truth for behaviour: `Implementation Plan.md`. Upstream: DavidIQ/JWLMerge (C#).

## Files and formats

**Backup**
A `.jwlibrary` file exported by JW Library: a zip containing a manifest, a SQLite database and media files. Always "backup" in prose; `.jwlibrary` only when naming the extension.

**Manifest**
`manifest.json` inside a backup. Holds name, creation date, manifest version and a `userDataBackup` block (database name, device name, hash, last modified date, schema version). Unknown fields must be preserved.

**Schema version**
The database schema number in `userDataBackup.schemaVersion`. MVP supports exactly 16.

**Manifest version**
The version of the manifest format itself (`version`). MVP supports exactly 1. Not the same as schema version.

**Database**
The SQLite file `userData.db` inside a backup (name taken from the manifest). Also the in-memory `Database` struct in `jwl-core` that holds every table as a list plus lookup indexes.

**Hash**
SHA-256 (lowercase hex) stored in the manifest for the database. Which file it should be computed from is an open question (Q-1).

## Domain data

**Location**
A reference to a place in a publication (book, chapter, document, track, plus publication key symbol and language). Many tables point at it. Inserted lazily during a merge.

**Note**
A user note. Identified across devices by its `Guid`, not its row id.

**UserMark**
A highlight or underline. Identified across devices by `UserMarkGuid`. Its extent is described by a **BlockRange**.

**BlockRange**
The start and end token of a highlight within a block of text. Belongs to one UserMark.

**Bookmark**
A saved position, tied to a publication, occupying a numbered **slot** within that publication.

**Slot**
The position of a bookmark within its publication's bookmark list. Upstream notes 10 per publication but does not enforce it (Q-5).

**Tag**
A user-defined label, identified by its type and name. Includes the built-in favourites tag.

**TagMap**
Assigns a tag to exactly one target: a Location, a Note, or a PlaylistItem. Has a `Position` within its tag, unique per tag.

**Favourites**
The built-in tag (TagId 1 in upstream code). Not a separate concept in the database.

**InputField**
A saved text-field value attached to a Location.

**PlaylistItem**
An entry in a JW Library playlist, with an optional thumbnail, media, location and markers.

**IndependentMedia**
A media file stored inside the backup and used by playlist items. Identified by file path and content hash.

**PlaylistItemMarker**
A time marker inside a playlist item. May link to Bible verses or paragraphs through marker maps.

**Map table**
A join table linking two entities, e.g. PlaylistItemIndependentMediaMap, PlaylistItemLocationMap, the marker maps.

## Merge concepts

**Merge**
Combining two or more backups into one new backup. Never modifies inputs.

**Source / destination**
During a merge, each input database is a source; the growing result is the destination.

**Base backup**
The input whose manifest the merged manifest is cloned from. Default: the first input.

**ID translation**
Mapping a source row id to the destination row id after dedupe or insert. One translator per entity type, cleared for each source. A lookup of an unknown id returns 0, meaning "skip".

**Dedupe key**
The natural key used to decide whether a source row already exists in the destination (a GUID, a value key, a hash, or a composite). Listed per table in plan section 7.4.

**Clean**
Pre-merge removal of orphaned or redundant rows from a backup. Reports how many rows it removed.

**FixupAnomalies**
Per-source repair step: removes duplicate locations and dangling rows, and nulls invalid note references.

**Validity check**
Foreign-key style check run after each source merges and before writing. Failure produces `ValidationFailed` and no output.

**Normalise (tag maps)**
Renumbering TagMap `Position` per tag and then TagMap ids sequentially, after every source.

**Overlap (block ranges)**
Two ranges overlap if their tokens are identical, or neither has a null token and they intersect. Overlapping ranges are not duplicated.

## Project and process

**Parity**
The Rust port reproduces upstream behaviour, and output, for the same inputs.

**Oracle**
The upstream C# merge output used as the expected result in differential tests.

**Differential test**
Running both the C# and Rust merges on the same fixtures and comparing the resulting databases table by table.

**Fixture**
A real or synthetic backup used in tests. Real fixtures contain personal data and live in the gitignored `fixtures/` directory.

**Quirk**
A questionable behaviour in upstream (Q-1 to Q-6 in plan section 7.7) that is ported as-is until an experiment justifies changing it.

**Fail closed**
Refusing unsupported or invalid input instead of attempting a best-effort merge.

**Core / shell**
`jwl-core` (pure Rust, no Tauri) is the core. `src-tauri` plus the React UI is the shell.

**Identity round trip**
Load a backup and write it back unchanged, then check it restores in JW Library. Proves the read and write paths before any merge logic exists.
