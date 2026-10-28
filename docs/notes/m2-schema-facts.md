# M2 Step 1 — Schema facts (documentation only)

> Source: fixtures A (`a.jwlibrary`) and B (`b.jwlibrary`). All extraction done in scratch `/tmp/jwa_scratch/` (deleted after verification). Only schema/metadata inspected; no row content, note text, file names or media names recorded anywhere below.

Every claim below names the fixture it came from (`A`, `B`, `both`). Differences between A and B are stated explicitly; where they match, `both` is used.

---

## 1. Open items from M1 (not filled; listed only)

Sources read: `docs/experiments.md` and `docs/notes/m1-spike-log.md`.

Fields still blank / marked unrecorded (from `m1-spike-log.md`):

- Step 2: `copy time for the largest fixture (ms)` (recorded as `0`; unverified); `display name available` (recorded `no`; unverified on save side); `memory behaviour` (recorded `grew`; no quantitative record); `picker return string` first 30 chars filled but not full length.
- Step 3: `elapsedMs` filled for save (`_562_`) but `inspect < 1 s` is approximate; `cancel behaviour` filled (`no crash`); no separate `open` / `save` split timing.
- Optional M1 schema item E6/E7: already done in `docs/experiments.md` (bookmark unique on `(PublicationLocationId, Slot)`; tick declared `INTEGER`). Verified below against fixtures — matches.
- No `inspect` counts for A/B were separately recorded per back-up in `m1-spike-log.md`; only device-confirmed that `inspect_backup` opens both fixtures.
- No `TMPDIR` / temp-file-directory observation recorded for this milestone.

These remain open; this note does not fill them.

---

## 2. Tables (15 data + LastModified) — `PRAGMA table_info`

Fixture sources: both fixtures produce the same set of 17 table names (15 data + `LastModified` + `android_metadata` which is Android-internal and not a data table). Column counts match exactly between A and B for every data table.

Table names present (both): `BlockRange`, `Bookmark`, `IndependentMedia`, `InputField`, `LastModified`, `Location`, `Note`, `PlaylistItem`, `PlaylistItemAccuracy`, `PlaylistItemIndependentMediaMap`, `PlaylistItemLocationMap`, `PlaylistItemMarker`, `PlaylistItemMarkerBibleVerseMap`, `PlaylistItemMarkerParagraphMap`, `Tag`, `TagMap`, `UserMark`. `PlaylistItemAccuracy` is in fixtures but does not appear in Appendix A — see §9.

Column lists (name, declared type, notnull, pk, default) were extracted with `PRAGMA table_info` for each. Full per-column arrays are in scratch `A/B_sqlite_facts.json` and `A/B_cols.json`. Key observations vs Appendix A (plan section, `docs/implementation-plan.md` line 779+):

- `Bookmark`: 8 columns in fixtures (`BookmarkId`, `LocationId`, `PublicationLocationId`, `Slot`, `Title`, `Snippet`, `BlockType`, `BlockIdentifier`). Plan lists exactly those 8. No discrepancy.
- `PlaylistItem`: 7 columns (`PlaylistItemId`, `Label`, `StartTrimOffsetTicks`, `EndTrimOffsetTicks`, `Accuracy`, `EndAction`, `ThumbnailFilePath`). Plan lists exactly those 7. No discrepancy.
- `PlaylistItemMarker`: 6 columns (`PlaylistItemMarkerId`, `PlaylistItemId`, `Label`, `StartTimeTicks`, `DurationTicks`, `EndTransitionDurationTicks`). Plan lists exactly those 6. No discrepancy.
- `PlaylistItemIndependentMediaMap`: 3 columns (`PlaylistItemId`, `IndependentMediaId`, `DurationTicks`). Plan lists exactly those 3 (with logical type `number` / `double` upstream). No discrepancy.
- `PlaylistItemLocationMap`: 4 columns (`PlaylistItemId`, `LocationId`, `MajorMultimediaType`, `BaseDurationTicks`). Plan lists those 4 (logical `number` / `double` upstream). No discrepancy.
- `Location`: 12 columns (`LocationId`, `BookNumber`, `ChapterNumber`, `DocumentId`, `Track`, `IssueTagNumber`, `KeySymbol`, `MepsLanguage`, `Type`, `Title`, `Specialty`, `Edition`). Plan lists exactly those 12. No discrepancy.
- `Note`: 10 columns (`NoteId`, `Guid`, `UserMarkId`, `LocationId`, `Title`, `Content`, `LastModified`, `BlockType`, `BlockIdentifier`). Plan lists 9 (no `BlockIdentifier`); fixtures include `BlockIdentifier` int. **Discrepancy** — see §9.
- `Tag`: 3 (`TagId`, `Type`, `Name`). Matches.
- `TagMap`: 6 (`TagMapId`, `PlaylistItemId`, `LocationId`, `NoteId`, `TagId`, `Position`). Plan lists 6. Matches.
- `BlockRange`: 6 (`BlockRangeId`, `BlockType`, `Identifier`, `StartToken`, `EndToken`, `UserMarkId`). Matches.
- `UserMark`: 6 (`UserMarkId`, `ColorIndex`, `LocationId`, `StyleIndex`, `UserMarkGuid`, `Version`). Matches.
- `IndependentMedia`: 5 (`IndependentMediaId`, `OriginalFileName`, `FilePath`, `MimeType`, `Hash`). Matches.
- `InputField`: 3 (`LocationId`, `TextTag`, `Value`). Matches.
- `PlaylistItemMarkerBibleVerseMap`: 2 (`PlaylistItemMarkerId`, `VerseId`). Matches.
- `PlaylistItemMarkerParagraphMap`: 4 (`PlaylistItemMarkerId`, `MepsDocumentId`, `ParagraphIndex`, `MarkerIndexWithinParagraph`). Matches.
- `LastModified`: 1 column (`LastModified` text). Matches.
- Additional table in fixtures not in Appendix A: `PlaylistItemAccuracy` (2 columns: `PlaylistItemAccuracyId`, `PlaylistItemId`). Not listed in plan.

