# JWA-Merge

Android app that merges JW Library `.jwlibrary` backups. Tauri 2 + Rust backend + React/TypeScript frontend.
Port of the C# project DavidIQ/JWLMerge (MIT). Personal tool, Android only, fully offline.

## Read first

- `docs/implementation-plan.md`: scope, specs, milestones. The source of truth for behaviour.
- `docs/m0_breakdown.md`: the current milestone's steps.
- `GLOSSARY.md`: use these terms exactly.

## Layout

- `crates/jwl-core/`: pure Rust library. All backup, merge and SQLite logic lives here. **No Tauri dependency.**
- `src-tauri/`: thin Tauri shell (commands, capabilities, plugins). Depends on `jwl-core` by path.
- `src/`: React UI. Passes file paths and receives small JSON. Never moves file bytes through JS.
- `fixtures/`: real backups. **Gitignored. Never commit, print or paste their contents.**

## Commands

- Core tests: `cargo test -p jwl-core`
- Whole workspace check: `cargo check --workspace`
- Lint: `cargo clippy --workspace -- -D warnings` and `cargo fmt --check`
- Frontend types: `npx tsc --noEmit`
- Run on phone: `npm run tauri android dev`

## Rules

1. **Parity first.** Port upstream behaviour faithfully, including the quirks in plan section 7.7. Change behaviour only with a recorded decision and a test that justifies it.
2. **Never modify input backups.** Write output to a new temp file; copy it out only after validation passes.
3. **Fail closed.** Only manifest version 1 and schema version 16 are supported. Anything else is an error.
4. **No personal data in logs or errors.** Log counts, ids and stage names, never note titles or content.
5. **No `unwrap()` or `expect()` on external input** (zips, manifests, SQLite rows). Return a typed error.
6. **Stream media** between zip archives; don't load whole files into memory.
7. **No network use.** Don't add dependencies that need it.
8. Keep core logic testable on a laptop with plain `cargo test`; don't make it depend on Android.
9. Match the plan: one struct per table, explicit column lists (no reflection), `i64` ids, `Option<T>` for nullable columns.

## M1 device-spike commands / quirks (2026-10-26)

- Run on phone: `npm run tauri android dev`; build APK `npm run tauri android build -- --debug --apk --target aarch64`.
- Device check: `adb logcat`; verify cache `adb shell ls /data/data/io.../cache/`; read back saved file `adb shell content query` or file-manager.
- Plugin versions installed: `tauri-plugin-dialog` 2.8.3, `tauri-plugin-fs` 2.7.1 (`Fs::open` `android.rs:37-41`).
- Tauri command convention (from `CLAUDE.md` / project rules, kept): Rust params snake_case; TS `invoke` keys camelCase; data structs `#[serde(rename_all = "camelCase")]`; never `#[tauri::command(rename_all = "snake_case")]`.
- Quirk: `FilePath::parse::<FilePath>()` handles `content://` as `Url`; save-dialog writes work with `write+truncate` (no `create` needed); Android renames on overwrite; no new manifest permissions.
- Spike code (`// SPIKE`) lives in `src/spike/` and `src-tauri/src/spike.rs`; to be rewritten in M4 (see docs/experiments.md inventory).

## Testing

- Write tests first for each merge rule in plan section 7.4, using small in-memory databases.
- Differential tests compare Rust output to the upstream C# output on the same fixtures, table by table.
- Tests that need private fixtures must skip cleanly when `fixtures/` is absent.

## Working agreements

- Commits are small and focused. Don't push without being asked.
- Don't add features outside the current milestone.
- When the plan and the code disagree, stop and say so rather than guessing.
- Unverified Android behaviour (file picker, content URIs, save dialog) must be tested on the device, not assumed.

## Agent skills

### Issue tracker

GitHub Issues (`SifaKasena/JWA-Merge`). See `docs/agents/issue-tracker.md`.

### Triage labels

Five canonical roles (`needs-triage`, `needs-info`, `ready-for-agent`, `ready-for-human`, `wontfix`). See `docs/agents/triage-labels.md`.

### Domain docs

Single-context (`docs/GLOSSARY.md` + `docs/adr/`). See `docs/agents/domain.md`.

## Tauri command conventions

- Rust command parameters are snake_case; the TypeScript `invoke` call must use camelCase keys
  (Tauri's default conversion). Example: Rust `cache_path` / `display_name` →
  `invoke("inspect_backup_cmd", { cachePath, displayName })`. Never use snake_case keys in `invoke`.
- Data structs sent to or from the frontend use `#[serde(rename_all = "camelCase")]`, and the TS
  types mirror those camelCase names. Don't use `#[tauri::command(rename_all = "snake_case")]`.
- When adding or changing a command, update the TS wrapper in the same change, and check that the
  argument keys in `invoke` match the Rust parameter names converted to camelCase.
