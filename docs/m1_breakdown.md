# M1: Device Spike — Step Breakdown

> **Goal:** Prove the risky Android plumbing before building the full app, and record what is actually true so M2–M4 build on facts rather than assumptions.

Steps are numbered in **execution order**. Do them one at a time, each in a fresh session on its own branch (for example `m1/step-2-pick-cache`), and verify each acceptance checklist before merging.

## Questions this milestone must answer

| ID | Question | Answered in |
|----|----------|-------------|
| **E2** | Can the app read a file chosen in the system picker (a `content://` URI on Android) and get it into the app cache? | Step 2 |
| **E3** | Can the app write a file to a user-chosen location through the save dialog, and is it readable afterwards? | Step 3 |
| **E4** | Does `rusqlite` (`bundled` + `backup`) **run** on Android arm64? (It already *compiles*: M0 Step 2 built it for the phone. M1 proves it opens and queries a real database on-device.) | Step 5 |
| **E8** | Can all file I/O stay in Rust, so no file bytes cross the JS bridge (NFR-4)? The plugin source suggests yes, through `Fs::open`. | Steps 2–3 |
| **E9** | How long does copying a large backup with media take, and does memory stay flat? | Step 2 |

## Ground rules

- **Two kinds of code.** Steps 1–3 are *spike* code: its job is to answer questions, and it may be thrown away. Mark it with `// SPIKE` and keep it in clearly named places (`src/spike/`). Steps 4–5 are *production* code in `jwl-core` and are written test-first. `/prototype` suits Steps 1–3; `/tdd` suits Step 4.
- **Source of truth for plugin behaviour:** `docs/notes/tauri-android-research.md`. It separates what the plugin source confirms from what is still unverified. Treat the unverified items as hypotheses until the phone settles them. When the note and the **installed crate source** disagree, the installed source wins; update the note.
- **Working design (from the research).** Pick in JS (a URI string comes back). Pass the string to a Rust command, convert it with `s.parse::<FilePath>()`, open it through `app.fs().open(...)`, and stream with `std::io::copy`. Use `async` commands (with `spawn_blocking` for the copy). Don't call `blocking_pick_file()` from a sync command.
- **No file bytes through JavaScript.** JS passes URI strings and receives small JSON only. Don't use `Fs::read` or the JS `readFile()` for backups: they read whole files into memory. If a step seems to need the opposite, stop and record it as a finding.
- **Fixtures first needed here.** Real backups first go into `fixtures/` in **Step 4** (laptop tests). Before copying, confirm `git check-ignore -v fixtures/a.jwlibrary` matches. On the phone, put the backups in Downloads; they are not in the repo.

---

## Step 1: Add the plugins and minimal capabilities

Add the `dialog` and `fs` plugins (`npm run tauri add dialog` / `npm run tauri add fs`, or the equivalent edits), register them in `lib.rs`, and grant only the permissions the spike needs.

- Start from `dialog:default`. Add `fs` permissions only if a step proves they are needed. The design does file I/O in Rust, so JS-side `fs` permissions and the `@tauri-apps/plugin-fs` npm package may be unnecessary. Don't pre-grant broad scopes.
- Leave the `$schema` line in `capabilities/default.json` alone. It only helps the editor validate the file and does not affect Android builds.
- Don't add storage permissions to the Android manifest. The plugin docs list `READ_EXTERNAL_STORAGE` / `WRITE_EXTERNAL_STORAGE`, but files chosen through the system picker shouldn't need them. Add one only if a step proves it is required, and record that.
- **After the crates are added, read the installed plugin source** (`~/.cargo/registry/src/*/tauri-plugin-fs-*/src/`, especially the Android module, and `tauri-plugin-dialog-*/src/`). Fill in the resolved versions and the real `Fs::open` signature and return type in the research note. Check that Steps 2–3 below still match what the source shows.

**Files touched/created:**
| Action | Path |
|--------|------|
| Edit | `src-tauri/Cargo.toml` — `tauri-plugin-dialog`, `tauri-plugin-fs` |
| Edit | `src-tauri/src/lib.rs` — register both plugins |
| Edit | `src-tauri/capabilities/default.json` — minimal permissions |
| Edit | `package.json` — `@tauri-apps/plugin-dialog` (add `plugin-fs` only if JS actually uses it) |
| Edit | `docs/notes/tauri-android-research.md` — fill in resolved versions and the real `Fs::open` signature |

**Acceptance checklist:**

- [ ] `cargo check --workspace`, `cargo clippy --workspace -- -D warnings`, `npx tsc --noEmit` pass
- [ ] App builds and launches on the phone (**verify this yourself**)
- [ ] No new entries in the Android manifest's permissions
- [ ] Research note has the resolved crate versions and the `Fs::open` signature filled in
- [ ] Any difference between the note and the installed source is written down, with the note corrected

---

## Step 2: Pick a file and copy it into the cache, in Rust (E2, E8, E9)

Implement a `cache_input` flow where **Rust** streams the picked file into the app cache directory.

