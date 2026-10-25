# M1: Device Spike — Step Breakdown

> **Goal:** Prove the risky Android plumbing before building the full app. This milestone answers experiments **E2** (can we read files from the picker?), **E3** (can we write to a user-chosen location?), and **E4** (does `rusqlite` bundled build and run on Android arm64?).

---

## Step 1: Install Tauri plugins and configure capabilities

Add the `dialog` and `fs` Tauri plugins to the project using `npm run tauri add dialog` and `npm run tauri add fs`. This installs the npm packages (`@tauri-apps/plugin-dialog`, `@tauri-apps/plugin-fs`), adds the Rust crates to `src-tauri/Cargo.toml`, and registers the plugins in `lib.rs`. Then update the capabilities file (`default.json`) to grant the permissions these plugins need — specifically `dialog:default` for file picker/save dialogs and the necessary `fs:` scopes to read/write the app cache directory and content URIs. The current `default.json` references the desktop schema; update `$schema` to the generic schema or remove it, since the app targets Android. Verify the app still compiles and launches on the phone after this change.

**Files touched/created:**
| Action | Path |
|--------|------|
| Edit   | `src-tauri/Cargo.toml` — new deps: `tauri-plugin-dialog`, `tauri-plugin-fs` |
| Edit   | `src-tauri/src/lib.rs` — register `.plugin(tauri_plugin_dialog::init())`, `.plugin(tauri_plugin_fs::init())` |
| Edit   | `src-tauri/capabilities/default.json` — add `dialog:default`, `fs:` permissions/scopes |
| Edit   | `package.json` — new deps: `@tauri-apps/plugin-dialog`, `@tauri-apps/plugin-fs` |

---

## Step 2: File picker and cache-copy flow

Implement the JS-side logic to open the system file picker (via `@tauri-apps/plugin-dialog`'s `open()`) without restricting by MIME type (since Android reports `.jwlibrary` as `application/octet-stream` or `application/zip`), then copy the selected file into the app cache directory so Rust can work with a stable, readable path. On Android, the dialog returns a `content://` URI; the fs plugin or a small Tauri helper command (`cache_input`) should copy from that URI into the cache dir and return the cache path. This step answers **experiment E2**. Write a throwaway test button in the frontend that picks a file and logs the resulting cache path — the UI is disposable, just enough to verify the flow on the phone.

**Files touched/created:**
| Action | Path |
|--------|------|
| Create | `src/api.ts` — typed wrapper: `pickAndCacheBackup()` using dialog + fs plugins |
| Edit   | `src-tauri/src/lib.rs` — optionally add a `cache_input` helper command if the fs plugin can't handle the URI copy alone |
| Edit   | `src/App.tsx` — temporary "Pick file" button that calls `pickAndCacheBackup()` and displays the result |

---

## Step 3: Implement `inspect_backup` in `jwl-core`

This is the core of the spike. In `jwl-core`, implement just enough of the backup-reading pipeline to: open a zip file from a path, find and parse `manifest.json` (deserialize into the `Manifest` struct with unknown-field passthrough), validate manifest version == 1 and schema version == 16, locate the database entry named in the manifest, open it with `rusqlite`, and count rows in each of the 15 data tables. Return a `BackupSummary` struct. Also implement the error types needed for this path (`NotAZip`, `MissingEntry`, `InvalidManifest`, `UnsupportedManifestVersion`, `UnsupportedSchemaVersion`). This step fills in real code in `manifest.rs`, `backup.rs`, `error.rs`, and partially `db_io.rs`. It directly answers **experiment E4** — if `rusqlite` with `bundled` doesn't build for Android arm64, this is where it surfaces. Write unit/integration tests that run against a fixture on the dev machine (`cargo test` in `crates/jwl-core`).

**Files touched/created:**
| Action | Path |
|--------|------|
| Edit   | `crates/jwl-core/src/error.rs` — define `JwlError` enum with the relevant variants |
| Edit   | `crates/jwl-core/src/manifest.rs` — `Manifest`, `UserDataBackup` structs with serde + `#[serde(flatten)]` for unknown fields |
| Edit   | `crates/jwl-core/src/backup.rs` — `inspect_backup(path) -> Result<BackupSummary>`: unzip, validate, count rows |
| Edit   | `crates/jwl-core/src/db_io.rs` — `count_all_tables(conn) -> HashMap<String, usize>`: run `SELECT COUNT(*) FROM <table>` for each table |
| Edit   | `crates/jwl-core/src/report.rs` — `BackupSummary` struct (derives `Serialize`) |
| Edit   | `crates/jwl-core/src/lib.rs` — re-export `inspect_backup`, `BackupSummary`, `JwlError` |
| Create | `crates/jwl-core/tests/inspect_test.rs` — integration test using a fixture file |

---

## Step 4: Wire up `inspect_backup` as a Tauri command with a test UI

Create the `inspect_backup` Tauri command in `src-tauri` that takes a cache path string, calls `jwl_core::inspect_backup()`, and returns the `BackupSummary` as JSON to the frontend. Run it on a blocking thread (`tauri::async_runtime::spawn_blocking`) so it doesn't freeze the UI. On the frontend, add a typed `invoke` wrapper in `api.ts` and update the temporary UI: after picking and caching a file, call `inspect_backup` and display the result — file name, device name, creation date, and a simple table of row counts. This is the **primary exit criterion**: fixture A's summary displayed on the phone.

**Files touched/created:**
| Action | Path |
|--------|------|
| Edit   | `src-tauri/src/lib.rs` — add `inspect_backup` command, register in `invoke_handler` |
| Edit   | `src/api.ts` — add `inspectBackup(cachePath): Promise<BackupSummary>` wrapper + TS types |
| Edit   | `src/App.tsx` — after pick, call inspect, render the summary (name, device, date, counts table) |

---

## Step 5: Save-dialog flow

Implement the save path: the user taps "Save", the app opens a save dialog (via `@tauri-apps/plugin-dialog`'s `save()`), and copies a file from the app cache to the user-chosen destination. For this spike, the "file to save" is just the cached input copy itself (there's no merged output yet) — the point is to prove the write path works on Android. Add a `save_output` Tauri command that takes `tempPath` and `destinationPath` strings and copies the file. This answers **experiment E3**. Verify the saved file is readable (e.g. open it in a file manager, or re-pick it and inspect it again). After this step, add a brief note to the repo (or a comment in the code) recording E2/E3/E4 results.

**Files touched/created:**
| Action | Path |
|--------|------|
| Edit   | `src-tauri/src/lib.rs` — add `save_output` command |
| Edit   | `src/api.ts` — add `saveOutput(tempPath): Promise<void>` wrapper using save dialog + invoke |
| Edit   | `src/App.tsx` — add "Save" button after a successful inspect, calls `saveOutput` |

---

## Exit Criteria

After all five steps:
- Fixture A is picked from the file browser, copied to cache, and its **summary is displayed on the phone** (file name, device name, creation date, per-table row counts).
- A file is successfully saved to a user-chosen location via the save dialog and **remains readable**.
- `rusqlite` with `bundled` + `backup` features **compiles and runs** on Android arm64 (E4 answered).
- `cargo test` in `crates/jwl-core` passes the `inspect_test` on the dev machine.
- Experiments **E2, E3, E4** results are recorded.
