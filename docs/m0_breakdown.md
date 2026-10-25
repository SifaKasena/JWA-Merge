# M0: Foundations — Step Breakdown

## Step 1: Create the `jwl-core` crate and wire it into the workspace

Create the `crates/jwl-core/` directory with a minimal `Cargo.toml` and `src/lib.rs`. The crate is a plain Rust library (no Tauri dependency) with `edition = "2024"`. Add a workspace `[workspace]` section to a root-level `Cargo.toml` (or convert `src-tauri/Cargo.toml` into a workspace member) so that `src-tauri` depends on `jwl-core` via a `path = "../crates/jwl-core"` dependency. Add the crate's core dependencies from section 9.3 of the plan (`rusqlite` with `bundled`+`backup`, `zip`, `sha2`, `serde`, `serde_json`, `uuid`, `chrono`, `thiserror`) and confirm everything compiles with `cargo check`. Include a placeholder `pub fn version() -> &'static str` and a trivial `#[test]` so `cargo test` has something to run.

**Files touched/created:**
| Action | Path |
|--------|------|
| Create | `crates/jwl-core/Cargo.toml` |
| Create | `crates/jwl-core/src/lib.rs` |
| Edit   | `src-tauri/Cargo.toml` — add `jwl-core` path dependency, add `[workspace]` if needed |

---

## Step 2: Scaffold the core module files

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
| Edit   | `crates/jwl-core/src/lib.rs` — declare all modules |
| Create | `crates/jwl-core/tests/` (directory, optionally with a stub integration test) |

---

## Step 3: Clean up template demo and update project metadata

Remove the stock Tauri + React "greet" demo so the codebase no longer contains dead example code. On the backend: delete the `greet` command from [lib.rs](file:///home/csifa/Desktop/My_Projects/JWA-Merge/src-tauri/src/lib.rs) and remove it from the `invoke_handler` registration. On the frontend: strip [App.tsx](file:///home/csifa/Desktop/My_Projects/JWA-Merge/src/App.tsx) down to a minimal placeholder (just renders the app name), remove the template [App.css](file:///home/csifa/Desktop/My_Projects/JWA-Merge/src/App.css) demo styles, and delete the `src/assets/` logo files. Update [README.md](file:///home/csifa/Desktop/My_Projects/JWA-Merge/README.md) from the template boilerplate to a real project description (what JWA-Merge is, the upstream credit, the "this is a personal tool" disclaimer, and the trademark/risk notices from section 17). Update [package.json](file:///home/csifa/Desktop/My_Projects/JWA-Merge/package.json) description and [tauri.conf.json](file:///home/csifa/Desktop/My_Projects/JWA-Merge/src-tauri/tauri.conf.json) `productName`/`identifier` if needed.

**Files touched/created:**
| Action | Path |
|--------|------|
| Edit   | `src-tauri/src/lib.rs` — remove `greet`, keep empty `run()` |
| Edit   | `src/App.tsx` — replace with minimal placeholder |
| Edit   | `src/App.css` — replace with minimal/empty styles |
| Delete | `src/assets/react.svg` (and any other template logos) |
| Edit   | `README.md` — rewrite with project description + legal notices |
| Edit   | `package.json` — update description field |
| Edit   | `src-tauri/Cargo.toml` — update `description` and `authors` |

---

## Step 4: Gitignore, licensing, and repo hygiene

Add `fixtures/` to [.gitignore](file:///home/csifa/Desktop/My_Projects/JWA-Merge/.gitignore) **before** any backup files are ever copied into the repo (critical for privacy — section 13.5 / risk R8). Also add common Rust build artifacts (`target/`, `*.rs.bk`) if not already covered by `src-tauri/.gitignore`. Create a `LICENSE` file (MIT, matching upstream) and a `NOTICE` or `THIRD_PARTY_LICENSES` file that credits the upstream projects (DavidIQ/JWLMerge and AntonyCorbett/JWLMerge) with their copyright lines and the MIT license text, as required by section 17. Create the empty `fixtures/` directory with a `.gitkeep` so the path is documented.

**Files touched/created:**
| Action | Path |
|--------|------|
| Edit   | `.gitignore` — add `fixtures/`, Rust artifacts |
| Create | `LICENSE` |
| Create | `NOTICE` (or `THIRD_PARTY_LICENSES`) |
| Create | `fixtures/.gitkeep` |

---

## Exit Criteria

After all four steps:
- `cargo test` in `crates/jwl-core` passes (at least the placeholder test).
- `cargo check` from `src-tauri` succeeds (the Tauri app compiles with `jwl-core` as a dependency).
- The app still launches on the phone (no template demo, just a blank/placeholder screen).
- `fixtures/` is gitignored; licensing files exist; no template boilerplate remains.
