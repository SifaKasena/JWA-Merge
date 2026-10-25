# M0: Foundations — Step Breakdown

Steps are numbered in **execution order**. Do them one at a time, each on its own branch (for example `m0/step-1-hygiene`), and verify the acceptance checklist before merging.

---

## Step 1: Gitignore, licensing, and repo hygiene

Do this first, **before** any backup file is copied into the repo (privacy: plan section 13.5 / risk R8).

Add these entries to the root `.gitignore`:

```
/target
*.rs.bk
fixtures/*
!fixtures/.gitkeep
```

The `!fixtures/.gitkeep` exception is required. Ignoring the whole `fixtures/` directory would also ignore the `.gitkeep`, so it could never be committed. `/target` is added here and only here (the workspace in Step 2 puts build output at the repo root).

Create a `LICENSE` file (MIT, matching upstream) and a `NOTICE` (or `THIRD_PARTY_LICENSES`) file that credits the upstream projects (DavidIQ/JWLMerge and AntonyCorbett/JWLMerge) with their copyright lines and the MIT license text, as required by plan section 17. Create `fixtures/.gitkeep` so the path is documented.

**Files touched/created:**
| Action | Path |
|--------|------|
| Edit | `.gitignore` — add `/target`, `*.rs.bk`, `fixtures/*`, `!fixtures/.gitkeep` |
| Create | `LICENSE` |
| Create | `NOTICE` (or `THIRD_PARTY_LICENSES`) |
| Create | `fixtures/.gitkeep` |

**Acceptance checklist:**

- [ ] A test file placed in `fixtures/` shows as ignored (`git status` does not list it; `git check-ignore -v fixtures/test.txt` matches)
- [ ] `fixtures/.gitkeep` **is** tracked
- [ ] `LICENSE` and `NOTICE` exist and credit both upstream projects
- [ ] No code changed

---

## Step 2: Create the `jwl-core` crate and wire it into a root workspace

Create the `crates/jwl-core/` directory with a minimal `Cargo.toml` and `src/lib.rs`. The crate is a plain Rust library (no Tauri dependency) with `edition = "2024"`.

Use a **root workspace**: add a root-level `Cargo.toml` with `members = ["src-tauri", "crates/jwl-core"]` rather than putting `[workspace]` in `src-tauri/Cargo.toml`. If a resolver is needed, use `resolver = "3"` (the default for edition 2024 workspaces). Move `src-tauri/Cargo.lock` to the repo root (use `git mv`). `/target` is already ignored from Step 1; delete any stale `src-tauri/target` locally. Make `src-tauri` depend on `jwl-core` via `path = "../crates/jwl-core"`.

Add the crate's core dependencies from plan section 9.3 (`rusqlite` with `bundled`+`backup`, `zip`, `sha2`, `serde`, `serde_json`, `uuid`, `chrono`, `thiserror`) and confirm everything compiles with `cargo check --workspace`. Include a placeholder `pub fn version() -> &'static str` and a trivial `#[test]` so `cargo test` has something to run.

Do not edit the generated files under `src-tauri/gen/android`. If the Android build needs changes after the workspace move, stop and report it instead of patching them.

**Files touched/created:**
| Action | Path |
|--------|------|
| Create | `Cargo.toml` (root, workspace manifest) |
| Create | `crates/jwl-core/Cargo.toml` |
| Create | `crates/jwl-core/src/lib.rs` |
| Edit | `src-tauri/Cargo.toml` — add `jwl-core` path dependency (no `[workspace]` section) |
| Move | `src-tauri/Cargo.lock` → `Cargo.lock` (repo root) |

**Acceptance checklist:**

- [ ] `cargo check --workspace` and `cargo test -p jwl-core` pass
- [ ] `cargo clippy --workspace -- -D warnings` and `cargo fmt --check` pass
- [ ] `src-tauri` depends on `jwl-core` by path
- [ ] `npm run tauri android dev` still builds and launches on the phone (**verify this yourself**; the generated Android project points at `src-tauri`, so the workspace move can break it, and the first build compiles bundled SQLite for Android, which can take a while)
- [ ] No new Android permissions; no fixtures committed

---

## Step 3: Scaffold the core module files

