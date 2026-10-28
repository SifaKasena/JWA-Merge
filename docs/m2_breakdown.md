# M2: Read/Write Parity — Step Breakdown

> **Goal:** Read a backup into typed Rust models and write it back out **unchanged**, so that the output is row-for-row identical to the input and JW Library restores it. This proves the read and write paths (and the manifest-hash question) before any merge logic exists. No `Clean`, no merge in this milestone.

Steps are numbered in **execution order**. Do them one at a time, each in a fresh session on its own branch (for example `m2/step-3-reader`), and verify each acceptance checklist before merging.

## Questions this milestone must answer

| ID | Question | Answered in |
|----|----------|-------------|
| **E1** | Does JW Library verify the manifest `hash`? Which database should it be computed from (Q-1)? | Steps 7–8 |
| **E6** | Does the `Bookmark` table enforce uniqueness on `(PublicationLocationId, Slot)`, and is there a slot cap (Q-5)? | Step 1 |
| **E7** | What are the declared and actual SQLite types of the tick columns? | Step 1 |
| **E10** (new) | Does an identity round trip preserve every row, column and storage class (no silent data loss)? Do real v16 backups have columns the upstream model doesn't list? | Steps 1, 3, 4, 6 |
| **E11** (new) | In the original backups, does the manifest `hash` equal the SHA-256 of the database entry? | Step 1 |
| **E12** (new) | Does JW Library restore a backup written by the Rust code, with the data intact (R1)? | Step 8 |

(E2, E3, E4, E8 were answered in M1. E5, the time and memory of a full run on the phone, gets a first data point in Step 7.)

## Ground rules

- **Parity first.** Port upstream behaviour (`DataAccessLayer.cs`, `WriteNewBackup`) faithfully, then improve only deliberately. Where this milestone deliberately does something the upstream code doesn't, it is marked **[added]**.
- **Never build the output database from scratch.** Always clone the reference (base) backup's database with SQLite's online backup API, then clear and repopulate it. That preserves the schema, indexes, triggers and header values (`user_version`, `application_id`, page size, encoding) that JW Library may depend on.
- **Fail closed on schema drift [added].** The model lists explicit columns. If a table in a real backup has a column the model doesn't know, or lacks one it expects, stop with an error instead of silently dropping data on write. Step 1 finds out whether the real fixtures trigger this.
- **No data loss in the types.** Rows read with their SQLite storage class (integer, real, text, null) must write back identically. Invalid UTF-8 text is an error, never lossy-converted.
- **Be explicit about foreign keys.** The bundled SQLite in `rusqlite` may enable foreign-key enforcement by default. Set `PRAGMA foreign_keys` deliberately, record the choice, and finish with `PRAGMA foreign_key_check`.
- **Privacy.** `fixtures/` holds your real backups. Never print, log, paste or commit row data, note text, device names or media file names. Counts, booleans and `PASS`/`FAIL` are fine. Scratch copies live outside the repo and are deleted afterwards.
- **Test-first.** Steps 2–6 are production code in `jwl-core`: write each test before the code (`/tdd`), one thin slice at a time, and run it against both synthetic fixtures and (skipping cleanly if absent) the real ones. Step 7 is spike code, marked `// SPIKE`.
- **Streaming.** Media is streamed between zip archives; no whole-file reads.
- **Tauri conventions** (from `CLAUDE.md`): `invoke` argument keys are camelCase; data structs use serde camelCase.
- **Restoring replaces JW Library's data.** Step 8's restore tests change the app's data on whichever device you use. Read that step's safety notes before running them.

---

## Step 1: Schema facts and pre-flight (documentation only)

No code and no dependency changes. Establish the facts the models depend on, from your real fixtures A and B, looking at **schema and metadata only**.

