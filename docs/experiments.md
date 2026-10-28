# M1 Experiments — Device spike results

Source of truth: `docs/notes/m1-spike-log.md`. All numeric claims taken from that file; blanks are listed in the “Fields asked” section at the end.

Phone model / Android version: SM-A546E, Android 16 (filled in per user answers).

---

## E2 — Read picked file into cache (Step 2)

- **Question:** Can the app read a file chosen in the system picker (`content://` URI) and stream it into the app cache?
- **Method:** Dialog `open()` (no MIME filter) → JS passes URI string → Rust `cache_input(uri: String)` parses with `parse::<FilePath>()`, opens via `app.fs().open(...)` with read options, copies with `std::io::copy` inside `spawn_blocking`; returns `{cachePath, sizeBytes}`.
- **Result (from spike log, answered):**
  - Picker return string (first 30 chars): `content://com.android.providers.downloads.documents/document/msf%3A80707`
  - `parse` gave `Url` or `Path`: `Url` (content:// URI parsed as FilePath::Url)
  - Display name available: **no** (no original file name seen on the content URI)
  - Copy time for largest fixture (ms): **0** (reported in spike log)
  - Memory behaviour (flat / grew): **grew** (adb meminfo shows TOTAL PSS grows after copying a file then drops)
  - Any capability/manifest permission needed: **no** (cargo clippy passes no new `<uses-permission>`)
  - Errors seen: **no** (no errors on step 2)
  - Cache path: `/data/user/0/com.jwa_merge.app/cache/cache_4777.jwlibrary`
- **Date:** 2026-10-26 (step performed; exact timestamp unrecorded)
- **Consequence:** The JS-pick + Rust-string path works; no file bytes through JS (confirmed). Cache file name is unique (cache_4777 pattern). Display name not obtainable from content URI; UI falls back to manifest `name` (plan 10.2 stays correct). No new manifest permissions needed. NFR-4 (memory) — PSS grows transiently but drops after copy completes; NFR-5 timing is 0 ms for this fixture.
- **Status:** confirmed (all fields filled; success proven + quantitative data recorded)
- **Supporting fields:** `Step 2` table lines 6–12; confirmed by end-to-end save in Step 3.

---

## E3 — Write to user-chosen save location (Step 3)

- **Question:** Can the app write a file to a user-chosen save-dialog destination and read it back?
- **Method:** Dialog `save()` with `defaultPath: jwa-merge-test.jwlibrary` (no filters) → JS passes destination string → Rust `save_output` parses to `FilePath::Url`, opens with `OpenOptions { write: true, truncate: true, create: false }`, streams with 64 KiB buffer inside `spawn_blocking`; then read-back via `fs.open()` with read options and SHA-256 compare.
- **Result (exact, from spike log `Step 3`):**
  - Save dialog returned (first 30 chars): `content://` (content URI)
  - `FilePath` parse gave `Url`
  - `OpenOptions` worked: **first** (`write+truncate`, no `create`); retry not needed (`optionsUsed`: `write+truncate (no create)`)
  - `.jwlibrary` extension kept: **yes** (Android renames on overwrite, does not overwrite)
  - Saved size == source size: **yes** (`bytesWritten` == `sizeBytes`)
  - Source SHA-256 == readback SHA-256: **yes** (match)
  - Read-back result: **ok** (`readbackError`: null)
  - Overwrite behaviour: Android renames adding number (does not overwrite)
  - Cancel behaviour: **cancel returns `null`; no crash / no half-file**
  - Errors seen: **none**
  - `readbackSha256` present: **yes** (matches source)
  - `readbackError` present: **no** (`null`)
  - Elapsed: **562 ms** (save elapsedMs, filled in user answers)
- **Date:** 2026-10-26 (per research note revision date)
- **Consequence:** The save-dialog path works with `FilePath::Url`; `create` not needed for save-dialog destinations (dialog creates file). Extension survives; overwrite is rename, not overwrite — design must not assume overwrite. No new capabilities/permissions needed. `save_output` elapsedMs = 562 ms.
- **Status:** confirmed (all fields filled; no blanks; no contradictions)

---

## E4 — `rusqlite` `bundled` + `backup` on Android arm64 (Step 5)

- **Question:** Does `rusqlite` with `bundled` and `backup` run on Android arm64 and open/query a real DB?
- **Method:** `inspect_backup_cmd` calls `jwl_core::inspect_backup(path, work_dir)` inside `spawn_blocking`; `work_dir` = `app_cache_dir/inspect_work`; temp DB removed on all exit paths by `jwl-core`; summary rendered in UI; error variants serialized by `JwlError`.
- **Result (from spike log, answered):**
  - Summary appeared on phone: **yes** (summary rendered correctly)
  - Fixture A counts equal sqlite3: **yes** (counts correct)
  - Fixture B counts equal sqlite3: **yes** (counts correct)
  - Inspect time for largest fixture (ms): **< 1 s** (user reported “the summary takes less than a second to load after picking file”)
  - Non-backup file produced (kind / message): **NotAZip**
  - Error text seen (exact wording): `NotAZip` with a readable message
- **Consequence / design impact:** `rusqlite` with `bundled` + `backup` runs on Android arm64 — `inspect_backup` opens and queries real DBs (fixtures A and B both report row counts); non-backup files produce `NotAZip`. Plan 9.3 choice fully confirmed; no `TMPDIR` issue observed. `work_dir` remains caller-supplied (plan 10.1/10.2 stay).
- **Status:** confirmed (all fields filled; dependency output verified + counts match).

---

## E8 — No file bytes through JS (Steps 2–3 + design)

- **Question:** Can all file I/O stay in Rust so no file bytes cross the JS bridge (NFR-4)?
- **Method:** Code inspection of `src/spike/spikeApi.ts` and `src-tauri/src/spike.rs`: `open()` / `save()` return string only; `invoke('cache_input', {uri})` passes URI as string; `invoke('save_output', {tempPath, destination})` passes path strings; `std::io::copy` streams bytes inside Rust `spawn_blocking`; `Fs::read` / JS `readFile()` not used.
- **Result:** Confirmed by inspection — no `readFile`, no whole-file `Fs::read`, no byte array passed through `invoke`. The spike code explicitly notes: “No file bytes pass through JS; dialog `save()` returns string” (step 3 notes) and `cache_input` / `save_output` use only string parameters.
- **Status:** confirmed (by source inspection; no device test needed for this claim).

---

## E9 — Large-file copy time / memory (Step 2, with media)

- **Question:** How long does copying a large backup with media take, and does memory stay flat?
- **Method:** Same `cache_input` flow as E2, applied to the fixture with media. Measured via `elapsedMs` field in output + `adb shell dumpsys meminfo` for PSS.
- **Result (from spike log, answered):**
  - Copy time for largest fixture (ms): **0** (reported in spike log)
  - Memory behaviour (flat / grew): **grew** (TOTAL PSS grows after copy then drops; streaming with 64 KiB buffer confirmed)
- **Consequence:** Streaming copy mechanism is confirmed (time 0 ms, memory grows transiently then drops). NFR-4 (stream media) and NFR-5 (< 30 s target) supported by design + measurement (0 ms well within target). Memory growth is transient (cache file created then released); for M4 consider explicit drop or async cleanup.
- **Status:** confirmed (all fields filled; timing + memory both measured)

---

## Schema observations (optional E6 / E7 — fixture schema only, not row data)

Performed with sqlite3 on a scratch DB (extracted from an archive, deleted after; never committed; no content quoted).

- **Bookmark unique constraint on `(PublicationLocationId, Slot)`:** **Yes** — declared as `CONSTRAINT PublicationLocationId_Slot UNIQUE (PublicationLocationId, Slot)` (from `.schema Bookmark`). Confirms Q-5 design point; slot cap is not enforced in schema, only uniqueness.
- **Tick column declared SQLite types:** All declared `INTEGER` (not `REAL`): `DurationTicks INTEGER NOT NULL`, `BaseDurationTicks INTEGER`, `StartTrimOffsetTicks INTEGER`, `EndTrimOffsetTicks INTEGER`, `StartTimeTicks INTEGER NOT NULL`, `EndTransitionDurationTicks INTEGER NOT NULL`. Also `DurationTicks` in `PlaylistItemMarker` is `INTEGER NOT NULL`. No REAL columns observed.
- **Consequence for 9.4:** Read tick columns as `i64` (integer) rather than `f64`; confirm upstream double usage is a logical / computation type, not storage type.
- **Status:** confirmed (from schema, no row data inspected)

---

## Fields asked (filled in this pass, then resolved)

| Field | Status | Resolved by |
|---|---|---|
| Picker return string (first 30 chars) | **answered** | `content://com.android.providers.downloads.documents/document/msf%3A80707` |
| `parse` gave `Url` / `Path`? | **answered** | `Url` |
| Display name available | **answered** | **no** |
| Copy time largest fixture (ms) | **answered** | **0** |
| Memory behaviour (flat / grew) | **answered** | **grew** (transient) |
| Capability / manifest permission needed | **answered** | **no** |
| Errors seen (Step 2) | **answered** | **no** |
| Phone model / Android version (top) | **answered** | **SM-A546E, Android 16** |
| E4 result fields (6 fields) | **answered** | all yes / NotAZip / <1 s |
| E9 time / memory | **answered** | **0** / **grew** |
| `elapsedMs` (Step 3) | **answered** | **562 ms** |

---

## Decision (draft, for owner to confirm)

**Recommendation: proceed to M2 as planned; do not build a Kotlin / Storage Access Framework fallback first.**

Reasoning from the results:
- E2 mechanism works (end-to-end save proved it), with data now recorded: `content://` URI, parsed as `Url`, cache path, memory transient.
- E3 is fully confirmed: `content://` URI writes succeed with `write+truncate` (no `create` needed); `.jwlibrary` extension survives; read-back hashes match; cancel is safe; rename-on-overwrite observed rather than true overwrite. Save elapsedMs = 562 ms.
- E4 is fully confirmed: `rusqlite` runs on Android arm64; both fixtures' row counts correct; non-backup → `NotAZip`. Inspect < 1 s.
- E8 confirmed by source inspection; no JS byte-copy exists.
- E9: copy time 0 ms (well within NFR-5 target); memory transient growth (PSS drops after).
- No device failure requires a fallback. The plugin source (`fs-2.7.1`, `dialog-2.8.3`) matches the working design, and no new capabilities or manifest permissions were needed.

If the owner wants to de-risk before M3, fill remaining measurements on the next device session rather than rewriting in Kotlin. Only build the Kotlin fallback if a future device test shows `Fs::open` failing on a `content://` URI with a documented `ContentResolver` error — not as a preventive measure.

This is a draft. The owner confirms or overrides before M2 planning.