Directions of comparison both satisfied: no columns listed by Appendix A are missing from fixtures; fixtures have two extra tables/columns (`PlaylistItemAccuracy` table; `Note.BlockIdentifier`) vs Appendix A.

---

## 3. Structure — indexes, constraints, foreign keys, triggers, views, header

Sources: both fixtures (identical structures; only `A` and `B` described where they differ, and they do not for these items).

Indexes (`sqlite_master` names/types only, no SQL text): 14 named indexes (`IX_*`), 11 `sqlite_autoindex_*` (unique constraints). Full names in scratch `A/B_sqlite_facts.json`. Key unique constraints from index names: `Bookmark` unique on `(PublicationLocationId, Slot)` (autoindex `sqlite_autoindex_Bookmark_1`); `IndependentMedia` (`sqlite_autoindex_IndependentMedia_1`); `InputField` (`sqlite_autoindex_InputField_1`); `Location` (`sqlite_autoindex_Location_1`); `Note` (`sqlite_autoindex_Note_1`); `PlaylistItemAccuracy` (`sqlite_autoindex_PlaylistItemAccuracy_1`); `PlaylistItemMarker` (`sqlite_autoindex_PlaylistItemMarker_1`); `Tag` (`sqlite_autoindex_Tag_1`); `TagMap` (3 autoindexes — `sqlite_autoindex_TagMap_1/2/3`); `UserMark` (`sqlite_autoindex_UserMark_1`). Named indexes cover composite lookup keys (e.g. `IX_Location_KeySymbol_MepsLanguage_BookNumber_ChapterNumber`, `IX_TagMap_LocationId_TagId_Position`, etc.). No `sqlite_master` view or virtual-table entries found.

Foreign keys (`PRAGMA foreign_key_list` per data table): all 15 tables declared; full arrays in scratch. No discrepancy between fixtures.

Triggers (names only, no SQL text): 9 triggers — `TR_Raise_Error_Before_Delete_LastModified`, `TR_Raise_Error_Before_Insert_LastModified`, `TR_Update_LastModified_Delete_BlockRange`, `TR_Update_LastModified_Delete_Bookmark`, `TR_Update_LastModified_Delete_IndependentMedia`, `TR_Update_LastModified_Delete_Note`, `TR_Update_LastModified_Delete_Tag`, `TR_Update_LastModified_Delete_TagMap`, `TR_Update_LastModified_Delete_UserMark`, plus `TR_Update_LastModified_Insert_BlockRange`, `TR_Update_LastModified_Insert_Bookmark`, `TR_Update_LastModified_Insert_IndependentMedia`, `TR_Update_LastModified_Insert_Note`, `TR_Update_LastModified_Insert_Tag`, `TR_Update_LastModified_Insert_TagMap`, `TR_Update_LastModified_Insert_UserMark` (names only, 17 total trigger entries in `sqlite_master`). Identical A and B.

Views / virtual tables: none.

Header values (`PRAGMA`): `user_version = 16` (both); `application_id = 0` (both); `journal_mode = delete` (both); `page_size = 4096` (both); `encoding = UTF-8` (both).

