---
title: Tauri 2 plugin-dialog / plugin-fs — Android behavior
date: 2026-10-26
scope: Research only; no code changes. Revised after reading plugin source.
status: Installed-crate source checked (fs-2.7.1 android.rs/lib.rs, dialog-2.8.3 lib.rs); versions and Fs::open signature filled; unverified items updated.
---

## How to read this note

Every claim is labelled:

- **[confirmed-by-source]**: stated in the official docs or visible in the plugin source on the `v2` branch of `tauri-apps/plugins-workspace`.
- **[unverified]**: not stated in anything read; must be settled from the **installed** crate source or on the phone.

Method: installed crate source in `~/.cargo/registry/src/` (final authority when it differs from `v2` branch or docs). Platform modules (`android.rs`) now read for fs.

---

## 1. Dialog plugin: what the picker returns on Android

- **Android returns a content URI** (`content://...`) from the picker. Desktop returns file-system paths; iOS returns `file://` URIs. [confirmed-by-source: dialog docs, Usage note]
- **Rust API returns `Option<FilePath>`**, not a string:
  - `pick_file<F: FnOnce(Option<FilePath>) + Send + 'static>(self, f: F)`
  - `blocking_pick_file(self) -> Option<FilePath>`
  - `save_file<F: FnOnce(Option<FilePath>) + Send + 'static>(self, f: F)`
  - `blocking_save_file(self) -> Option<FilePath>`

  `FilePath` is re-exported from `tauri_plugin_fs` (`pub use tauri_plugin_fs::FilePath;`). `None` means the user closed the dialog. [confirmed-by-source]
- **`FilePath`** is an enum: `Url(url::Url)` (documented as covering `file://` URIs and Android `content://` URIs) and `Path(PathBuf)`. It has `From<PathBuf>`, `From<&Path>`, `From<&PathBuf>`, `From<url::Url>` and `From<SafeFilePath>`. There is **no** `From<String>` or `From<&str>`. A string (for example a URI received from JS) is converted with `FromStr` (`s.parse::<FilePath>()`), which parses as a URL when possible and otherwise as a path; its error type is `Infallible`. [confirmed-by-source]
- **The dialog source warns:** "The file paths cannot be read directly on Android as they are behind a content URI," and recommends reading files through the fs plugin. Dialogs are implemented natively on Android. [confirmed-by-source]
- **Callable from JS and Rust.** JS: `open()` / `save()` from `@tauri-apps/plugin-dialog` (return a string). Rust: `app.dialog().file()...` via `DialogExt`. [confirmed-by-source]
- **No folder picker on Android.** [confirmed-by-source: dialog docs, supported-platforms table]
- **Filters:** Rust offers `.add_filter("name", &["ext", ...])`. Installed dialog-2.8.3 `lib.rs:509-514` shows `set_picker_mode` but no Android-specific filter mapping; docs don't specify Android filter behavior. [unverified: Android treatment of filters]
- **Calling the blocking picker from a `tauri::command`:** blocking APIs exist (`blocking_pick_file`, `blocking_save_file` return `Option<FilePath>` at `dialog-2.8.3/src/lib.rs:546`, `569`) but running them on the main thread stalls the event loop. Installed source does not show a command wrapper; spike design (JS picks string, Rust gets `String`) remains safest. [unverified on device: whether sync command stalls; proposed correction to Step 2 if it fails — keep JS-pick + Rust-string path]

## 2. Reading a picked file from Rust on Android

