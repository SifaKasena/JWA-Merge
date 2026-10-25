# M1: Device Spike — Step Breakdown

> **Goal:** Prove the risky Android plumbing before building the full app, and record what is actually true so M2–M4 build on facts rather than assumptions.

Steps are numbered in **execution order**. Do them one at a time, each in a fresh session on its own branch (for example `m1/step-2-pick-cache`), and verify each acceptance checklist before merging.

## Questions this milestone must answer

| ID | Question | Answered in |
|----|----------|-------------|
| **E2** | Can the app read a file chosen in the system picker (a `content://` URI on Android) and get it into the app cache? | Step 2 |
| **E3** | Can the app write a file to a user-chosen location through the save dialog, and is it readable afterwards? | Step 3 |
| **E4** | Does `rusqlite` (`bundled` + `backup`) **run** on Android arm64? (It already *compiles*: M0 Step 2 built it for the phone. M1 proves it opens and queries a real database on-device.) | Step 5 |
| **E8** (new) | Can all file I/O stay in Rust, so no file bytes cross the JS bridge (NFR-4)? | Steps 2–3 |
| **E9** (new) | How long does copying a large backup with media take, and does memory stay flat? | Step 2 |

## Ground rules

- **Two kinds of code.** Steps 1–3 are *spike* code: its job is to answer questions, and it may be thrown away. Mark it with `// SPIKE` (Rust) or `// SPIKE` (TS) and keep it in clearly named places (`src/spike/`). Steps 4–5 are *production* code in `jwl-core` and are written test-first. `/prototype` suits Steps 1–3; `/tdd` suits Step 4.
- **Don't trust remembered Tauri behaviour.** The Android behaviour of the dialog and fs plugins (content URIs, save dialog, permissions) is **unverified**. Before Step 1, have the agent run `/research` against the current Tauri 2 plugin docs and source, and save a cited note. Treat its findings as hypotheses until the phone confirms them.
- **No file bytes through JavaScript.** JS passes URIs and receives small JSON only. If a step seems to need the opposite, stop and record it as a finding.
- **Fixtures first needed here.** Real backups first go into `fixtures/` in **Step 4** (laptop tests). Before copying, confirm `git check-ignore -v fixtures/a.jwlibrary` matches. On the phone, put the backups in Downloads; they are not in the repo.

---

## Step 1: Add the plugins and minimal capabilities

Add the `dialog` and `fs` plugins (`npm run tauri add dialog` / `npm run tauri add fs`, or the equivalent edits), register them in `lib.rs`, and grant only the permissions the spike needs.

- Start from `dialog:default`. Add `fs` permissions only if a step proves they are needed. If file copying happens in Rust (Steps 2–3), the JS-side `fs` permissions may be unnecessary, so don't pre-grant broad scopes.
- Leave the `$schema` line in `capabilities/default.json` alone. It only helps the editor validate the file and does not affect Android builds.
- Don't add `INTERNET`-style or storage permissions to the Android manifest. The system picker and save dialog should not need them.

**Files touched/created:**
| Action | Path |
|--------|------|
| Edit | `src-tauri/Cargo.toml` — `tauri-plugin-dialog`, `tauri-plugin-fs` |
| Edit | `src-tauri/src/lib.rs` — register both plugins |
| Edit | `src-tauri/capabilities/default.json` — minimal permissions |
| Edit | `package.json` — `@tauri-apps/plugin-dialog` (and `plugin-fs` only if used from JS) |
| Create | `docs/notes/tauri-android-research.md` — cited `/research` output |

**Acceptance checklist:**

- [ ] `cargo check --workspace`, `cargo clippy --workspace -- -D warnings`, `npx tsc --noEmit` pass
- [ ] App builds and launches on the phone (**verify this yourself**)
- [ ] No new entries in the Android manifest's permissions
- [ ] Research note exists and lists each unverified assumption it relies on

---

## Step 2: Pick a file and copy it into the cache, in Rust (E2, E8, E9)

Implement a `cache_input` flow where **Rust** takes the picked file and streams it into the app cache directory. Prefer picking via the dialog plugin's Rust API (or pass the picked URI string from JS to Rust), then open the source through the fs plugin's Rust API, which is expected to understand Android content URIs (confirm in the Step 1 research note), and copy in chunks to a file in the app cache.

- Don't restrict the picker by MIME type or extension. Android often reports `.jwlibrary` as `application/octet-stream` or `application/zip`.
- Return `{ cachePath, sizeBytes, elapsedMs }`, and a display name if one can be obtained. If the original file name isn't available from a content URI, record that as a finding. The UI can fall back to the manifest `name` later.
- Fallback if the fs plugin can't read content URIs from Rust: record that, and try copying through JS for a **small** file only to prove the URI is readable; the production answer would then be a small Kotlin plugin using `ContentResolver`. Don't ship a JS byte-copy.
- Use a throwaway "Pick file" button under `src/spike/` that shows the result.