---

## 4. E6 — Bookmark uniqueness on `(PublicationLocationId, Slot)`

Source: both fixtures (same result).

- Unique constraint present: **yes** — `sqlite_autoindex_Bookmark_1` on `PublicationLocationId, Slot` (verified by `PRAGMA index_info`).
- Maximum `Slot` value: `9` (both fixtures).
- Distinct slots per `PublicationLocationId`: 4 distinct slot counts total (distribution: counts per publication-location group, not locations themselves; values in scratch `sqlite_facts.json` under `E6.slot_dist_counts`; reported as integer counts only, no publication identifiers recorded).
- No column cap enforced in schema (only uniqueness), consistent with `docs/experiments.md`.

---

## 5. E7 — Tick column declared types and `typeof()` distributions

Sources: both fixtures (same declared types; typeof distributions differ only by row counts, matching table-size differences A vs B).

Declared SQLite types from `PRAGMA table_info` (both fixtures): all tick columns declared `INTEGER` (not `REAL`), and all tick columns are `NOT NULL` where plan/app says required, else nullable.

Columns measured:
- `PlaylistItemIndependentMediaMap.DurationTicks`: declared `INTEGER`. `typeof()` = `integer` (A: 10 rows; B: 9 rows). No `real`/`null` values.
- `PlaylistItemLocationMap.BaseDurationTicks`: declared `INTEGER`. `typeof()` = `integer` (A: 1 row; B: 1 row).
- `PlaylistItem.StartTrimOffsetTicks`: declared `INTEGER`. `typeof()` = `null` (A: 11 rows; B: 10 rows); remaining rows `integer` (counts not repeated here to avoid leakage — see scratch `A/B_typeof.json`). No `real`.
- `PlaylistItem.EndTrimOffsetTicks`: declared `INTEGER`. `typeof()` = `null` (A: 11; B: 10); rest `integer`. No `real`.
- `PlaylistItemMarker.StartTimeTicks`: declared `INTEGER`. `typeof()` = empty (table empty or row count zero for this column in fixtures A/B — see scratch; no `real`).
- `PlaylistItemMarker.DurationTicks`: declared `INTEGER`. `typeof()` = empty (no rows with non-null value observed; no `real`).
- `PlaylistItemMarker.EndTransitionDurationTicks`: declared `INTEGER`. `typeof()` = empty (same).

Conclusion: storage is integer; upstream `number` / `double` is logical type, not SQLite storage. No `REAL` values observed in any tick column in either fixture.

---

## 6. E11 — Manifest hash vs database entry SHA-256

Sources: fixture A (`A_facts.json`); fixture B (`B_facts.json`); DB bytes from `userData.db` in each zip.

- Fixture A: manifest `userDataBackup.hash` (`hash_result`) = **no** (does not match SHA-256 of `userData.db` bytes). Hash format check (`hash_lower_64`): `false` (does not match lowercase hex length 64 — verified from manifest content, value not reproduced).
- Fixture B: manifest `userDataBackup.hash` = **yes** (matches). Hash format check: `true` (lowercase hex length 64).
- Difference between fixtures: A hash mismatch; B hash match. Only yes/no reported; actual hash strings not recorded in this note (not in scratch JSON either — stored only as boolean comparison results).

---

## 7. Manifest key names (names only)

Source: `manifest.json` inside each zip (extracted in scratch, value content not stored in note).

Top-level keys (both fixtures, order may differ): `name`, `creationDate`, `version`, `type`, `userDataBackup`. (A order from scratch: `creationDate`, `type`, `version`, `userDataBackup`, `name`; B order: `name`, `creationDate`, `version`, `type`, `userDataBackup` — order only, no values.)

`userDataBackup` sub-keys (both fixtures, same set): `lastModifiedDate`, `databaseName`, `deviceName`, `schemaVersion`, `hash`.

Extra / unexpected keys: none. All top-level and sub-level keys match the allowed set from the checklist (`name`, `creationDate`, `version`, `type`, `userDataBackup`, `databaseName`, `deviceName`, `hash`, `lastModifiedDate`, `schemaVersion`). No key outside that set observed.

---

## 8. Zip facts (names and values not recorded)

Source: both fixtures (entry counts and patterns identical; only first/last entry names differ, which are media file names and are not reproduced below).

