# JWA-Merge — Implementation Plan

| | |
|---|---|
| **Project** | JWA-Merge: an Android app that merges JW Library `.jwlibrary` backup files |
| **Stack** | Tauri 2.x · Rust backend · React 19 + TypeScript (Vite) frontend |
| **Status** | Draft v1 — planning |
| **Date** | 2026-10-23 |
| **Owner** | Sifa (solo) |
| **Upstream reference** | [DavidIQ/JWLMerge](https://github.com/DavidIQ/JWLMerge) @ `f4e7f806e696eded3ed69e7e4741587c0b1b3369` (MIT; fork of AntonyCorbett/JWLMerge) |
| **App repo** | [SifaKasena/JWA-Merge](https://github.com/SifaKasena/JWA-Merge) (currently the stock Tauri + React template with the Android project generated) |

---

## Table of contents

1. [Product summary](#1-product-summary)
2. [Context and current state](#2-context-and-current-state)
3. [Decisions already made](#3-decisions-already-made)
4. [Scope](#4-scope)
5. [Requirements](#5-requirements)
6. [Domain specification: the `.jwlibrary` format](#6-domain-specification-the-jwlibrary-format)
7. [Merge specification](#7-merge-specification)
8. [Write-path specification](#8-write-path-specification)
9. [Architecture](#9-architecture)
10. [Backend API specification](#10-backend-api-specification)
11. [UI specification](#11-ui-specification)
12. [Android specifics](#12-android-specifics)
13. [Testing strategy](#13-testing-strategy)
14. [Milestones and roadmap](#14-milestones-and-roadmap)
15. [Risks and mitigations](#15-risks-and-mitigations)
16. [Open questions and experiments](#16-open-questions-and-experiments)
17. [Legal, licensing and privacy](#17-legal-licensing-and-privacy)
18. [Definition of done](#18-definition-of-done)
- [Appendix A — Table schemas](#appendix-a--table-schemas)
- [Appendix B — Upstream-to-Rust module map](#appendix-b--upstream-to-rust-module-map)
- [Appendix C — Command cheat sheet](#appendix-c--command-cheat-sheet)
- [Appendix D — Glossary](#appendix-d--glossary)

---

## 1. Product summary

### 1.1 Problem

JW Library can back up and restore personal data (notes, highlights, bookmarks, tags, playlists) but cannot **merge** backups from several devices. Anyone who studies on more than one device ends up with divergent data and must pick one backup, losing the rest.

### 1.2 Product statement

JWA-Merge is an offline, on-device Android app. The user picks two or more `.jwlibrary` backups from the file browser, the app merges them into one new backup, and the user restores that file into JW Library.

### 1.3 Approach

Port the proven merge logic from the upstream C# library (`JWLMerge.BackupFileServices`, about 5.5k lines) to a standalone Rust crate, and wrap it in a thin Tauri layer with a small React UI. **Behavioural parity with upstream comes first**; improvements come after parity is proven by tests.

### 1.4 Success criteria

- Merging the two real test backups (schema 16, with media) produces a file that **JW Library restores successfully on the phone**, with no data loss compared to the upstream merge result.
- The Rust output matches the upstream C# output, table by table, on the same inputs.
- Input files are never modified.
- The whole flow runs offline.

---

## 2. Context and current state

### 2.1 Upstream project (what is being ported)

- **What it is:** a Windows (WPF) app plus CLI that merges `.jwlibrary` backups. Maintained fork; MIT license.
- **Size:** core logic is `JWLMerge.BackupFileServices` (47 files, about 5.5k lines, including model classes). The WPF UI (about 3.3k lines), Excel export (170 lines) and import/export services (180 lines) are **not** part of this port.
- **Core flow:** `Load` (unzip, read manifest, read SQLite) → `Clean` → `Merge` (table by table with ID translation) → `WriteNewBackup` (clone schema, populate, hash, zip with media).
- **Support limits in upstream:** manifest version `1`; database schema version up to `16`.
- **Other upstream features** (see section 4 for what is in or out): remove notes by tag, remove highlights by colour or publication, remove favourites/bookmarks/input fields/playlists/tags, redact notes, import and export Bible notes.

### 2.2 This repository today

| Area | State |
|---|---|
| Frontend | Stock template. `App.tsx` is still the "greet" demo. React 19, Vite, TypeScript. |
| Backend | `src-tauri/src/lib.rs` contains only the template `greet` command. |
| Rust deps | `tauri`, `tauri-plugin-opener`, `serde`, `serde_json`. **No** SQLite, zip, hashing or UUID crates. |
| Plugins | Only `opener`. **No dialog or fs plugin.** |
| Capabilities | `core:default`, `opener:default` only. |
| Android | Project generated under `src-tauri/gen/android` (`minSdk 24`, `targetSdk 37`); the app has run on a physical device. |
| Rust edition | 2024 |
| History | One commit ("Initial commit"). |

### 2.3 Test data

Two real backups, **schema 16**, covering notes, playlists, tags, bookmarks and **media**. These are the primary fixtures. They contain personal data; see section 17.

---

## 3. Decisions already made

| # | Decision | Source |
|---|---|---|
| D1 | **Android first**; iOS is out of scope for now. | Owner |
| D2 | **Personal tool**: sideloaded APK, no store listing. | Owner |
| D3 | Files are chosen via the **system file picker**; no "open with" / share-target integration in v1. | Owner |
| D4 | **Solo** development. | Owner |
| D5 | Stack: **Tauri 2.x + Rust + React**; already verified to run on the owner's phone. | Owner |
| D6 | Core logic lives in a **separate Rust crate** (`jwl-core`), independent of Tauri. | This plan |
| D7 | **Parity first**: port upstream behaviour faithfully, use the C# output as the test oracle, change behaviour only deliberately (section 16). | This plan |
| D8 | MVP supports **exactly schema version 16** and manifest version 1; anything else fails with a clear message. | This plan (see 6.4) |
| D9 | MVP is **merge-only**; extras are staged in section 4. | This plan |

---

## 4. Scope

### 4.1 Priorities

| Priority | Capability | Notes |
|---|---|---|
| **P0 (MVP)** | Pick 2..N backups, validate, merge **all** tables (including playlists and media), validate result, write new `.jwlibrary`, save it | Everything else builds on this. Partial table coverage is not acceptable: a restore replaces the user's data, so skipping tables would silently delete it. |
| **P0** | Merge report (counts per table) and clear error messages | Needed for trust. |
| **P1** | Cancel an in-progress merge; choose which file is the "base" manifest; export logs | Quality of life. |
| **P1** | Share sheet to hand the output to other apps | Depends on Android plumbing. |
| **P2** | Cleanup tools: remove notes by tag, remove highlights by colour/publication, remove favourites, bookmarks, input fields, playlists; redact notes | Cheap once the core data model exists (small in-memory operations). |
| **P3** | Bible-notes import/export (text import, Excel export) | Expensive: book-name tables, text parsing, verse references, spreadsheet output. Build only if actually used. |
| **P3** | Support for schema versions other than 16 | Needs fixtures for those versions. |

### 4.2 Explicit non-goals

- iOS, desktop, or store distribution.
- Cloud sync, accounts, analytics or any network use.
- Editing individual notes or highlights.
- Direct reading from or writing into JW Library's own storage. The app only handles exported backup files.

---

## 5. Requirements

### 5.1 Functional requirements

| ID | Requirement |
|---|---|
| **FR-1** | The user can select two or more files via the system file picker. The picker must not be restricted by MIME type (Android often reports `application/octet-stream` or `application/zip` for `.jwlibrary`); files are validated by **content**, not extension. |
| **FR-2** | Each selected file is validated: valid zip; `manifest.json` present; manifest `version == 1`; `userDataBackup.schemaVersion == 16`; database entry named in the manifest exists; required manifest fields (`name`, `creationDate`, `userDataBackup.databaseName`, `deviceName`, `hash`, `lastModifiedDate`) are non-empty. |
| **FR-3** | After validation, show a **per-file summary**: file name, device name, creation date, and row counts per table. |
| **FR-4** | Merge the validated files using the rules in section 7. |
| **FR-5** | Report progress by stage (loading, cleaning, merging, validating, writing) while merging. |
| **FR-6** | Produce a **new** `.jwlibrary` file in app cache. Input files are never opened for writing. |
| **FR-7** | Show a **merge report** (counts per table: per input and merged) before the user commits to saving. |
| **FR-8** | The user saves the output to a location they choose (system save dialog). |
| **FR-9** | If post-merge validation fails, **no output is offered**; the error is shown with the failing check. |
| **FR-10** | Errors are human-readable and map to the error taxonomy in 10.4. |
| **FR-11 (P1)** | The user can cancel a running merge. |
| **FR-12 (P1)** | The user can pick which input provides the base manifest (default: first selected). |

### 5.2 Non-functional requirements

| ID | Requirement |
|---|---|
| **NFR-1 Offline** | No network access is needed or used. Release builds should drop the `INTERNET` permission (section 12). |
| **NFR-2 Privacy** | Note content and titles are never logged. Logs hold only counts, IDs and stage names. |
| **NFR-3 Determinism** | Same inputs and same input order produce the same merged data (IDs, positions), excluding timestamps and the manifest hash if it depends on timestamps. |
| **NFR-4 Memory** | Media files are streamed between zip archives, never fully loaded into memory or sent through the JS bridge. |
| **NFR-5 Performance** | Target (to be measured on the real fixtures, not assumed): merge of the two test backups completes in under 30 seconds on the owner's phone without blocking the UI thread. |
| **NFR-6 Robustness** | Corrupt, truncated, or hostile zips fail with an error; they never crash the app. Reject zip entries with path traversal names (`..`, absolute paths) when copying media. |
| **NFR-7 Compatibility** | Output must restore in the JW Library version the owner uses. |

### 5.3 Safety requirements

| ID | Requirement |
|---|---|
| **S-1** | Never modify or delete input files. |
| **S-2** | Write output to a temp file in app cache first; only copy to the user's chosen location after validation passes. |
| **S-3** | Run SQLite `PRAGMA integrity_check` and `PRAGMA foreign_key_check` on the generated database before offering the file. |
| **S-4** | The result screen must state: *restoring replaces all JW Library data on the device; export a fresh backup from JW Library first and keep the original files.* |
| **S-5** | Unknown schema or manifest versions fail closed (no best-effort attempts). |

---

## 6. Domain specification: the `.jwlibrary` format

### 6.1 Container

A `.jwlibrary` file is a **zip archive** containing:

| Entry | Purpose |
|---|---|
| `manifest.json` | Backup metadata (6.2). |
| `userData.db` (name given by `manifest.userDataBackup.databaseName`) | SQLite database with the user's data. Name lookups are **case-insensitive**. |
| Media files | One entry per `IndependentMedia.FilePath` (playlist media/thumbnails). |
| `default_thumbnail.png` | Copied into the output if present in any source archive. |

### 6.2 Manifest (`manifest.json`)

Serialized camelCase. Fields used by upstream:

```jsonc
{
  "name": "string",            // backup name (no extension)
  "creationDate": "string",    // date/time string
  "version": 1,                // manifest schema version; only 1 supported
  "type": 0,                   // semantics unknown; preserve as-is
  "userDataBackup": {
    "databaseName": "userData.db",
    "deviceName": "string",
    "hash": "string",          // SHA-256, lowercase hex (see 8.3 and Q1)
    "lastModifiedDate": "string",
    "schemaVersion": 16
  }
}
```

**Rule:** the Rust manifest model must **preserve unknown fields** (use `#[serde(flatten)]` into a `serde_json::Map`) so future JW Library fields are not dropped.

### 6.3 Database

The SQLite database holds 15 data tables plus a one-row `LastModified` table. Column-level specs are in [Appendix A](#appendix-a--table-schemas). Relationships that drive the merge:

```mermaid
erDiagram
    Location ||--o{ UserMark : "LocationId"
    Location ||--o{ Note : "LocationId"
    Location ||--o{ Bookmark : "LocationId / PublicationLocationId"
    Location ||--o{ InputField : "LocationId"
    Location ||--o{ TagMap : "LocationId"
    Location ||--o{ PlaylistItemLocationMap : "LocationId"
    UserMark ||--o{ BlockRange : "UserMarkId"
    UserMark ||--o{ Note : "UserMarkId (optional)"
    Note ||--o{ TagMap : "NoteId"
    Tag ||--o{ TagMap : "TagId"
    PlaylistItem ||--o{ TagMap : "PlaylistItemId"
    PlaylistItem ||--o{ PlaylistItemIndependentMediaMap : ""
    PlaylistItem ||--o{ PlaylistItemLocationMap : ""
    PlaylistItem ||--o{ PlaylistItemMarker : ""
    IndependentMedia ||--o{ PlaylistItemIndependentMediaMap : ""
    PlaylistItemMarker ||--o{ PlaylistItemMarkerBibleVerseMap : ""
    PlaylistItemMarker ||--o{ PlaylistItemMarkerParagraphMap : ""
```

`TagMap` points at **exactly one** of `LocationId`, `NoteId`, `PlaylistItemId`. `PlaylistItem.ThumbnailFilePath` refers to `IndependentMedia.FilePath`.

### 6.4 Version policy

Upstream accepts schema `<= 16`, but its reader selects all tables and columns of the v16 shape, so older schemas would not work reliably. **MVP accepts exactly schema 16** and manifest version 1. Anything else produces `UnsupportedSchemaVersion` / `UnsupportedManifestVersion` with the found and supported versions. Schema 17+ is the expected future break; see risk R2.

---

## 7. Merge specification

This section specifies the behaviour to port. It is derived from `Merger.cs`, `Cleaner.cs`, `Database.cs`, `DatabaseForeignKeyChecker.cs` and `BackupFileService.cs`. Where the upstream logic looks questionable, it is listed in 7.7 and **ported as-is** until an experiment decides otherwise.

### 7.1 Pipeline

```mermaid
flowchart TD
    A[Pick files] --> B[Load + validate each backup]
    B --> C[Clean each database]
    C --> D[Create blank destination DB]
    D --> E{For each source DB, in order}
    E --> F[Clear ID translators]
    F --> G[FixupAnomalies on source]
    G --> H[Merge tables in fixed order, 7.4]
    H --> I[PlaylistItemsCleanup on destination]
    I --> J[CheckValidity]
    J --> E
    E -->|done| K[Build manifest, 7.6]
    K --> L[Write output, section 8]
    L --> M[integrity_check + foreign_key_check]
    M --> N[Offer save]
```

### 7.2 Global rules

- **Destination IDs** are allocated sequentially from 1, per table, using counters that **persist across all source databases** within one merge run (counters reset once at the start of the run).
- **ID translators** (`source id → destination id`, one per entity type) are **cleared for each source database**. A lookup of an unknown ID returns `0`, which is treated as "not translated / skip".
- **Order matters**: sources are merged in the order given; the first source's manifest is the base (FR-12).
- Destination lookups use indexes that must be **kept in sync** with inserts (upstream uses lazy dictionaries plus `Add…AndUpdateIndex` helpers). Rust should expose explicit index structures (`HashMap`) updated on every insert.
- Integer IDs use `i64` in Rust (SQLite rowids).

### 7.3 Pre-merge: Clean and FixupAnomalies

**Clean** (per backup, before merging) removes redundant rows, in this order, and counts the removed rows:

1. **BlockRange**: remove ranges whose `UserMarkId` does not exist, and duplicates of the same `UserMarkId` (keep the first encountered in reverse iteration order as upstream does; verify in tests).
2. **TagMap**: remove entries with a missing tag, missing note, or missing location.
3. **Location**: remove locations not referenced by any bookmark (either location column), note, user mark, tag map, input field, or playlist-item location map.
4. **IndependentMedia**: remove media not referenced by a playlist-item media map or by a playlist item's thumbnail path.
5. **PlaylistItemMarker**, **PlaylistItemMarkerBibleVerseMap**, **PlaylistItemMarkerParagraphMap**, **PlaylistItemLocationMap**, **PlaylistItemIndependentMediaMap**: remove entries whose parent playlist item or marker is not "in use".
6. **PlaylistItem**: remove items not referenced by any media map, location map, marker, or tag map.

"Playlist item in use" = referenced by `PlaylistItemIndependentMediaMap`, `PlaylistItemLocationMap`, `PlaylistItemMarker`, or `TagMap.PlaylistItemId`.

**FixupAnomalies** (per source, inside the merge) repairs rather than deletes where possible, then rebuilds indexes if anything changed:

| Fix | Action |
|---|---|
| Duplicate `Location` (same `KeySymbol\|IssueTagNumber\|MepsLanguage\|DocumentId\|Track\|Type`, only when `Track` and `DocumentId` are both non-null) | Remove the duplicate (iterating from the end). |
| `BlockRange` without a valid `UserMark` | Remove. |
| `Bookmark` with a missing `LocationId` or `PublicationLocationId` location | Remove. |
| `Note` with invalid `UserMarkId` | Set `UserMarkId = NULL`. |
| `Note` with invalid `LocationId` | Set `LocationId = NULL`. |
| `TagMap` with note target missing the tag or the note; or a missing location target | Remove. |
| `UserMark` with a missing location | Remove. |

### 7.4 Per-table merge rules (execution order)

For each source database, tables are merged in **this exact order**:

| # | Table | Dedupe key (against destination) | If duplicate | If new |
|---|---|---|---|---|
| 1 | **UserMark** | `UserMarkGuid` | Map source id → existing id | Insert the referenced `Location` first, then insert user mark with new id and translated `LocationId` |
| 2 | **Note** | `Guid` | If `existing.LastModified < source.LastModified` then overwrite **only** `Title`, `Content`, `LastModified`. Always map source id → existing id | Insert referenced location if untranslated; insert note with new id, translated `UserMarkId` and `LocationId` (when non-null) |
| 3 | **InputField** | `(translated LocationId, TextTag)` (case-insensitive tag) | Keep existing; no update | Requires a source location; insert location, then insert field with translated `LocationId` |
| 4 | **IndependentMedia** | `FilePath` (trimmed) | Map source media id → existing id | Insert via 7.5.1 |
| 5 | **PlaylistItem** | `Label \| ThumbnailFilePath` | Map source id → existing id | Insert with new id; `ThumbnailFilePath` translated through the media file-path translator when present |
| 6 | **PlaylistItemIndependentMediaMap** | `PlaylistItemId \| IndependentMediaId` (destination ids) | Skip | Translate both ids; **skip if either is 0**; insert; then run the "missing maps" repair (7.5.2) |
| 7 | **PlaylistItemLocationMap** | key `locationid-{LocationId}` (destination location id) | Skip | Requires source location; insert location; translate ids (**skip if either is 0**) |
| 8 | **PlaylistItemMarker** | see quirk Q-4 | see quirk | Translate `PlaylistItemId` (**skip if 0**); insert with new id; record marker id translation |
| 9 | **PlaylistItemMarkerBibleVerseMap** | see quirk Q-4 | see quirk | Add with translated marker id if > 0 |
| 10 | **PlaylistItemMarkerParagraphMap** | see quirk Q-4 | see quirk | Add with translated marker id if > 0 |
| 11 | **Tag** | `(Type, Name)` | Map source id → existing id | Insert with new id |
| 12 | **TagMap** | per target, see 7.5.3 | Skip | Insert per 7.5.3, then **normalise** (7.5.4) |
| 13 | **BlockRange** | overlap against destination ranges of the translated `UserMarkId` (7.5.5) | Skip | Insert with new id and translated `UserMarkId`; **skip if translated id is 0** |
| 14 | **Bookmark** | `(translated LocationId, translated PublicationLocationId)` | Skip | Requires both source locations; insert both; insert bookmark with new id; assign slot (7.5.6) |

After step 14: **PlaylistItemsCleanup** (7.5.7), then **CheckValidity** (7.5.8). Validity is checked after **each** source is merged and again before writing.

### 7.5 Detailed rules

#### 7.5.1 Location insertion (on demand)

Locations are inserted lazily, only when something references them. Given a source location:

1. If it is already translated, do nothing.
2. Look up the destination by **value key**:
   `KeySymbol|IssueTagNumber|MepsLanguage|Type|BookNumber(-1 if null)|ChapterNumber(-1)|DocumentId(-1)|Track(-1)|Specialty("" if null)|Edition("" if null)`
3. If found, record translation to the existing id. Otherwise clone with a new id (`++maxLocationId`) and record the translation.

The destination also keeps a Bible-chapter index (`BookNumber-ChapterNumber-KeySymbol`), used later for notes import; not needed for MVP.

#### 7.5.2 Independent media insertion and map repair

- **Insert**: look up destination media by `Hash`. If found, record a file-path translation (source path → existing path) **unless the existing path is already a key in the translator** (upstream behaviour; see Q-2). If not found, clone with a new id and record the **id** translation.
- **Missing maps repair** (runs after step 6): for each destination playlist item with a non-empty `ThumbnailFilePath` and **no** `PlaylistItemIndependentMediaMap` row, find the media with that `FilePath`; if it exists, insert a map with `DurationTicks = 40000000`.

#### 7.5.3 TagMap insertion

For each source tag map, `tagId = translate(TagId)`:

| Target | Resolve | Duplicate check |
|---|---|---|
| `LocationId` | translate; if 0, insert the source location, then translate | `FindTagMapForLocation(tagId, id)` |
| `NoteId` | translate through the note translator | `FindTagMapForNote(tagId, id)` |
| `PlaylistItemId` | translate through the playlist translator | `FindTagMapForPlaylistItem(tagId, id)` |

Insert only when `id != 0` and no duplicate exists. On insert: clone, assign `++maxTagMapId`, translate `TagId`, clear all three target columns, then set only the resolved one. For playlist targets, skip the insert when another playlist item already tagged with the same tag has the **same `Label` and `ThumbnailFilePath`**.

#### 7.5.4 TagMap normalisation (after every source)

1. Group all destination tag maps by `TagId`; within each group, order by `Position` and renumber `Position` as `0, 1, 2, …` (unique constraint on `(TagId, Position)`).
2. Re-assign `TagMapId` sequentially `1..n` in list order.

#### 7.5.5 BlockRange overlap

Two ranges overlap when:
- both `StartToken` and `EndToken` are equal (including both null); or
- no token is null **and** `r2.Start < r1.End && r2.End > r1.Start`.

If any token is null and the pairs are not equal, they do **not** overlap. A source range is inserted only if no existing destination range for the same translated `UserMarkId` overlaps it.

#### 7.5.6 Bookmark slots

Slot = per-publication-location counter: the first bookmark inserted for a publication location gets `0`, then `1`, `2`, … (the counter is keyed by the destination `PublicationLocationId`). Source bookmarks are read sorted by `Slot` ascending so relative order is preserved. Upstream notes only **10 slots** exist per publication but does **not** enforce a cap; see Q-5.

#### 7.5.7 PlaylistItemsCleanup (destination)

Remove every playlist item that has **no** independent-media map, **no** location map and **no** marker; also remove tag maps pointing to the removed items.

#### 7.5.8 CheckValidity

Raises an error (`ValidationFailed` with the specific check) if any of the following is violated. Rebuild all indexes first.

- BlockRange → UserMark exists
- Bookmark → both locations exist
- InputField → location exists
- Note → UserMark (if set) and Location (if set) exist
- TagMap → Tag exists; Note / Location / PlaylistItem (whichever is set) exists
- UserMark → Location exists
- PlaylistItem → if `ThumbnailFilePath` non-blank, a media row with that `FilePath` exists
- PlaylistItemIndependentMediaMap → playlist item and media exist
- PlaylistItemLocationMap → playlist item and location exist
- PlaylistItemMarker → playlist item exists
- PlaylistItemMarkerBibleVerseMap / ParagraphMap → marker exists

### 7.6 Manifest for the merged backup

Start from a clone of the **base** (first) input manifest, then set:

| Field | Value |
|---|---|
| `name` | upstream uses `"JWLMerge"`; see decision D-4 |
| `creationDate` | now, formatted as ISO 8601 with offset, seconds precision (upstream: `yyyy-MM-ddTHH:mm:ssK`) |
| `userDataBackup.deviceName` | upstream uses `"JWLMerge"`; see D-4 |
| `userDataBackup.databaseName` | `"userData.db"` |
| `userDataBackup.hash` | SHA-256 hex, lowercase; **which file it is computed from is Q-1** |

All other fields (including `lastModifiedDate`, `schemaVersion`, `type`, `version`) are copied from the base. Upstream does **not** refresh `lastModifiedDate`.

### 7.7 Known quirks in upstream (port as-is, verify, decide)

| ID | Observation | Plan |
|---|---|---|
| **Q-1** | The manifest hash is computed from the **extracted source/reference database file**, not from the newly generated merged database that is actually zipped. | Experiment E1 (section 16). |
| **Q-2** | When a media row is matched by **hash**, only the **file-path** translator is updated, not the media-**id** translator. Maps that reference that media then translate to id `0` and are skipped; the later "missing maps" repair may compensate for thumbnails. | Port as-is; add a test with duplicate media across the two fixtures; decide whether to fix. |
| **Q-3** | `PlaylistItemLocationMap` dedupe key uses only `LocationId`, so two playlist items pointing at the same location collapse to one map. | Port as-is; check against fixtures. |
| **Q-4** | For markers and their verse/paragraph maps, the destination lookup uses the **source** marker id against **destination** marker ids. This only behaves as intended when id spaces happen to coincide. | Port as-is; compare against C# output; review carefully, this is the most likely place for silent divergence. |
| **Q-5** | No cap is enforced on bookmark slots (comment says 10 per publication). | Check whether the restored database enforces uniqueness on `(PublicationLocationId, Slot)`; add a cap with a warning if so. |
| **Q-6** | `UpdateManifest` does not refresh `lastModifiedDate`. | Keep; revisit if JW Library displays it. |

Every quirk that is changed deliberately gets an entry in the decision log (section 16) with the test that justifies it.

---

## 8. Write-path specification

### 8.1 Steps

1. Run `CheckValidity` on the merged database (7.5.8).
2. Pick a **reference backup** (the base input) and extract its database to a temp file; it supplies the **schema**.
3. Create the output database: copy the reference DB using SQLite's **online backup API**, then `DELETE FROM` every data table, set `LastModified` to now (`strftime('%Y-%m-%dT%H:%M:%SZ','now')`), and `VACUUM`.
4. Populate tables with explicit column lists, **one transaction per table**, in this order: `Location`, `UserMark`, `Tag`, `Note`, `IndependentMedia`, `PlaylistItem`, `PlaylistItemIndependentMediaMap`, `PlaylistItemLocationMap`, `PlaylistItemMarker`, `PlaylistItemMarkerBibleVerseMap`, `PlaylistItemMarkerParagraphMap`, `TagMap`, `InputField`, `Bookmark`, `BlockRange`.
5. Run `PRAGMA integrity_check` and `PRAGMA foreign_key_check`; both must be clean (S-3).
6. Compute the hash (8.3) and build the manifest (7.6).
7. Create the output zip: `manifest.json` (camelCase JSON), then media entries (8.2), then the database entry named `userData.db`.
8. Write to a temp file in app cache; copy to the user's chosen location only after steps 1-7 pass.

### 8.2 Media copy

For each `IndependentMedia` row in the merged database, find the entry named `FilePath` in the **source archives** (searched in input order) and stream it into the output zip. Track already-copied paths to avoid duplicates. Also copy `default_thumbnail.png` from the first source archive that has it. Entries must be rejected if the name is absolute or contains `..`. A media row with no matching entry in any source is reported as a **warning** in the merge report (not silently ignored).

### 8.3 Hash

SHA-256 of a database file, lowercase hex, computed by streaming. **Which database file** is hashed is the open question Q-1; the default for implementation is "hash the **final** database", pending experiment E1, because that is semantically what the manifest field claims.

---

## 9. Architecture

### 9.1 Overview

```mermaid
flowchart LR
    UI[React UI] -->|invoke / Channel| CMD[src-tauri commands]
    CMD --> CORE[crates/jwl-core]
    CORE --> SQL[(rusqlite, bundled SQLite)]
    CORE --> ZIP[zip + sha2]
    CMD --> PLUG[tauri-plugin-dialog / fs]
```

### 9.2 Repository layout (target)

```
JWA-Merge/
├─ crates/
│  └─ jwl-core/                 # pure Rust library; no Tauri dependency
│     ├─ Cargo.toml
│     └─ src/
│        ├─ lib.rs
│        ├─ error.rs            # JwlError taxonomy (10.4)
│        ├─ manifest.rs         # Manifest, UserDataBackup (+ unknown-field passthrough)
│        ├─ model.rs            # row structs per table (Appendix A)
│        ├─ database.rs         # Database struct, indexes, FixupAnomalies
│        ├─ db_io.rs            # read all tables; create/clone/populate output DB
│        ├─ clean.rs            # Cleaner
│        ├─ merge.rs            # Merger + IdTranslator
│        ├─ validity.rs         # CheckValidity
│        ├─ backup.rs           # load / inspect / write / orchestrate
│        └─ report.rs           # MergeReport, counts, warnings
│     └─ tests/                 # integration + differential tests
├─ fixtures/                    # gitignored; personal data (see 13.5)
├─ src-tauri/                   # thin Tauri layer (commands, capabilities, plugins)
├─ src/                         # React UI
└─ Implementation Plan.md
```

`src-tauri/Cargo.toml` depends on `jwl-core` by path (`path = "../crates/jwl-core"`). The core can then be built and tested with plain `cargo test` in `crates/jwl-core` on a laptop, without an Android toolchain.

### 9.3 Core crate dependencies

| Crate | Purpose | Notes |
|---|---|---|
| `rusqlite` (features: `bundled`, `backup`) | SQLite read/write and online backup | `bundled` avoids reliance on the device's system SQLite; needs the NDK C compiler during Android builds (experiment E4). |
| `zip` | Read/write archives | Stream entries. |
| `sha2` | SHA-256 | |
| `serde`, `serde_json` | Manifest | `flatten` for unknown fields. |
| `uuid` | GUID parsing for notes and user marks | |
| `time` or `chrono` | Parse note `LastModified`, format `creationDate` | Unparseable timestamps are treated as oldest. |
| `thiserror` | Error enum | |

### 9.4 Data model rules (Rust)

- One struct per table, using `Option<T>` for nullable columns; columns are listed explicitly (no reflection).
- `Database` holds a `Vec<T>` per table and explicit `HashMap` indexes mirroring upstream (by id, by GUID, by value key, by tag type and name, tag-map keys, bookmark key, media path and hash, playlist keys). Mutating helpers update the indexes; bulk changes (`FixupAnomalies`, `CheckValidity`) rebuild them.
- Tick columns read as `f64` where upstream uses a double (`DurationTicks`, `BaseDurationTicks`); confirm each column's declared SQLite type against the real DB before finalising (use `rusqlite::types::Value` if a column can hold either).
- `IdTranslator`: `HashMap<i64, i64>` with `get(id) -> i64` returning `0` when missing, `add(src, dst)`, `clear()` (behaviour inferred from usage in `Merger.cs`).

### 9.5 Concurrency and I/O model

- Commands that do real work run on a blocking thread (`tauri::async_runtime::spawn_blocking`) so the UI stays responsive.
- All heavy I/O happens in Rust. JS only passes paths/URIs and receives small JSON.
- **Android file access** (verified by E2/E3 on device, 2026-10-26): the dialog plugin (`dialog-2.8.3`) returns a `content://` URI in JS (`open()` / `save()`); Rust converts with `parse::<FilePath>()` → `Url`; `Fs::open` (`fs-2.7.1`, `android.rs:37-41`) streams through `ContentResolver`. Copy to cache with `std::io::copy` in `spawn_blocking`; save to user-chosen destination with `OpenOptions {write:true, truncate:true}` (mode `"wt"`, no `create` needed — save dialog creates the file). No new capabilities or manifest permissions needed (step 1 checklist). `.jwlibrary` extension preserved; Android renames on overwrite rather than overwriting. No file bytes cross JS (E8 confirmed by source). Display name not available from content URI; fall back to manifest `name` (plan 10.2).

---

## 10. Backend API specification

### 10.1 Commands

| Command | Input | Output | Notes |
|---|---|---|---|
| `inspect_backup` | `path: String` (cache path), `work_dir: String` (caller-supplied, e.g. `app_cache_dir/inspect_work`) | `BackupSummary` + file name (shell adds display file name; `name` from manifest included in summary) | Validates per FR-2; `jwl-core` extracts DB to temp file inside `work_dir`, deletes on all exit paths; no merge. |
| `merge_backups` | `inputs: Vec<String>`, `baseIndex: u32` (default 0), `onProgress: Channel<ProgressEvent>` | `MergeReport` (includes `outputPath` in cache) | Runs the full pipeline to a temp file; performs S-3 checks. |
| `save_output` | `tempPath: String`, `destination: String` | `()` | Copies the validated temp file to the user's chosen destination. |
| `cancel_merge` (P1) | `jobId: String` | `()` | Cooperative cancellation flag checked between stages and tables. |

(File picking and save dialogs are called from JS through the plugins; `cache_input` copying may be a small helper command if the fs plugin alone is insufficient.)

### 10.2 Types (Rust ↔ TypeScript, camelCase on the wire)

```ts
type TableCounts = Record<TableName, number>;

interface BackupSummary {
  fileName: string;
  name: string;     // manifest `name` (from `Manifest`) — added by M1 / Step 5
  deviceName: string;
  creationDate: string;
  schemaVersion: number;      // always 16 in MVP
  hasMedia: boolean;
  counts: TableCounts;
}

interface ProgressEvent {
  stage: "loading" | "cleaning" | "merging" | "validating" | "writing" | "finishing";
  message: string;            // never contains note content
  current?: number;           // e.g. source index or table index
  total?: number;
}

interface MergeReport {
  outputPath: string;         // in app cache
  inputs: BackupSummary[];
  merged: TableCounts;
  removedByClean: number;     // per upstream "inaccessible rows" count
  warnings: string[];         // e.g. media row without file, dropped rows
  durationMs: number;
}
```

### 10.3 Progress events

Delivered through a Tauri `Channel`, one event per stage transition and per table within the merge stage. Messages mirror upstream progress strings (e.g. "Reading manifest", "Merging databases", " Notes", " Tags", "Checking validity", "Writing merged database file", "Finishing").

### 10.4 Error taxonomy

| Error | Meaning | User action |
|---|---|---|
| `NotAZip` / `MissingEntry(name)` | Not a valid backup or an entry is missing | Re-export the backup |
| `MissingTable(table)` | One of the 15 required tables missing from DB | Re-export the backup |
| `InvalidManifest(reason)` | Missing/empty required manifest field | Re-export the backup |
| `UnsupportedManifestVersion{found, supported}` | Manifest version differs from 1 | Wait for an app update |
| `UnsupportedSchemaVersion{found, supported}` | Schema differs from 16 | Wait for an app update |
| `ValidationFailed(check)` | A foreign-key style check failed (7.5.8) or `integrity_check`/`foreign_key_check` failed | Report; no output produced |
| `Io(...)`, `Sqlite(...)`, `Zip(...)` | Underlying failure | Retry; check storage space |
| `Cancelled` | User cancelled | None |

Errors serialize as `{ kind, message, details? }`; messages never contain note content.

---

## 11. UI specification

A single-flow app, mobile-first, large tap targets, light and dark theme following the system.

### 11.1 Screens

| Screen | Content | Primary action |
|---|---|---|
| **1. Select** | Explanation line; list of chosen files (name, device, date) with remove buttons; "Add backup" | "Continue" enabled when 2+ valid files |
| **2. Review** | Per-file summary cards (counts per table); selector for base file (P1); safety banner (S-4) | "Merge" |
| **3. Merging** | Stage list with current stage highlighted; progress text; cancel (P1) | none |
| **4. Result** | Merge report (counts per input vs merged, warnings); restore instructions | "Save…" (then share, P1) |
| **5. Error** | Error kind, readable message, what to do next | "Back" |

### 11.2 State machine

```mermaid
stateDiagram-v2
    [*] --> Select
    Select --> Review: 2+ files validated
    Review --> Merging: Merge
    Merging --> Result: success
    Merging --> Error: failure
    Result --> Select: Done
    Error --> Select: Back
```

### 11.3 Copy requirements

- Safety banner (S-4) on Review and Result.
- Result screen includes: "Open JW Library → Settings → Backup and restore → Restore, then choose the saved file." (Verify the exact menu wording on the device and update.)
- Warnings are listed verbatim from the report, with counts.

### 11.4 Frontend structure

`src/` gets: `api.ts` (typed wrappers around `invoke` and the plugins), `state/` (a reducer implementing 11.2), `screens/` (one component per screen), `components/` (FileCard, CountsTable, StageList, Banner). No routing library needed. Remove the template demo assets.

---

## 12. Android specifics

| Topic | Spec |
|---|---|
| SDK | `minSdk 24`, `targetSdk 37` (as generated). |
| Permissions | **None for storage**: file picker and save dialog use scoped storage (no `READ_EXTERNAL_STORAGE` / `WRITE_EXTERNAL_STORAGE` needed; confirmed on device, E2/E3). Remove `INTERNET` from the **release** manifest (debug builds may keep it for the dev server); verify release still runs. |
| ABIs | For a personal tool, build only `aarch64` (arm64-v8a) to cut build time. |
| Plugins to add | `tauri-plugin-dialog` (2.8.3) + `tauri-plugin-fs` (2.7.1); register in `lib.rs`; no new capability scopes needed beyond defaults (step 1 verified). `dialog:default` sufficient for Rust-side `app.dialog()` / `app.fs()` calls. |
| Signing | Debug APK is sufficient for sideloading initially; create a release keystore before sharing builds. Keep the keystore **out of the repo**. |
| Build/run | `npm run tauri android dev`; build APK with `npm run tauri android build -- --debug --apk --target aarch64`. Use `adb logcat` / `adb shell ls /data/data/io.../cache/` for device checks. |
| Large files | Never send file bytes through JS (E8); pass paths only. Memory stay-flat design (stream), measurement unrecorded (E9). |
| File access (confirmed E2/E3) | Picker → `content://` URI; save → `content://`; all I/O in Rust via `Fs::open`; JS only strings; 64 KiB buffer stream; no whole-file loads. |
| Cache hygiene | Delete cached inputs / temp outputs after Result/Error screen and on app start. `work_dir` (`app_cache_dir/inspect_work`) cleaned by `jwl-core` on exit paths (see 10.1 / 10.2 updates). |

---

## 13. Testing strategy

### 13.1 Test layers

| Layer | What | Where |
|---|---|---|
| **Unit** | IdTranslator; location value key; block-range overlap; tag-map normalisation; manifest round-trip with unknown fields; date parsing; zip entry-name safety | `jwl-core` unit tests |
| **Per-rule** | One test per row in the 7.4 table using tiny synthetic databases built in-memory | `jwl-core/tests` |
| **Differential** | Run the **upstream C#** merge (desktop app or `JWLMergeCLI.exe`) on the same fixtures; compare resulting databases table by table with the Rust output | `jwl-core/tests` + fixtures |
| **Property-style** | Merging A with A is equivalent to A; merging with an empty backup is equivalent to the other backup; the result always passes `CheckValidity` and SQLite checks; merge of (A,B) and (B,A) differ only where ties or ordering are expected | `jwl-core/tests` |
| **Round trip** | Load A and write A unchanged (identity); compare tables to A | `jwl-core/tests` |
| **On-device** | Restore the Rust-produced file in JW Library and inspect notes, highlights, bookmarks, tags, playlists | Manual checklist (13.4) |

### 13.2 Differential comparison method

1. Produce `expected.jwlibrary` with upstream from the two fixtures (same input order).
2. Extract the `userData.db` of both outputs; dump every table with `ORDER BY` natural keys.
3. Compare **exactly first** (a faithful port should reproduce the IDs); if IDs differ, compare on natural keys (GUIDs, value keys) and investigate each difference; each difference is either a bug or a recorded decision.
4. Compare media entries by name and SHA-256.

### 13.3 Test matrix (fixtures A and B)

| Scenario | Expectation |
|---|---|
| A + B | Matches upstream output |
| B + A | Valid; differs from A+B only where order legitimately matters (list in test notes) |
| A alone (identity) | Equivalent to A after Clean |
| A + A | Equivalent to A |
| Manifest with `schemaVersion: 17` (edited copy) | `UnsupportedSchemaVersion` |
| Manifest `version: 2` | `UnsupportedManifestVersion` |
| Truncated zip / missing DB entry / missing manifest | Clean error, no crash |
| Media row whose file is missing in all sources | Warning in report |
| Zip entry named `../x` | Rejected |

### 13.4 On-device checklist (manual, each milestone that writes output)

- [ ] JW Library accepts the file in Restore without errors.
- [ ] Note count matches the merge report; spot-check notes from both devices.
- [ ] Highlights present in both colour sets; overlapping highlights not duplicated.
- [ ] Bookmarks present with sensible slots.
- [ ] Tags and tagged items correct; favourites intact.
- [ ] Playlists open; media and thumbnails display.
- [ ] Input fields (if any) present.
- [ ] Restoring the **original** backups afterward still works (the app did not alter them).

### 13.5 Fixture handling (important)

The fixtures contain personal data (notes, reading habits, media). The GitHub repository is public.

- Add `fixtures/` to `.gitignore` **before** copying any backup in.
- Commit only **redacted or synthetic** fixtures. The upstream desktop app has a redact-notes feature that keeps lengths but replaces content; highlights, bookmarks and media may still be personal, so review before committing.
- CI (if added) runs only tests that need no private fixtures.

### 13.6 Quality gates

`cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test` for `jwl-core`; `tsc --noEmit` for the frontend. A GitHub Actions workflow can run these on every push (optional).

---

## 14. Milestones and roadmap

Effort is a rough guess for part-time solo work; treat it as a range to re-plan against, not a commitment.

| Milestone | Goal | Key tasks | Exit criteria | Rough effort |
|---|---|---|---|---|
| **M0: Foundations** | Project ready for real work | Create `crates/jwl-core`; path-depend from `src-tauri`; add `.gitignore` entry for `fixtures/`; add LICENSE/NOTICE (section 17); CI skeleton; remove template demo | `cargo test` runs on core; app still launches on the phone | 0.5–1 day |
| **M1: Device spike** | Prove the risky plumbing on the phone | Install dialog + fs plugins and capabilities; pick a file; copy to cache; `inspect_backup` (unzip, open `userData.db`, return manifest + row counts); confirm `rusqlite` `bundled`+`backup` builds and runs on Android; save-dialog write of a copied file | Fixture A's summary shown on the phone; a copied file saved to Downloads and readable | 2–4 days |
| **M2: Read/write parity** | Models, reader, writer, identity round trip | `model.rs`, `manifest.rs`, `db_io.rs`; write A unchanged via the clone-schema path; run experiments E1 (hash) and E2/E3 | Identity output restores in JW Library; hash decision recorded | ~1 week |
| **M3: Merge engine** | Cleaner, merger, validity, report | `clean.rs`, `merge.rs`, `validity.rs`, `report.rs`; per-rule tests; differential test vs upstream on A+B | Differential test passes or every difference is explained in the decision log; property tests pass | 1–2 weeks |
| **M4: App flow** | Usable UI end to end | Commands (10.1), progress channel, five screens (11), error mapping | A+B merged on the phone from the UI; result saved and restored in JW Library; on-device checklist passes | ~1 week |
| **M5: Hardening** | Trust and polish | Cancel (P1); media warnings; cache cleanup; drop `INTERNET` in release; negative tests (13.3); release signing | Full matrix (13.3) green; release APK installs and works | 3–5 days |
| **M6: Extras (optional)** | Pull in P2/P3 only if wanted | Cleanup tools one by one; Bible-notes only if used | Each extra has tests against fixtures | per feature |

Milestones M1 and M2 are where the plan can change shape. If M1 shows a Tauri-on-Android blocker that cannot be solved, the core crate (M0, M2, M3) is still reusable behind a different shell.

---

## 15. Risks and mitigations

| ID | Risk | Likelihood | Impact | Mitigation |
|---|---|---|---|---|
| **R1** | Output restores incorrectly or crashes JW Library | Medium | **High** | Identity round trip early (M2); S-1..S-5; on-device checklist; keep originals; differential tests. |
| **R2** | JW Library bumps the schema (v17+) and the app refuses to read new backups | High over time | Medium | Fail closed; keep the core small and well-tested so schema updates are quick; track upstream for schema changes. |
| **R3** | Silent divergence from upstream in marker/media/location-map handling (Q-2..Q-4) | Medium | High | Differential tests; explicit quirk list; review those code paths first. |
| **R4** | Android file access (content URIs, save dialog) behaves differently than expected | Medium | Medium | Spike in M1 before building UI; cache-copy approach. |
| **R5** | `rusqlite` `bundled`/`backup` fails to cross-compile for Android | Low–Medium | Medium | Experiment E4 in M1; fallback: build SQLite via the NDK toolchain or an alternative binding. |
| **R6** | Manifest hash semantics (Q-1) cause restore rejection | Low–Medium | High | Experiment E1 with both variants. |
| **R7** | Large backups with media exhaust memory or time | Low–Medium | Medium | Stream media; measure with the real fixtures; spawn blocking work. |
| **R8** | Personal data leaked via the now-public repo | Medium | High | `.gitignore` before copying fixtures; commit only redacted data; consider making the repo private again. |
| **R9** | Solo maintainer; upstream project is single-maintainer | High | Medium | Keep scope to MVP; document decisions; automated tests. |
| **R10** | Hostile or corrupt files | Low | Medium | Entry-name checks; error handling for zip/SQLite; no `unwrap` on external input. |

---

## 16. Open questions and experiments

### 16.1 Experiments (answer by running them)

| ID | Question | How | Decides |
|---|---|---|---|
| **E1** | Does JW Library verify the manifest hash? | Produce two otherwise-identical outputs: hash of the **final** DB vs hash of the **reference** DB (upstream behaviour); restore each | Q-1 / 8.3 |
| **E2** | Can the app read a file chosen via the dialog plugin (content URI → cache copy)? | M1 spike (Step 2) | Section 9.5 — mechanism confirmed (end-to-end save), quantitative fields blank (asked) |
| **E3** | Can the app write the result to a user-chosen location? | M1 spike (Step 3) | Save flow — confirmed (all fields filled; `content://` URI, `OpenOptions` first success, SHA-256 match, extend preserved, rename-on-overwrite) |
| **E4** | Do `rusqlite` `bundled` + `backup` build and run on Android arm64? | M1 spike (Step 5) | Dependency choice — qualitatively confirmed (DB opens), counts/time unrecorded (asked) |
| **E5** | Peak memory/time for the two fixtures on the phone? | Instrument `merge_backups` | NFR-4/5 |
| **E6** | Does the restored DB enforce a unique `(PublicationLocationId, Slot)` / slot cap? | Inspect the schema in the fixture DB (`.schema Bookmark`) | Q-5 |
| **E7** | Are tick columns stored as INTEGER or REAL? | Inspect fixture schema | 9.4 |

### 16.2 Decisions to make

| ID | Decision | Options | Default |
|---|---|---|---|
| **D-1** | Hash source (Q-1) | final DB / reference DB | final DB, subject to E1 |
| **D-2** | Quirks Q-2..Q-4 | preserve / fix | preserve until differential tests prove an issue |
| **D-3** | Bookmark slot cap (Q-5) | none / cap at 10 with warning | decided by E6 |
| **D-4** | Output manifest `name` and `deviceName` | keep `"JWLMerge"` / use app name | keep for parity; revisit after E1 |
| **D-5** | Where to save by default | always ask / remember last | always ask |
| **D-6** | Make the GitHub repo private again | yes / no | yes, once collaboration is not needed |

---

## 17. Legal, licensing and privacy

- **License:** the port is a derivative of an MIT-licensed project. Include the upstream copyright and permission notice (a `NOTICE` or `THIRD_PARTY_LICENSES` file) and credit DavidIQ/JWLMerge and AntonyCorbett/JWLMerge.
- **Trademark:** "JW Library" is a registered trademark of Watch Tower Bible and Tract Society of Pennsylvania. The app is an independent tool; add a disclaimer on the About text and README and avoid using the trademark as the app name. (The project name "JWA-Merge" is not an official name for anything.)
- **Terms of use:** upstream advises reviewing the JW Library terms of use and making your own decision about handling backup data. Keep that notice in the README.
- **Risk notice:** upstream warns that restoring a corrupt backup can crash JW Library and force a reinstall and data reset. Mirror this warning in the app (S-4).
- **Privacy:** fully offline; no analytics; logs contain no personal content (NFR-2); input copies in cache are deleted after use.
- **Personal data in the repo:** see 13.5 and R8.

---

## 18. Definition of done

**MVP is done when all of the following are true:**

1. Two real backups (fixtures A and B) are merged **on the phone** through the UI and saved by the user.
2. JW Library restores the result with no errors, and the on-device checklist (13.4) passes.
3. The differential test against the upstream C# output passes, or every difference is recorded in the decision log with a justification.
4. All scenarios in the test matrix (13.3) pass.
5. Quality gates (13.6) are green.
6. Input files are demonstrably unchanged (hash before = hash after).
7. No personal data is committed; licensing notices are in place.
8. Release APK installs, runs offline, and has no unneeded permissions.

---

## Appendix A — Table schemas

Columns as read by the upstream data layer (v16). `?` marks nullable columns. Types are logical; confirm against the real schema (E7).

| Table | Columns |
|---|---|
| **Location** | `LocationId` int, `BookNumber`? int, `ChapterNumber`? int, `DocumentId`? int, `Track`? int, `IssueTagNumber` int, `KeySymbol` text, `MepsLanguage`? int, `Type` int, `Title`? text, `Specialty`? text, `Edition`? text |
| **Note** | `NoteId` int, `Guid` text, `UserMarkId`? int, `LocationId`? int, `Title`? text, `Content`? text, `LastModified` text, `BlockType` int, `BlockIdentifier`? int |
| **Tag** | `TagId` int, `Type` int, `Name` text |
| **TagMap** | `TagMapId` int, `PlaylistItemId`? int, `LocationId`? int, `NoteId`? int, `TagId` int, `Position` int |
| **BlockRange** | `BlockRangeId` int, `BlockType` int, `Identifier` int, `StartToken`? int, `EndToken`? int, `UserMarkId` int |
| **Bookmark** | `BookmarkId` int, `LocationId` int, `PublicationLocationId` int, `Slot` int, `Title` text, `Snippet`? text, `BlockType` int, `BlockIdentifier`? int |
| **UserMark** | `UserMarkId` int, `ColorIndex` int, `LocationId` int, `StyleIndex` int, `UserMarkGuid` text, `Version` int |
| **InputField** | `LocationId` int, `TextTag` text, `Value` text |
| **IndependentMedia** | `IndependentMediaId` int, `OriginalFileName` text, `FilePath` text, `MimeType` text, `Hash` text |
| **PlaylistItem** | `PlaylistItemId` int, `Label` text, `StartTrimOffsetTicks`? int, `EndTrimOffsetTicks`? int, `Accuracy` int, `EndAction` int, `ThumbnailFilePath`? text |
| **PlaylistItemIndependentMediaMap** | `PlaylistItemId` int, `IndependentMediaId` int, `DurationTicks` number (read as double upstream) |
| **PlaylistItemLocationMap** | `PlaylistItemId` int, `LocationId` int, `MajorMultimediaType` int, `BaseDurationTicks`? number (double upstream) |
| **PlaylistItemMarker** | `PlaylistItemMarkerId` int, `PlaylistItemId` int, `Label` text, `StartTimeTicks` int, `DurationTicks` int, `EndTransitionDurationTicks` int |
| **PlaylistItemMarkerBibleVerseMap** | `PlaylistItemMarkerId` int, `VerseId` int |
| **PlaylistItemMarkerParagraphMap** | `PlaylistItemMarkerId` int, `MepsDocumentId` int, `ParagraphIndex` int, `MarkerIndexWithinParagraph` int |
| **LastModified** | `LastModified` text (single row) |

Notes:
- `Note.LastModified` and `LastModified.LastModified` are ISO-8601 UTC strings of the form `YYYY-MM-DDTHH:MM:SSZ`.
- Known constraints referenced by upstream: a unique index on `Location (KeySymbol, IssueTagNumber, MepsLanguage, DocumentId, Track, Type)`; a unique constraint on `TagMap (TagId, Position)`; a unique `UserMarkId` per `BlockRange`.

---

## Appendix B — Upstream-to-Rust module map

| Upstream (C#) | Rust module | Ported in |
|---|---|---|
| `BackupFileService.cs` (`Load`, `Merge`, `WriteNewBackup`, manifest read/validate, hash, media copy) | `backup.rs` | M2/M3 |
| `Helpers/DataAccessLayer.cs` | `db_io.rs` | M2 |
| `Models/DatabaseModels/*` | `model.rs` | M2 |
| `Models/ManifestFile/*` | `manifest.rs` | M2 |
| `Models/DatabaseModels/Database.cs` (indexes, `FixupAnomalies`) | `database.rs` | M2/M3 |
| `Helpers/Cleaner.cs` | `clean.rs` | M3 |
| `Helpers/Merger.cs`, `Helpers/IdTranslator.cs` | `merge.rs` | M3 |
| `Helpers/DatabaseForeignKeyChecker.cs` | `validity.rs` | M3 |
| `Exceptions/*` | `error.rs` | M2 |
| `Events/ProgressEventArgs.cs` | progress callback/channel in `backup.rs` | M3/M4 |
| `RemoveNotesByTag`, `RemoveUnderlining*`, `RemoveFavourites`, `RemoveTags`, `RemoveBookmarks`, `RemoveInputFields`, `RemoveNotes`, `RemovePlaylists` | `ops.rs` (new) | M6 (P2) |
| `RedactService.cs`, `RedactNotes` | `ops.rs` | M6 (P2) |
| `NotesImporter.cs`, `NotesExporter.cs`, `BibleBookNames.cs`, `JWLMerge.ExcelServices`, `JWLMerge.ImportExportServices` | not planned | P3 |
| `JWLMerge` (WPF), `JWLMergeCLI`, `Installer` | not ported | n/a |

---

## Appendix C — Command cheat sheet

| Task | Command (run from repo root unless noted) |
|---|---|
| Add Tauri plugins | `npm run tauri add dialog` and `npm run tauri add fs` |
| Run on the phone (dev) | `npm run tauri android dev` |
| Build a debug APK | `npm run tauri android build -- --debug --apk` (add `--target aarch64` for arm64 only) |
| Build a release APK | `npm run tauri android build -- --apk` |
| Core tests (no Android needed) | `cd crates/jwl-core && cargo test` |
| Lint / format core | `cargo fmt --check` and `cargo clippy -- -D warnings` |
| Type-check frontend | `npx tsc --noEmit` |
| Inspect a fixture DB | `unzip -p fixtures/a.jwlibrary userData.db > /tmp/a.db && sqlite3 /tmp/a.db ".schema"` |

Exact flag spellings can change between Tauri CLI versions; check `npm run tauri android --help` if a command is rejected.

---

## Appendix D — Glossary

| Term | Meaning |
|---|---|
| **Backup / `.jwlibrary`** | Zip file exported by JW Library containing a manifest, a SQLite database, and media. |
| **UserMark** | A highlight/underline; its extent is described by one or more `BlockRange` rows. |
| **Location** | A reference to a place in a publication (book/chapter/document/track). Many tables point to it. |
| **Tag / TagMap** | User-defined tag (including the built-in favourites tag) and its assignment to a note, location or playlist item. |
| **Playlist item** | An item in a JW Library playlist, with optional media, location, and markers. |
| **Independent media** | Media files stored in the backup and used by playlist items. |
| **ID translation** | Mapping source-database row IDs to destination-database row IDs during a merge. |
| **Parity** | The Rust port reproduces upstream behaviour (and output) for the same inputs. |
| **Differential test** | Compare the Rust output to the upstream C# output on the same inputs. |
| **Fail closed** | Refuse unsupported or invalid inputs rather than attempting a best-effort merge. |
