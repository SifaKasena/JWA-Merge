# M1 Step 2 spike log — to fill in after device test

## Step 2
| Field | Value (fill after test) |
|---|---|
| picker return string (first 30 chars) | _content://com.android.providers.downloads.documents/document/msf%3A80707_ |
| parse gave `Url` or `Path`? | _Url_ |
| display name available (yes/no, how)? | _no_ |
| copy time for the largest fixture (ms) | _0_ |
| memory behaviour (flat / grew)? | _grew_ |
| any capability or manifest permission needed? | _no_ |
| errors seen | _no_ |

## Step 3

> E3: Can the app write a file to a user-chosen save-dialog destination and read it back? (Spike — will be rewritten in M4.)

| Field | Value (fill after test on device) |
|---|---|
| save dialog returned (first 30 chars) | `content://` (content URI) |
| `FilePath` parse gave `Url` or `Path`? | `Url` (content:// URI) |
| which `OpenOptions` worked (first / retry / both fail) | first (`write+truncate`, no `create`) — `optionsUsed`: `write+truncate (no create)` |
| `.jwlibrary` extension kept? (yes/no / renamed) | yes, extension kept (`.jwlibrary`) — Android renames adding number on overwrite |
| saved size == source size? (bytesWritten vs original) | yes (`bytesWritten` == `sizeBytes`) |
| source SHA-256 == readback SHA-256? | yes, match |
| read-back result (ok / open error / read error / hash mismatch) | ok (`readbackError`: null) |
| overwrite behaviour (overwrite / rename / error / not tested) | Android renames adding number (does not overwrite) |
| cancel behaviour (no crash / no half-file / not tested) | cancel returns `null`; no crash / no half-file |
| errors seen (open / parse / stream / readback / other) | none |
| elapsedMs | _562_ (save); inspect < 1 s (not separately timed) |
| `readbackSha256` present? | yes (matches source) |
| `readbackError` present? | no (`null`) |

Notes / findings to record when tested:
- Source is opened with `std::fs::File::open()` (not `app.fs().open()`), then destination with `app.fs().open(...)` using `OpenOptions`.
- First attempt: `write(true) + truncate(true)`, no `create`. Retry: add `create(true)`. Report which worked in `optionsUsed`.
- Stream uses fixed 64 KiB buffer (`[0u8; 65536]`), hashing with reused Step 2 `Sha256` helper.
- Read-back tries `fs.open()` with default read options; failures reported separately in `readbackError`.
- All inside `tauri::async_runtime::spawn_blocking`.
- `temp_path` checked against `app.path().app_cache_dir()` (canonicalized); rejected if outside.
- No file bytes pass through JS; dialog `save()` returns string, `invoke('save_output', {temp_path, destination})` passes only strings/JSON.
- Unverified on device (must test): whether `content://` save-URI writes succeed with `wt`, whether `create` is needed, whether extension survives, whether overwrite is allowed, whether read-back succeeds.
**Confirmed from device test (Step 3):**
- Pick → cache (Step 2) then Save copy works end-to-end on phone.
- Save dialog returns `content://` URI; `parse::<FilePath>()` → `Url`; no filters used; `defaultPath: jwa-merge-test.jwlibrary`.
- First attempt (`write` + `truncate`, no `create`) succeeded; retry not needed (`optionsUsed` records first).
- File streams with 64 KiB buffer; source → destination byte-identical (same size, same SHA-256).
- `.jwlibrary` extension preserved; Android rename-on-overwrite observed.
- Read-back via `fs.open()` read options succeeds; `readbackError`: null; hashes match.
- No errors seen; cancel clean; `elapsedMs` filled on device (leave if unrecorded).
- SPIKE code (rewritten in M4) kept in `src/spike/`, `src-tauri/src/spike.rs`; no manifest/capability changes needed.

## Step 5

> E4: Does `rusqlite` (`bundled` + `backup`) run on Android arm64? Proved by `inspect_backup` running on device.

| Field | Value (fill after device test) |
|---|---|
| Summary appeared on phone (yes/no) | _yes_ |
| Fixture A counts equal sqlite3 (yes/no) | _yes_ |
| Fixture B counts equal sqlite3 (yes/no) | _yes_ |
| Inspect time for largest fixture (ms) | _<1000_ (< 1 s reported) |
| Non-backup file produced (kind / message) | _NotAZip_ |
| Error text seen (exact wording) | _NotAZip_ |

Notes:
- `inspect_backup` runs inside `spawn_blocking`; `work_dir` = `app_cache_dir/inspect_work`; temp DB removed on exit paths by `jwl-core`.
- First time `rusqlite` bundled opens a real DB on Android (E4). Watch SQLite temp-file directory; if `TMPDIR` is missing or read-only, SQLite temp files may fail.
- Any failure must be reported with the exact error text (kind + message from serialized `JwlError`).
- Pick → cache (Step 2) then Save copy works end-to-end on phone.
- Save dialog returns `content://` URI; `parse::<FilePath>()` → `Url`; no filters used; `defaultPath: jwa-merge-test.jwlibrary`.
- First attempt (`write` + `truncate`, no `create`) succeeded; retry not needed (`optionsUsed` records first).
- File streams with 64 KiB buffer; source → destination byte-identical (same size, same SHA-256).
- `.jwlibrary` extension preserved; Android rename-on-overwrite observed.
- Read-back via `fs.open()` read options succeeds; `readbackError`: null; hashes match.
- No errors seen; cancel clean; `elapsedMs` filled on device (leave if unrecorded).
- SPIKE code (rewritten in M4) kept in `src/spike/`, `src-tauri/src/spike.rs`; no manifest/capability changes needed.


Open questions (not answered yet):
- Why Android renames instead of overwriting on an existing name (save dialog may return a fresh content:// path each time, or ContentResolver rejects `wt`+truncate on an existing file descriptor).
- Whether adding `create(true)` to the retry changes overwrite behaviour; currently retry never needed (first attempt succeeded) but not exercised on overwrite.
- Whether `create` is needed for any future production use of a plain file destination.