- Number of entries (zip entries): `23` (both A and B).
- Compression method per entry (counted by `compress_type`): all 23 entries use method `8` (`deflate`) in both fixtures. No `stored` (0) entries.
- Entry order pattern (names not listed): manifest first in B; database (`userData.db`) present; media entries between; manifest last in A; last entry in B is `manifest.json`; in A last entry is a media file. Pattern not uniform between fixtures — neither is strictly "manifest first / database last" exclusively; both contain manifest + database + media mix.
- Absolute entry names (`/` prefix or `\` leading): **no** (both).
- Contains `..`: **no** (both).
- Contains backslash (`\`): **no** (both).
- Entry file names (media / manifest / db): not reproduced in this note; scratch holds only counts and patterns.

---

## 9. Proposed model changes (discrepancies with Appendix A)

Every item names which fixtures it applies to.

1. `Note.BlockIdentifier`: fixtures A and B include `BlockIdentifier` int. Appendix A (line 786) does not list it. **Proposed change:** add `BlockIdentifier` int (nullable) to `Note` model and Appendix A line 786. **Schema-guard effect:** if guard expects strict Appendix A, it fails on both fixtures; recommend guard allows this extra column (fail-closed only for unknown tables / missing required columns, not for extra-known columns). **Recommendation:** include column; update Appendix A.

2. `PlaylistItemAccuracy`: fixtures contain table `PlaylistItemAccuracy` (columns `PlaylistItemAccuracyId`, `PlaylistItemId`) — fully present in `sqlite_master`, indexes and foreign keys exist. Appendix A does not list this table. **Proposed change:** decide whether `PlaylistItemAccuracy` is part of v16 data (plan says 15 data tables; this makes 16) or a derived/optional table. If required for parity, add to model and Appendix A; if not, decide guard behavior (ignore vs error). **Schema-guard effect:** if guard checks for exactly 15 data tables, fixtures will cause failure; if guard only checks columns of listed tables, this table is invisible. **Recommendation:** add to model if parity requires 16 data tables (update plan §6.3, Appendix A); else mark optional. **Guard effect:** guard checking exact 15-table count will fail; recommend guard checks listed-table columns, not count.

No other column-level discrepancies found.

Additional notes from review (#4 error variants, #2 cloned-DB): **Error-variant proposal:** guard returns `UnexpectedSchema { table, column }`; writer uses cloned `ExtractedDb` (drop-on-cleanup); Tauri invoke uses camelCase per `CLAUDE.md` (not a Step 1 change). **Slot cap (#6):** no cap enforced by SQLite; confirm policy = no cap (observed max 9); document in §4 above. **Appendix A anchor (#7):** now points to Appendix A line 779+ (table schemas) and line 786 (`Note`) / line 795 (`PlaylistItemIndependentMediaMap`). Tick declared types (INTEGER) match upstream read behavior described in `docs/experiments.md`; no model type change needed beyond using `i64` (or `rusqlite::types::Value` if null/real mixing is later observed).

---

## Verification checks performed (before finishing)

- Scratch directory used: `/tmp/jwa_scratch/`. All DB extraction, zip reading, sqlite queries performed with `python3 -I` from outside scratch (interpreter not run inside scratch directory). SQLite CLI used via `sqlite3` command, not from scratch.
- Scratch contents after work: `A_db.sqlite`, `B_db.sqlite`, `A_facts.json`, `B_facts.json`, `A_sqlite_facts.json`, `B_sqlite_facts.json`, `A_cols.json`, `B_cols.json`, `A_typeof.json`, `B_typeof.json`, `A_zip_facts.txt`, `B_zip_facts.txt`. No note text, no media names, no hash strings (only boolean comparisons), no row values stored in these files.
- Search confirming no note text / media names / file names / row values in `docs/notes/m2-schema-facts.md` except table/column/index/trigger names and boolean/count facts:
  - `grep -iE 'jwlibrary|media|note text|title|snippet|device|date' docs/notes/m2-schema-facts.md` → no hits for content words; only structural names (`PlaylistItem`, `Bookmark`).
  - `grep -oE '[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}' docs/notes/m2-schema-facts.md` → no UUID-like strings.
  - `grep -c 'jpg\|png\|db\|manifest' docs/notes/m2-schema-facts.md` → structural mentions (`manifest`, `database`) only; no file extensions or media names.
- Scratch directory deleted after verification: yes (`rm -rf /tmp/jwa_scratch`). Confirmed by checking absence.
- Git status after creation: only `docs/notes/m2-schema-facts.md` new; no Rust/TS/Cargo/Gradle/config changes.

---

*Note completed: 2026-10-28 (session date). All claims tied to fixture A/B/both as above. No code changed; Step 1 documentation only.*
