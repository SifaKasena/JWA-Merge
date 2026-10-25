# M2: Read/Write Parity — Step Breakdown

> **Goal:** Build the complete data model, the full database reader and writer, and prove they work by round-tripping a real backup unchanged. The identity output must restore in JW Library. This milestone answers experiments **E1** (hash semantics), **E6** (bookmark slot constraints), and **E7** (tick column types).

---

## Step 1: Define all row structs and the `Database` container

Before writing model code, run experiments **E6** and **E7** against a real fixture database: extract `userData.db` from fixture A and inspect the schema (`.schema Bookmark` for slot constraints, `.schema PlaylistItemIndependentMediaMap` / `PlaylistItemLocationMap` / `PlaylistItemMarker` for tick column types). Record findings — these determine whether tick columns use `i64` or `f64` and whether a slot cap is needed. Then define one Rust struct per table in `model.rs`, matching the Appendix A columns exactly: `Location`, `Note`, `Tag`, `TagMap`, `BlockRange`, `Bookmark`, `UserMark`, `InputField`, `IndependentMedia`, `PlaylistItem`, and the five playlist sub-tables. Use `Option<T>` for nullable columns, `i64` for integer IDs, and the type decided by E7 for tick fields. Define the `Database` struct in `database.rs`: a `Vec<T>` per table plus `HashMap` indexes (by ID, by GUID, by value key, etc. as listed in section 9.4). Add a `rebuild_indexes()` method and per-table insert helpers that keep indexes in sync. Write unit tests that construct small `Database` instances in memory and verify index lookups.

**Files touched/created:**
| Action | Path |
|--------|------|
| Edit   | `crates/jwl-core/src/model.rs` — all 16 row structs (derives: `Debug`, `Clone`, `Serialize`, `Deserialize`) |
| Edit   | `crates/jwl-core/src/database.rs` — `Database` struct with `Vec<T>` fields, `HashMap` indexes, `rebuild_indexes()`, insert helpers |
| Edit   | `crates/jwl-core/src/lib.rs` — ensure `model` and `database` modules are public |
| Notes  | Record E6 result (slot uniqueness constraint) and E7 result (tick types) in a decisions file or code comments |

---

## Step 2: Build the full database reader

Expand `db_io.rs` beyond the row-counting from M1 into a complete reader that loads every table into the in-memory `Database` struct. Write one `read_<table>(conn) -> Vec<T>` function per table, using explicit `SELECT` column lists (no `SELECT *`) in the same column order as Appendix A. Wrap them in a `read_database(conn) -> Database` function that calls each reader and then `rebuild_indexes()`. Also read the `LastModified` single-row table. Handle nullable columns carefully — the fixture DB is the source of truth for what can actually be NULL. Write an integration test that loads fixture A's database, asserts expected row counts per table (cross-check against the `inspect_backup` output from M1), and spot-checks a few known rows.

**Files touched/created:**
| Action | Path |
|--------|------|
| Edit   | `crates/jwl-core/src/db_io.rs` — `read_<table>()` for all 15 data tables + `LastModified`; `read_database()` orchestrator |
| Edit   | `crates/jwl-core/src/database.rs` — may add a `last_modified: String` field to `Database` |
| Create | `crates/jwl-core/tests/read_test.rs` — integration test loading fixture A, asserting counts and sample rows |

---

## Step 3: Build the database writer (clone-schema + populate)

Implement the write path from section 8.1 steps 2–5. First, write a `clone_schema(source_db_path, output_db_path)` function that uses `rusqlite`'s **online backup API** to copy the source database (preserving the exact schema, indexes, triggers, and constraints from the fixture), then runs `DELETE FROM` on every data table and sets `LastModified` to now. Then write a `populate_database(conn, database: &Database)` function that inserts rows from the in-memory `Database` into the output DB, one transaction per table, in the order specified by section 8.1 step 4, using explicit `INSERT INTO ... (col1, col2, ...) VALUES (?, ?, ...)` with column lists. After populating, run `PRAGMA integrity_check` and `PRAGMA foreign_key_check` (safety requirement S-3). Write a test that clones fixture A's schema, populates it with the rows read in step 2, runs the PRAGMA checks, and diffs the result against the original (all rows should match).