**Files touched/created:**
| Action | Path |
|--------|------|
| Edit | `src-tauri/src/lib.rs` — `cache_input` command (marked `// SPIKE`) |
| Create | `src/spike/spikeApi.ts` — thin `invoke` wrapper |
| Edit | `src/App.tsx` — temporary "Pick file" button and result display |

**Acceptance checklist (on the phone, **verify these yourself**):**

- [ ] Fixture A is picked from the file browser and appears in the cache with the same size as the original
- [ ] Fixture with media (the largest one) copies; elapsed time and size are shown; the app stays responsive and doesn't run out of memory
- [ ] Cancelling the picker leaves the app in a sane state (no crash, no error toast)
- [ ] Picking a non-backup file (for example a photo) still copies, since validation comes later
- [ ] No file bytes passed through JS (confirm by reading the code path)
- [ ] Findings recorded: does the picker return a URI or path, is a display name available, how long did the big copy take

---

## Step 3: Save a file to a user-chosen location (E3)

Prove the write path. The user taps "Save", picks a destination in the system save dialog, and Rust copies a cached file to it. For the spike the file to save is the cached input copy.

- **Don't assume the destination is a normal file path.** On Android the save dialog most likely returns a `content://` URI, and `std::fs::copy` cannot write to one. The `save_output` command should accept whatever the dialog returns (URI string or `FilePath`) and write through the fs plugin's URI-aware API from Rust. Confirm in the research note.
- Suggest a default file name ending in `.jwlibrary`. Record whether Android keeps the extension, and what MIME type the file ends up with.
- Verify the result: the saved file's size matches the original, it shows up in a file manager, and (after Step 5) re-picking and inspecting it works. If you can read it back from Rust, compare SHA-256 with the source.

**Files touched/created:**
| Action | Path |
|--------|------|
| Edit | `src-tauri/src/lib.rs` — `save_output` command (marked `// SPIKE`) |
| Edit | `src/spike/spikeApi.ts` — `saveOutput()` wrapper using the save dialog |
| Edit | `src/App.tsx` — temporary "Save" button |

**Acceptance checklist (on the phone, **verify these yourself**):**

- [ ] A cached copy is saved to Downloads (or another chosen folder) and is the same size as the original
- [ ] The saved file opens or appears correctly in a file manager, with the `.jwlibrary` extension intact
- [ ] Cancelling the save dialog doesn't crash or leave a half-written file
- [ ] Saving over an existing name behaves sensibly (note whether Android renames or overwrites)
- [ ] Findings recorded: what the dialog returned, how writing was done, any extension/MIME surprises

---

## Step 4: Implement `inspect_backup` in `jwl-core` (test-first)

Real production code, on the laptop, with `cargo test`. Build it in thin slices, red-green each one (`/tdd`).

**API:** `inspect_backup(path: &Path, work_dir: &Path) -> Result<BackupSummary, JwlError>`.

- `work_dir` is supplied by the caller (the Tauri layer passes the app cache dir). `jwl-core` must not guess Android paths. SQLite needs a real file, so extract the database entry into a temp file inside `work_dir` (add the `tempfile` crate) and delete it on every exit path, including errors.
- `BackupSummary` follows plan section 10.2: device name, creation date, schema version, `hasMedia`, and per-table counts in a `BTreeMap` (stable order). The shell adds the display file name.
- `JwlError` serializes as `{ kind, message }` (plan 10.4) and never contains note content.

**Slices, in order:**

1. **Synthetic fixture builder** (test helper): create a tiny valid `.jwlibrary` in a temp dir (manifest + SQLite DB with the 15 tables and a few rows) so tests don't depend on private data, and so error cases can be crafted. This is what makes the tests below possible; real fixtures can't produce a bad manifest.
2. **Manifest parse + validate:** manifest version must be `1`, schema version `16`; required fields non-empty (`name`, `creationDate`, `userDataBackup.databaseName`, `deviceName`, `hash`, `lastModifiedDate`). Unknown fields survive a parse then serialize round trip (`#[serde(flatten)]`).
3. **Zip handling:** not a zip → `NotAZip`; missing `manifest.json` or database entry → `MissingEntry`; entry lookup is case-insensitive.
4. **Count tables:** iterate a fixed constant list of the 15 table names (never a user-supplied name); a missing table is an error, not a silent zero.
5. **Real fixture test:** runs against `fixtures/` and **skips cleanly** if the directory is empty. Assert the per-table counts match what `sqlite3` reports on the same file on your laptop.