Create empty (or near-empty) module files inside `crates/jwl-core/src/` matching the planned layout: `error.rs`, `manifest.rs`, `model.rs`, `database.rs`, `db_io.rs`, `clean.rs`, `merge.rs`, `validity.rs`, `backup.rs`, `report.rs`. Each file gets a top-level doc comment stating its purpose (from Appendix B) and a `// TODO` marker. Declare all modules in `lib.rs` with `pub mod`. Also create the `crates/jwl-core/tests/` directory (empty, or with a single integration test file that imports the crate). This gives every future milestone a clear file to land code in without merge conflicts, and makes the architecture visible in the file tree from day one.

**Files touched/created:**
| Action | Path |
|--------|------|
| Create | `crates/jwl-core/src/error.rs` |
| Create | `crates/jwl-core/src/manifest.rs` |
| Create | `crates/jwl-core/src/model.rs` |
| Create | `crates/jwl-core/src/database.rs` |
| Create | `crates/jwl-core/src/db_io.rs` |
| Create | `crates/jwl-core/src/clean.rs` |
| Create | `crates/jwl-core/src/merge.rs` |
| Create | `crates/jwl-core/src/validity.rs` |
| Create | `crates/jwl-core/src/backup.rs` |
| Create | `crates/jwl-core/src/report.rs` |
| Edit | `crates/jwl-core/src/lib.rs` — declare all modules |
| Create | `crates/jwl-core/tests/` (directory, optionally with a stub integration test) |

**Acceptance checklist:**

- [ ] `cargo check --workspace`, `cargo test -p jwl-core`, `cargo clippy --workspace -- -D warnings` and `cargo fmt --check` pass
- [ ] Every module has a doc comment and is declared in `lib.rs`
- [ ] No logic added beyond stubs

---

## Step 4: Clean up template demo and update project metadata

Remove the stock Tauri + React "greet" demo so the codebase no longer contains dead example code.

- **Backend:** delete the `greet` command from `src-tauri/src/lib.rs` and remove it from the `invoke_handler` registration. Keep an otherwise empty `run()`.
- **Frontend:** strip `src/App.tsx` down to a minimal placeholder (just renders the app name). Replace `src/App.css` demo styles with minimal styles. Delete the `src/assets/` logo files, and remove the logo files the template references from `public/` (`vite.svg`, `tauri.svg`), along with any imports of them.
- **README:** rewrite `README.md` from the template boilerplate into a real project description: what JWA-Merge is, the upstream credit, the "this is a personal tool" disclaimer, and the trademark/risk notices from plan section 17.
- **Metadata:** update the `description` in `package.json` and the `description` and `authors` in `src-tauri/Cargo.toml`. In `src-tauri/tauri.conf.json`, update the window `title` and `productName` if desired, but **do not change `identifier`**: Android treats a new identifier as a different app, which would leave two installs on your phone.

**Files touched/created:**
| Action | Path |
|--------|------|
| Edit | `src-tauri/src/lib.rs` — remove `greet`, keep empty `run()` |
| Edit | `src/App.tsx` — replace with minimal placeholder |
| Edit | `src/App.css` — replace with minimal/empty styles |
| Delete | `src/assets/react.svg` (and any other template logos) |
| Delete | `public/vite.svg`, `public/tauri.svg` (and any imports of them) |
| Edit | `README.md` — rewrite with project description + legal notices |
| Edit | `package.json` — update description field |
| Edit | `src-tauri/Cargo.toml` — update `description` and `authors` |
| Edit | `src-tauri/tauri.conf.json` — window title / `productName` only (**not** `identifier`) |

**Acceptance checklist:**

- [ ] `npx tsc --noEmit` passes
- [ ] `cargo check --workspace` and `cargo clippy --workspace -- -D warnings` pass
- [ ] No references to `greet`, `react.svg`, `vite.svg` or `tauri.svg` remain
- [ ] App launches on the phone and shows the placeholder screen (**verify this yourself**)
- [ ] `identifier` unchanged in `tauri.conf.json`

---

## Exit Criteria

After all four steps:

- `cargo test -p jwl-core` passes (at least the placeholder test).
- `cargo check --workspace` succeeds (the Tauri app compiles with `jwl-core` as a dependency).
- The app still launches on the phone (no template demo, just a blank/placeholder screen).
- `fixtures/` is gitignored with only `.gitkeep` tracked; licensing files exist; no template boilerplate remains.