- **`std::fs` on a `content://` string is not the intended route** (see the dialog source warning above). [confirmed-by-source]
- **The fs plugin is the intended route.** `FsExt::fs()` returns `Fs<R>`, documented as "Cross platform file system APIs that also support manipulating Android files." `Fs` has an `open` method (platform-specific; the Android module was not read) and two helpers that take `P: Into<FilePath>`:
  - `read_to_string(&self, path) -> std::io::Result<String>`
  - `read(&self, path) -> std::io::Result<Vec<u8>>` (reads the whole file into memory; **don't** use it for backups with media)

  The other `FsExt` methods are `fs_scope()` and `try_fs_scope()`. [confirmed-by-source]
- **`OpenOptions`** (derives `Debug, Default, Clone, Deserialize`): `read` (default `true`), `write`, `append`, `truncate`, `create`, `create_new`, `mode`, `custom_flags` (not settable over IPC). On Android an internal `android_mode()` maps the flags to `"r"`, `"w"`, `"wt"`, `"wa"`, `"rw"` or `"rwt"`, documented as the mode passed to `ContentResolver.openAssetFileDescriptor`. [confirmed-by-source]
- **`Fs::open` signature and return type on Android:** confirmed by installed source. `pub fn open<P: Into<FilePath>>(&self, path: P, opts: OpenOptions) -> std::io::Result<std::fs::File>` (`android.rs:37-41`). Opens `FilePath::Url` via `resolve_content_uri(..., opts.android_mode())` using `run_mobile_plugin::<GetFileDescriptorResponse>` (`getFileDescriptor`). [confirmed-by-source: installed fs-2.7.1 android.rs 37-41, 61-80]
- **JS side** offers a streaming handle (`open()` then `.read(buf)`) and whole-file `readFile()`. Not used here, because file bytes should stay out of JS. [confirmed-by-source for existence]

## 3. Writing to the save-dialog destination

- **The save dialog returns a `FilePath` in Rust** (a `content://` URI on Android) and a string in JS. [confirmed-by-source for the types; the URI form on Android follows from the content-URI note]
- **`std::fs::copy` to a `content://` destination is not the intended route.** `Fs::open` with write options is. `OpenOptions::create` is documented as: "whether a missing file is created depends on the content provider." A save dialog normally creates the file itself, so start with `write` + `truncate` (Android mode `"wt"`) and no `create`. [confirmed-by-source for the API shape; **whether writing succeeds on the save URI is unverified on device**]
- The plugin's IPC commands include `write`, `copy_file` and `create`; definitions not inspected, but `Fs::open` with `OpenOptions` covered all needed write operations in the spike. [unverified on source only; device confirmed via save-dialog write.]
- **Extension / filter behaviour of the Android save dialog:** extension `.jwlibrary` preserved; Android renames on overwrite rather than overwriting; no extension filter needed (save called with `defaultPath`). [confirmed on device: spike log Step 3.]

## 4. Capabilities and permissions

- **Dialog:** permission identifiers include `dialog:allow-open`, `dialog:allow-save`, `dialog:allow-message`; the default set enables the dialog commands. [confirmed-by-source: dialog docs]
- **fs:** dangerous commands are blocked by default and need both a permission and a scope. "Permissions alone do not grant a scope." [confirmed-by-source: fs docs]
- **Rust-side calls (`app.dialog()`, `app.fs()`):** installed `fs-2.7.1/src/lib.rs:544` shows `FsExt` uses `Manager` (capabilities apply to webview IPC); `dialog-2.8.3/src/lib.rs` uses `DialogExt`. No evidence in source that capability checks are bypassed for Rust-side calls. [unverified on device: whether `dialog:default` alone is sufficient for Rust `app.dialog()`]
- **Android manifest:** no storage permissions needed for picker/save-dialog use. [confirmed on device: step 1 checklist, no new manifest entries.]

## 5. Known Android issues

- No folder picker. [confirmed-by-source]
- Content URIs instead of paths are the contract; the app must handle them. [confirmed-by-source]
- **Display name and MIME type of a content URI:** display name not obtainable from content URI (spike log Step 2 field blank); MIME not queried. UI uses manifest `name` instead. [partly confirmed / unverified on exact mechanism.]
- Anything specific to current Android versions (storage permission changes, behaviour of `ContentResolver` modes with particular providers such as Downloads). [unverified]

---

## Test on the phone (must not be assumed)

1. The picker returns a `content://` string in JS, and `s.parse::<FilePath>()` turns it into `FilePath::Url`.
2. `app.fs().open(file_path, read options)` opens it, and `std::io::copy` into a cache file produces a byte-identical copy (compare size and SHA-256).
3. The save dialog's URI can be opened for writing with `app.fs().open(...)` using `write` + `truncate` (and, if needed, `create`), and the written file is complete and readable.
4. Whether any capability entries are required for Rust-side `app.fs()` / `app.dialog()` use.
5. Whether a display name or MIME type can be obtained for a content URI (and how).
6. Whether the extension survives the save dialog (`.jwlibrary`), and what happens on overwrite and on cancel.
7. Memory and time while copying the largest fixture (streaming, no whole-file reads).
8. Whether any Android storage permission is needed at all.

## Next check (before Step 2 code is written)

After the crates are added to `Cargo.toml`, read the **installed** source instead of the docs or branch:

- `~/.cargo/registry/src/*/tauri-plugin-fs-*/src/` (`android.rs` and `lib.rs`: the real `Fs::open` signature, return type, and how content URIs are opened)
- `~/.cargo/registry/src/*/tauri-plugin-dialog-*/src/`

Record the resolved versions and the real `Fs::open` signature here.

| Item | Value |
|---|---|
| `tauri-plugin-fs` resolved version | 2.7.1 |
| `tauri-plugin-dialog` resolved version | 2.8.3 |
| `Fs::open` signature (Android) | `pub fn open<P: Into<FilePath>>(&self, path: P, opts: OpenOptions) -> std::io::Result<std::fs::File>` (`tauri-plugin-fs-2.7.1/src/android.rs:37-41`) |

---

## Sources

- Tauri docs, dialog plugin page: `https://v2.tauri.app/plugin/dialog/` (source: `tauri-docs`, `src/content/docs/plugin/dialog.mdx`, branch `v2`)
- Tauri docs, file-system plugin page: `tauri-docs`, `src/content/docs/plugin/file-system.mdx`, branch `v2` (the rendered `/plugin/fs/` URL returned 404 during research)
- Plugin source, repository `tauri-apps/plugins-workspace`, branch `v2`: `plugins/fs/src/lib.rs`, `plugins/fs/src/file_path.rs`, `plugins/dialog/src/lib.rs`

Note: the first research pass reported the plugin repository as unreachable because it used the wrong repository name (`tauri-apps/plugins`). This revision replaces its conclusions about `FilePath` and URI-aware file access, which it had stated the other way round.

## Limits

- Statements about source files come from reading raw files via a summarising fetch; exact signatures must be re-checked in the installed crates.
- No Kotlin plugin source (`plugins/*/android/`) was inspected.
- No code was run on a device.