**Files touched/created:**
| Action | Path |
|--------|------|
| Edit | `crates/jwl-core/Cargo.toml` — add `tempfile` |
| Edit | `crates/jwl-core/src/error.rs` — `JwlError` with `NotAZip`, `MissingEntry`, `InvalidManifest`, `UnsupportedManifestVersion`, `UnsupportedSchemaVersion`, `Io`, `Sqlite`, `Zip`, plus `Serialize` |
| Edit | `crates/jwl-core/src/manifest.rs` — `Manifest`, `UserDataBackup`, validation |
| Edit | `crates/jwl-core/src/db_io.rs` — `count_all_tables` over the constant list |
| Edit | `crates/jwl-core/src/backup.rs` — `inspect_backup` |
| Edit | `crates/jwl-core/src/report.rs` — `BackupSummary` |
| Edit | `crates/jwl-core/src/lib.rs` — re-exports |
| Create | `crates/jwl-core/tests/common/mod.rs` — synthetic fixture builder |
| Create | `crates/jwl-core/tests/inspect_test.rs` — synthetic + real-fixture tests |

**Acceptance checklist:**

- [ ] `cargo test -p jwl-core`, `cargo clippy --workspace -- -D warnings`, `cargo fmt --check` pass
- [ ] Every error variant has a test that triggers it (including a schema-17 and a manifest-version-2 manifest)
- [ ] The temp database is removed after both success and failure (test it)
- [ ] The real-fixture test skips without failing when `fixtures/` has no backups
- [ ] Counts for fixture A match `sqlite3` output on your laptop
- [ ] No `unwrap()`/`expect()` on external input; no note content in errors or logs

---

## Step 5: Wire `inspect_backup` into the app and run it on the phone (E4)

Create the `inspect_backup` Tauri command: it takes the cache path, calls `jwl_core::inspect_backup(path, cache_dir)` on a blocking thread (`tauri::async_runtime::spawn_blocking`), and returns the summary or the serialized error. Replace the spike's log output with a simple result view: file name, device name, creation date, schema version, and a table of row counts. Show errors with their `kind` and message.

This step runs `rusqlite` on the device for the first time (E4).

**Files touched/created:**
| Action | Path |
|--------|------|
| Edit | `src-tauri/src/lib.rs` — `inspect_backup` command, registered in `invoke_handler` |
| Edit | `src/spike/spikeApi.ts` — `inspectBackup(cachePath)` and TS types for `BackupSummary` / error |
| Edit | `src/App.tsx` — after pick, call inspect and render the result or the error |

**Acceptance checklist (on the phone, **verify these yourself**):**

- [ ] Fixture A: the summary appears and its row counts **equal** the `sqlite3` counts from your laptop
- [ ] Fixture B: same
- [ ] A non-backup file (a photo) shows `NotAZip` rather than crashing
- [ ] The UI stays responsive while inspecting the biggest fixture
- [ ] Re-picking the file saved in Step 3 gives the same summary as the original
- [ ] Errors show `kind` and a readable message and never any note text

---

## Step 6: Record results and decide

Write down what was learned, update the plan where reality differs, and make a go/no-go call.

- Create `docs/experiments.md` with one entry per experiment (E2, E3, E4, E8, E9): question, method, result, date, phone model and Android version, and the consequence for the design.
- Update the plan where findings change it: sections 9.5 (Android file access), 12 (Android specifics), 16.1 (experiment results), plus the spike's per-step open questions.
- Add to `CLAUDE.md` any commands or quirks learned (for example how to run the phone build quickly).
- Decide the fate of the spike code: either delete it, or keep only what M4 will reuse (`cache_input`, `save_output`) after rewriting it cleanly with proper errors and cache cleanup.
- **Go/no-go:** if E2 or E3 failed in a way you can't fix with the plugins, the fallback is a small Tauri mobile plugin in Kotlin using the Storage Access Framework. Decide now whether to build that before M2, since the core crate (M2–M3) doesn't depend on the answer.

**Files touched/created:**
| Action | Path |
|--------|------|
| Create | `docs/experiments.md` |
| Edit | `docs/implementation-plan.md` — sections 9.5, 12, 16.1 |
| Edit | `CLAUDE.md` — learned commands/quirks |
| Edit/Delete | spike code — per the decision above |

**Acceptance checklist:**

- [ ] Each of E2, E3, E4, E8, E9 has a recorded answer, not "seems to work"
- [ ] The plan reflects what the phone showed
- [ ] The go/no-go decision is written down, with the fallback named if needed
- [ ] Spike code is either removed or clearly marked for replacement in M4

---

## Exit Criteria

After all six steps:

- Fixture A is picked from the file browser, copied to cache by Rust, and its **summary is displayed on the phone** with row counts matching `sqlite3` on the laptop.
- A file is saved to a user-chosen location through the save dialog and **remains readable**.
- `rusqlite` with `bundled` + `backup` **runs** on Android arm64 (E4), proven by Step 5.
- No file bytes pass through JavaScript (E8), and the large-file copy time is recorded (E9).
- `cargo test -p jwl-core` passes, including error-path tests built from synthetic fixtures.
- `docs/experiments.md` exists, the plan is updated, and the go/no-go decision is made.