- **JS side:** call the dialog plugin's `open()` with no MIME or extension filter (Android often reports `.jwlibrary` as `application/octet-stream` or `application/zip`). It returns the URI as a string.
- **Rust side:** an `async` command `cache_input(uri: String)` that parses the string into a `FilePath` (`uri.parse::<FilePath>()`), opens it with `app.fs().open(file_path, <read options>)`, and copies with `std::io::copy` into a new file in the app cache directory, inside `spawn_blocking`. Use a unique cache file name (don't trust or reuse the picked name).
- Return `{ cachePath, sizeBytes, elapsedMs }`, plus a display name only if one can be obtained. If the original file name isn't available from a content URI, record that as a finding; the UI can fall back to the manifest `name` later.
- **If `Fs::open` can't read the URI on the phone:** record the exact error. Try only a **small** file through the JS fs plugin to prove the URI is readable at all. The production fallback would then be a small Kotlin plugin using `ContentResolver`. Don't ship a JS byte-copy.
- Use a throwaway "Pick file" button under `src/spike/` that shows the result.

**Files touched/created:**
| Action | Path |
|--------|------|
| Edit | `src-tauri/src/lib.rs` — `cache_input` command (marked `// SPIKE`) |
| Create | `src/spike/spikeApi.ts` — thin wrapper: dialog `open()` then `invoke("cache_input", ...)` |
| Edit | `src/App.tsx` — temporary "Pick file" button and result display |

**Acceptance checklist (on the phone, **verify these yourself**):**

- [ ] Fixture A is picked from the file browser and appears in the cache with the same size as the original, and the same SHA-256 (the spike may log the hash)
- [ ] The fixture with media (the largest one) copies; elapsed time and size are shown; the app stays responsive and doesn't run out of memory
- [ ] Cancelling the picker leaves the app in a sane state (no crash, no error toast)
- [ ] Picking a non-backup file (for example a photo) still copies, since validation comes later
- [ ] No file bytes passed through JS (confirm by reading the code path)
- [ ] Findings recorded: what string the picker returned, whether `parse::<FilePath>()` gave a `Url`, whether a display name is available, how long the big copy took, and whether any capability or manifest permission was needed

---

## Step 3: Save a file to a user-chosen location (E3)

Prove the write path. The user taps "Save", picks a destination in the system save dialog, and Rust copies a cached file to it. For the spike the file to save is the cached input copy.

- **JS side:** call the dialog plugin's `save()` with a default name ending in `.jwlibrary`. It returns the destination as a string (expected to be a `content://` URI on Android).
- **Rust side:** an `async` command `save_output(temp_path: String, destination: String)` that parses `destination` into a `FilePath`, opens it with `app.fs().open(...)` using write options (start with `write` + `truncate`, which maps to Android mode `"wt"`, and no `create`, since the save dialog normally creates the file itself; add `create` only if the open fails), and streams the cached file into it with `std::io::copy` inside `spawn_blocking`. Do **not** use `std::fs::copy` on the destination.
- If opening the save URI for writing fails, record the exact error and the options tried. Fallbacks, in order: different `OpenOptions` flags; a small Kotlin plugin that writes through `ContentResolver`.
- Record whether Android keeps the `.jwlibrary` extension and what MIME type the file ends up with.
- Verify the result: the saved file's size matches the original, it shows up in a file manager, and (after Step 5) re-picking and inspecting it works. If you can read it back from Rust, compare SHA-256 with the source.

**Files touched/created:**
| Action | Path |
|--------|------|
| Edit | `src-tauri/src/lib.rs` — `save_output` command (marked `// SPIKE`) |
| Edit | `src/spike/spikeApi.ts` — `saveOutput()` wrapper: dialog `save()` then `invoke("save_output", ...)` |
| Edit | `src/App.tsx` — temporary "Save" button |

**Acceptance checklist (on the phone, **verify these yourself**):**

- [ ] A cached copy is saved to Downloads (or another chosen folder) and is the same size as the original
- [ ] The saved file opens or appears correctly in a file manager, with the `.jwlibrary` extension intact
- [ ] Cancelling the save dialog doesn't crash or leave a half-written file
- [ ] Saving over an existing name behaves sensibly (note whether Android renames or overwrites)
- [ ] Findings recorded: what the dialog returned, which `OpenOptions` worked, any extension/MIME surprises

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

Create the `inspect_backup` Tauri command: an `async` command that takes the cache path, calls `jwl_core::inspect_backup(path, cache_dir)` inside `spawn_blocking`, and returns the summary or the serialized error. Replace the spike's log output with a simple result view: file name, device name, creation date, schema version, and a table of row counts. Show errors with their `kind` and message.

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
- Update `docs/notes/tauri-android-research.md`: move each item from "unverified" to "confirmed on device" or "disproved", with the evidence.
- Update the plan where findings change it: sections 9.5 (Android file access), 12 (Android specifics), 16.1 (experiment results).
- Add to `CLAUDE.md` any commands or quirks learned (for example how to run the phone build quickly).
- Decide the fate of the spike code: either delete it, or keep only what M4 will reuse (`cache_input`, `save_output`) after rewriting it cleanly with proper errors and cache cleanup.
- **Go/no-go:** if E2 or E3 failed in a way you can't fix with the plugins, the fallback is a small Tauri mobile plugin in Kotlin using the Storage Access Framework. Decide now whether to build that before M2, since the core crate (M2–M3) doesn't depend on the answer.

**Files touched/created:**
| Action | Path |
|--------|------|
| Create | `docs/experiments.md` |
| Edit | `docs/notes/tauri-android-research.md` — mark each item confirmed/disproved on device |
| Edit | `docs/implementation-plan.md` — sections 9.5, 12, 16.1 |
| Edit | `CLAUDE.md` — learned commands/quirks |
| Edit/Delete | spike code — per the decision above |

**Acceptance checklist:**

- [ ] Each of E2, E3, E4, E8, E9 has a recorded answer, not "seems to work"
- [ ] The research note and the plan reflect what the phone showed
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
- `docs/experiments.md` exists, the research note and plan are updated, and the go/no-go decision is made.