**Files touched/created:**
| Action | Path |
|--------|------|
| Edit   | `crates/jwl-core/src/db_io.rs` — `clone_schema()`, `populate_database()`, `run_integrity_checks()` |
| Create | `crates/jwl-core/tests/write_test.rs` — clone + populate + PRAGMA checks + diff against original |

---

## Step 4: Implement the output zip writer

Build the function that assembles the final `.jwlibrary` zip from a completed database and source archives. This covers section 8.1 steps 6–8 and section 8.2. Implement: (1) `compute_hash(db_path) -> String` — SHA-256 of the database file, streamed, lowercase hex (section 8.3); (2) `build_output_manifest(base_manifest, hash) -> Manifest` — clone the base manifest, set `name`, `creationDate`, `deviceName`, `databaseName`, `hash` per section 7.6; (3) `write_backup(output_path, manifest, db_path, source_archives) -> Result<()>` — create a zip containing `manifest.json`, media entries streamed from source archives (with path-traversal rejection and deduplication), `default_thumbnail.png` if present, and the database as `userData.db`. Write a test that produces a complete `.jwlibrary` from fixture A's data and verifies the zip contains the expected entries.

**Files touched/created:**
| Action | Path |
|--------|------|
| Edit   | `crates/jwl-core/src/backup.rs` — `compute_hash()`, `build_output_manifest()`, `write_backup()`, media-copy logic with path safety checks |
| Edit   | `crates/jwl-core/src/manifest.rs` — ensure `Manifest` has a `clone_for_output()` or builder method |
| Edit   | `crates/jwl-core/src/error.rs` — add `PathTraversal` variant if not already present |
| Create | `crates/jwl-core/tests/write_backup_test.rs` — produce a `.jwlibrary` from fixture A, verify zip contents |

---

## Step 5: Identity round-trip test and experiment E1

Tie everything together into a full identity pipeline: load fixture A → read all tables → clone schema → populate → compute hash → build manifest → write zip. Compare the output to the input: (a) extract both databases, dump every table sorted by primary key, and diff — all rows must match; (b) compare media entries by name and SHA-256; (c) compare manifests field-by-field (only `creationDate`, `hash`, and `LastModified` should differ). Then run **experiment E1** on the phone: produce two copies of the identity output — one hashed from the **final** (newly written) database, one hashed from the **reference** (source) database — restore each into JW Library and record which one(s) are accepted. This decides question Q-1 / decision D-1. Also verify the identity output restores correctly by running through the on-device checklist items that apply (notes present, highlights present, playlists work). Record all experiment results.

**Files touched/created:**
| Action | Path |
|--------|------|
| Create | `crates/jwl-core/tests/identity_roundtrip_test.rs` — full pipeline: load → read → write → diff tables, media, manifest |
| Edit   | `crates/jwl-core/src/backup.rs` — may need a top-level `identity_roundtrip(input_path, output_path)` orchestrator for convenience |
| Notes  | Record E1 result (hash source decision D-1) in a decisions file or code comments |

---

## Exit Criteria

After all five steps:
- Loading fixture A and writing it back produces an output where **every row in every table matches** the input (excluding `LastModified` timestamp).
- The identity output **restores in JW Library** on the phone with no errors — notes, highlights, bookmarks, tags, playlists, and media are all intact.
- `PRAGMA integrity_check` and `PRAGMA foreign_key_check` pass on the output database.
- Experiment **E1** is answered and decision **D-1** (hash source) is recorded.
- Experiments **E6** (slot constraints) and **E7** (tick types) are answered and reflected in the model types.
- `cargo test` in `crates/jwl-core` passes all new tests (read, write, round-trip).