- Read `docs/experiments.md` and `docs/notes/m1-spike-log.md`. If the M1 optional schema item (E6/E7) was already done, reuse and verify it. List anything from M1 still blank (for example copy time or `inspect` counts) as open items for me; don't fill them in.
- For each of the 15 data tables plus `LastModified`: column names, declared types, nullability, primary key and defaults (`PRAGMA table_info`). **Compare with Appendix A in both directions** (columns missing from the doc, and columns the doc lists that don't exist).
- Unique indexes and constraints (`PRAGMA index_list` / `index_info`), foreign keys (`PRAGMA foreign_key_list`), triggers, views, virtual tables, and any other objects in `sqlite_master` (names and types only). Header values: `user_version`, `application_id`, `journal_mode`, `page_size`, `encoding`.
- **E6:** is there a unique constraint on `Bookmark (PublicationLocationId, Slot)`? What are the max and distinct slot values per publication (counts only)?
- **E7:** declared type of each tick column, plus `typeof()` distribution per column (type name and count, no values).
- **E11:** for A and B, is the manifest `userDataBackup.hash` equal to the SHA-256 of the database entry's bytes? Print only yes/no.
- Manifest key names (names only, no values) at the top level and under `userDataBackup`, to see whether real manifests carry fields the model doesn't list.
- Zip facts: number of entries, compression method per entry (counts per method), entry order pattern (for example "manifest first, database last"). **Don't record entry names.**
- Output: `docs/notes/m2-schema-facts.md`, with every claim tied to the fixture it came from and a "Proposed model changes" section for any discrepancy with Appendix A.

**Files touched/created:**
| Action | Path |
|--------|------|
| Create | `docs/notes/m2-schema-facts.md` |

**Acceptance checklist:**

- [ ] The note covers every item above for both A and B, or says why one couldn't be checked
- [ ] Every difference from Appendix A is listed with a proposed change
- [ ] E6, E7 and E11 each have an explicit answer
- [ ] The note contains no row values, note text, device names or file names
- [ ] No code, Cargo or config files changed; scratch files deleted
- [ ] You have read it and decided on any model changes before Step 2

---

## Step 2: Row models and the `Database` container (test-first)

Real production code in `jwl-core`. Build the typed models and the in-memory container.

- `model.rs`: one struct per table (15 data tables plus `LastModified`) with explicit columns, `Option<T>` for nullable columns, `i64` for ids, and tick types as decided in Step 1 (use `rusqlite::types::Value` for a column that can hold either integer or real). Apply any model changes you approved from Step 1.
- A small trait, for example `TableRow`, carrying the table name, the explicit column list, `from_row(&Row)` and a way to produce the column values for an `INSERT`. Reading, writing and the schema guard (Step 3) all use the same column list, so it is the single source of truth.
- Two constants: the table list in **read** order and the table list in **write** order (plan 8.1 step 4).
- `database.rs`: `Database` holding one `Vec` per table plus `last_modified`. Lookup indexes are M3's job; don't add them now. Include a `counts()` helper matching M1's `BackupSummary` counts.

**Files touched/created:**
| Action | Path |
|--------|------|
| Edit | `crates/jwl-core/src/model.rs` |
| Edit | `crates/jwl-core/src/database.rs` |
| Edit | `crates/jwl-core/src/lib.rs` — re-exports |
| Create | `crates/jwl-core/tests/model_test.rs` |

**Acceptance checklist:**

- [ ] `cargo test -p jwl-core`, `cargo clippy --workspace -- -D warnings`, `cargo fmt --check` pass
- [ ] The column list of every struct matches the approved Step 1 facts (a test asserts this)
- [ ] For each table, a row written into an in-memory SQLite table and read back is equal (a per-table round-trip test, including `NULL` and non-ASCII text)
- [ ] The read and write table lists each contain exactly the 15 tables, with no duplicates (tested)
- [ ] No logic beyond models and the container; no reflection

---

## Step 3: Schema guard and database reader (test-first)

Real production code. Add `read_database` and `load_backup`.

- **Extraction helper:** refactor the temp-database extraction from M1's `inspect_backup` into a shared guard type (for example `ExtractedDb`) that deletes the file on drop. `inspect_backup` keeps working and its tests still pass.
- **Schema guard [added]:** for each table, compare `PRAGMA table_info` names with the model's column list. A missing or extra column returns `UnexpectedSchema { table, detail }` (the detail names the column, never data).
- **`read_database(conn)`:** explicit-column `SELECT` per table, preserving storage classes; invalid UTF-8 or an unexpected value type is an error. Open read-only.
- **`load_backup(path, work_dir) -> LoadedBackup`:** validates per M1 (manifest version 1, schema 16, required fields), extracts the database, runs the guard, reads the `Database`, and keeps the extraction guard alive so the writer (Step 5) can use it as the schema reference. Dropping `LoadedBackup` removes the temp file.

**Files touched/created:**
| Action | Path |
|--------|------|
| Edit | `crates/jwl-core/src/error.rs` — add `UnexpectedSchema`, plus any needed data-type error |
| Edit | `crates/jwl-core/src/db_io.rs` — schema guard, `read_database` |
| Edit | `crates/jwl-core/src/backup.rs` — `ExtractedDb`, `load_backup`, `inspect_backup` refactor |
| Edit | `crates/jwl-core/tests/common/mod.rs` — extend the synthetic builder with all 15 tables, full columns, mixed value types |
| Create | `crates/jwl-core/tests/reader_test.rs` |

**Acceptance checklist:**

- [ ] All tests pass, including M1's existing `inspect` tests
- [ ] Tests for: an extra column, a missing column, invalid UTF-8 text, an unexpected value type, and `work_dir` empty after success and after failure
- [ ] Real fixtures A and B load; per-table counts equal `inspect_backup`'s counts and the Step 1 facts (numbers only printed)
- [ ] If a real fixture trips the schema guard, **stop and report**; do not loosen the guard to get a green test
- [ ] No `unwrap()`/`expect()` on external input; no row data in errors or logs

---

## Step 4: Database writer (test-first)

Real production code: plan 8.1 steps 2–5.

`write_database(reference_db: &Path, db: &Database, out: &Path) -> Result<…>`:

1. Refuse to overwrite an existing `out`. Clone `reference_db` into `out` with the **online backup API**.
2. Set `PRAGMA foreign_keys` explicitly (record the choice and why).
3. Delete all rows from the 15 data tables in a dependency-safe order, children first (mirror upstream's `ClearData`: `BlockRange`, `Bookmark`, `InputField`, `TagMap`, `Note`, `Tag`, `UserMark`, `PlaylistItemLocationMap`, `Location`, the two marker maps, `PlaylistItemMarker`, `PlaylistItemIndependentMediaMap`, `PlaylistItem`, `IndependentMedia`). If Step 1 found triggers, handle them as the facts require.
4. Set `LastModified` to now (`strftime('%Y-%m-%dT%H:%M:%SZ','now')`), then `VACUUM`.
5. Populate the tables with explicit column lists, **one transaction per table**, using prepared statements, in the plan's write order.
6. Run `PRAGMA integrity_check` (must be `ok`) and `PRAGMA foreign_key_check` (must be empty); otherwise return `ValidationFailed` naming the check.
7. Close the connection and leave a **single self-contained file**: no `-wal` or `-journal` file left over, so a later hash sees the final bytes.

**Files touched/created:**
| Action | Path |
|--------|------|
| Edit | `crates/jwl-core/src/db_io.rs` — `write_database` |
| Edit | `crates/jwl-core/src/error.rs` — `ValidationFailed(String)` if not present |
| Create | `crates/jwl-core/tests/writer_test.rs` |

**Acceptance checklist:**

- [ ] Synthetic: read, write, then compare every table as a sorted multiset of raw `Value` rows (storage class included): equal
- [ ] The output's `sqlite_master` (names, types, SQL) and header pragmas (`user_version`, `application_id`, page size, encoding) equal the reference's
- [ ] A `Database` that breaks a foreign key is rejected by `ValidationFailed` and leaves no output file
- [ ] An existing output path is refused; no `-wal`/`-journal` file remains
- [ ] Real fixtures A and B: read then write then raw-compare gives equal tables for all 15 tables (`LastModified` excluded, asserted to be a well-formed timestamp)
- [ ] Clippy, fmt, no `unwrap()` on external input; no row data printed

---

## Step 5: Archive writer, manifest and hash options (test-first)

Real production code: plan 7.6, 8.1 steps 6–8, 8.2, 8.3.

```
pub enum ManifestHash { Final, Reference, Fixed(String) }   // Final is the default
pub struct WriteOptions { pub manifest_hash: ManifestHash }
write_backup(base: &LoadedBackup, db: &Database, sources: &[&Path],
             out: &Path, work_dir: &Path, opts: &WriteOptions) -> Result<WriteReport>
```

- Build the output database in `work_dir` with Step 4. **Hash:** `Final` is the SHA-256 of the output database file; `Reference` is the SHA-256 of the base's extracted database (what upstream does); `Fixed(s)` is a literal (for the E1 control in Step 8). Compute by streaming; lowercase hex.
- **Manifest:** clone the base, then set `name`, `creationDate` (now, ISO 8601 with offset, seconds), `userDataBackup.deviceName`, `databaseName = "userData.db"` and `hash` per plan 7.6 and decision D-4 (keep upstream's `"JWLMerge"` for parity). Everything else, including `lastModifiedDate`, `type`, `version` and unknown fields, is copied from the base. Serialize camelCase.
- **Zip:** entries in this order: `manifest.json`, media, then `userData.db`; Deflate compression. Media is found by `IndependentMedia.FilePath` in the source archives (in order), streamed with `io::copy` (or `ZipWriter::raw_copy_file` if it fits; check the crate docs), de-duplicated. Also copy `default_thumbnail.png` from the first source that has it. **Reject entry names that are absolute, contain `..`, or use a backslash/drive prefix** with a new error (for example `UnsafeEntryName`). A media row with no matching file in any source becomes a **warning** in `WriteReport`, not an error.
- Write to `out` via a temporary name in the same directory and rename on success, so a failure never leaves a partial output file.
- `WriteReport`: warnings, media copied count, database SHA-256, output size. Counts and hashes only.

**Files touched/created:**
| Action | Path |
|--------|------|
| Edit | `crates/jwl-core/src/backup.rs` — `write_backup`, hash helper |
| Edit | `crates/jwl-core/src/manifest.rs` — build the updated manifest |
| Edit | `crates/jwl-core/src/report.rs` — `WriteReport` |
| Edit | `crates/jwl-core/src/error.rs` — `UnsafeEntryName` |
| Create | `crates/jwl-core/tests/archive_test.rs` |

**Acceptance checklist:**

- [ ] The three hash options produce manifest hashes equal to an independently computed SHA-256 (or the literal)
- [ ] Unknown manifest fields survive; `databaseName` is `userData.db`; `lastModifiedDate` unchanged
- [ ] Media: present, missing (warning), duplicated across two sources (copied once), and a `../x` name (rejected) are all tested
- [ ] A failing write leaves no partial output file and no temp files in `work_dir`
- [ ] The output opens with `inspect_backup` and `load_backup` and gives the same counts as the input
- [ ] No whole-file reads of media (confirm in review)

---

## Step 6: Identity round trip and comparison tool (laptop)

The milestone's core evidence, on the laptop.

- `identity_roundtrip(input, work_dir, out, opts)`: `load_backup`, then `write_backup` with the same database, **no `Clean`**.
- A comparison helper, plus a small command-line example `crates/jwl-core/examples/compare_backups.rs` (`cargo run --example compare_backups -- A B`) that checks: (1) all 15 tables equal as sorted multisets of raw `Value` rows; (2) `sqlite_master` and header pragmas equal; (3) media entries referenced by `IndependentMedia` present in both with equal bytes (compare SHA-256); (4) manifest equal except `name`, `creationDate`, `deviceName` and `hash`, with unknown fields preserved. It prints only `PASS`/`FAIL` per check and counts, never row data or file names. The same code is used by the tests and, in Step 7, on files pulled from the phone.
- Run the identity round trip on fixtures A and B for each hash option, and compare. Record sizes, laptop timings (numbers only), and every difference found in `docs/notes/m2-identity-findings.md`, split into **expected** (the four manifest fields, `LastModified`) and **unexpected**.

**Files touched/created:**
| Action | Path |
|--------|------|
| Edit | `crates/jwl-core/src/backup.rs` — `identity_roundtrip` |
| Create | `crates/jwl-core/examples/compare_backups.rs` |
| Edit | `crates/jwl-core/tests/common/mod.rs` — comparison helper |
| Create | `crates/jwl-core/tests/identity_test.rs` |
| Create | `docs/notes/m2-identity-findings.md` |

**Acceptance checklist:**

- [ ] Fixtures A and B pass every comparison check for all three hash options (tests skip cleanly when `fixtures/` is empty)
- [ ] `Final` manifest hash equals the SHA-256 of the output's database entry
- [ ] Every difference is classified; there are **no unexplained** differences. If there are, stop and investigate before Step 7
- [ ] The comparison tool runs on two arbitrary backups and exits non-zero on a mismatch
- [ ] Nothing printed or written contains row data, note text, device names or media names

---

## Step 7: Wire the identity round trip into the app (spike)

Run the new code on the phone so the outputs can be restored in JW Library. Spike code: marked `// SPIKE`, in `src/spike/` and a spike section of `src-tauri`.

- `identity_roundtrip_cmd(cachePath, hashMode)` (async, `spawn_blocking`), with `hashMode` one of `final`, `reference`, `zeroed` (`Fixed` with 64 zeros). It writes into a cache `out/` directory (clearing old spike outputs first) and returns `{ outputPath, sizeBytes, outputSha256, dbSha256, manifestHash, mediaCopied, warnings, elapsedMs }`. Errors serialize as `{ kind, message }`.
- UI: after picking a backup, three buttons, one per hash mode. Each runs the command and then offers the existing "Save copy" with a distinct default file name (`identity-final.jwlibrary`, `identity-reference.jwlibrary`, `identity-zeroed.jwlibrary`). `invoke` keys are camelCase.
- Create `docs/notes/m2-spike-log.md` with blank fields for you: per variant (time, size, sha256 matches the laptop output yes/no, errors), peak behaviour of the app, plus the Step 8 table (see below).

**Files touched/created:**
| Action | Path |
|--------|------|
| Edit | `src-tauri/src/spike.rs` (or `lib.rs`) — `identity_roundtrip_cmd` |
| Edit | `src/spike/spikeApi.ts`, `src/App.tsx` — three buttons and results |
| Create | `docs/notes/m2-spike-log.md` |

**Acceptance checklist (on the phone, **verify these yourself**):**

- [ ] All three variants are generated for fixture A and for fixture B (the one with media); the app stays responsive, and the elapsed time is shown
- [ ] Each is saved to Downloads; pulled to the laptop (`adb pull`), `compare_backups` passes against the original (`PASS` on all checks) and the `Final` variant's manifest hash matches the SHA-256 of its database
- [ ] The phone-produced database entry has the same table contents as the laptop-produced one
- [ ] No permissions or capabilities were added; no file bytes pass through JS
- [ ] Spike log filled in: times, sizes, any errors (exact wording)

---

## Step 8: JW Library restore tests, record results, decide

**Safety first.** A restore **replaces all JW Library data on the device** (S-4). Use a spare device or emulator if you have one. If you only have your main phone: first export a fresh JW Library backup and copy it off the phone, and finish by restoring that backup.

Manual tests (you run them; the agent only records what you report). Restore in this order, and after each restore open JW Library and check notes, highlights, bookmarks, tags and playlists (plan 13.4) against the fixture A, noting any error message verbatim:

| # | File restored | Purpose |
|---|---|---|
| 0 | the original fixture A | Control: your JW Library version accepts it |
| 1 | `identity-final` | Manifest hash = SHA-256 of the output database |
| 2 | `identity-reference` | Hash = SHA-256 of the original database (upstream behaviour) |
| 3 | `identity-zeroed` | Deliberately wrong hash: shows whether it is checked at all |
| 4 | your own fresh backup from before the tests | Return the device to its starting state |

Reading the results (E1):

| Outcome | Meaning | Decision for D-1 |
|---|---|---|
| #3 accepted | The hash isn't verified | Keep `Final`; no further risk |
| #3 rejected, #1 accepted, #2 accepted | JW Library checks the hash's format only | Keep `Final` |
| #3 rejected, #1 accepted, #2 rejected | JW Library verifies the hash against the database | Keep `Final`; upstream's behaviour may be a latent bug (Q-1) |
| #1 rejected, #2 accepted | JW Library expects the original database's hash | Use `Reference` and note why |
| #1, #2 and #3 all rejected (or #0 rejected) | The problem isn't the hash | Stop; this is R1. Don't proceed to M3 until understood |

Then record and update (agent task, from your log): `docs/experiments.md` entries for E1, E6, E7, E10, E11 and E12 (question, method, result, date, device and Android and JW Library versions, consequence); update `docs/implementation-plan.md` (7.7 Q-1/Q-5, 8.3, 9.4 tick types, 10.4 new error variants, 14 M2 row now that E2/E3 are done, 16.1 and 16.2 D-1, Appendix A corrections, 9.2 layout path); update `CLAUDE.md`; list the spike code inventory and a recommendation for each piece. Write a draft go/no-go for M3 for me to confirm.

**Files touched/created:**
| Action | Path |
|--------|------|
| Edit | `docs/notes/m2-spike-log.md` (you fill in the restore results) |
| Edit | `docs/experiments.md` |
| Edit | `docs/implementation-plan.md` |
| Edit | `CLAUDE.md` |

**Acceptance checklist:**

- [ ] Every restore test has a recorded result, including exact error text if rejected
- [ ] E1 has a decision recorded for D-1, matching the table above
- [ ] Your device is back to its starting state, and the fixtures are untouched (hash before equals hash after)
- [ ] The plan reflects what the tests showed; no result in `docs/` was written without your log as its source

---

## Exit Criteria

After all eight steps:

- Fixtures A and B read into typed models and write back as an identity round trip whose output matches the input **table by table, including storage classes**, with the only differences being the explained manifest fields and `LastModified`.
- The schema guard fails closed on unknown or missing columns, and the real fixtures were checked against it.
- The writer clones the reference schema, validates with `integrity_check` and `foreign_key_check`, leaves a single self-contained database file, and never leaves a partial output.
- The identity output, generated on the phone, passes the comparison tool when pulled to the laptop.
- **JW Library restores the identity output** and the data matches the original (E12).
- The manifest-hash question (E1) is answered and D-1 is decided.
- `docs/experiments.md` and the plan are updated, and the M3 go/no-go is written down.
