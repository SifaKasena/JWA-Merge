use std::io::{Read, Write};
use std::path::PathBuf;
use tauri::Manager;
use tauri_plugin_fs::{FilePath, FsExt, OpenOptions};
use sha2::{Sha256, Digest};

// SPIKE: Step 2 spike command. Will be rewritten in M4.
#[tauri::command]
pub async fn cache_input(uri: String, app: tauri::AppHandle) -> Result<serde_json::Value, String> {
    let app_clone = app.clone();
    let result = tauri::async_runtime::spawn_blocking(move || {
        let file_path: FilePath = uri.parse::<FilePath>().map_err(|e| format!("parse error: {e}"))?;

        let fs = app_clone.fs();
        let mut opts = OpenOptions::new();
        opts.read(true);
        let mut file = fs.open(file_path, opts).map_err(|e| format!("open error: {e}"))?;

        let cache_dir: PathBuf = app_clone.path().app_cache_dir().map_err(|e| format!("cache dir: {e}"))?;
        if !cache_dir.exists() {
            std::fs::create_dir_all(&cache_dir).map_err(|e| format!("mkdir: {e}"))?;
        }
        let unique = format!("cache_{}.jwlibrary", std::process::id());
        let out_path = cache_dir.join(&unique);

        let mut out = std::fs::File::create(&out_path).map_err(|e| format!("create: {e}"))?;
        let mut hasher = Sha256::new();
        let mut buf = [0u8; 65536]; // 64 KiB fixed buffer
        let mut size: u64 = 0;
        loop {
            let n = file.read(&mut buf).map_err(|e| format!("read: {e}"))?;
            if n == 0 { break; }
            hasher.update(&buf[..n]);
            out.write_all(&buf[..n]).map_err(|e| format!("write: {e}"))?;
            size += n as u64;
        }
        out.flush().map_err(|e| format!("flush: {e}"))?;

        let sha256_hex = format!("{:x}", hasher.finalize());
        Ok((out_path.to_string_lossy().to_string(), size, sha256_hex))
    }).await.map_err(|e| format!("spawn error: {e}"))?;

    match result {
        Ok((cache_path, size_bytes, sha256)) => {
            Ok(serde_json::json!({
                "cachePath": cache_path,
                "sizeBytes": size_bytes,
                "sha256": sha256,
                "elapsedMs": 0 // SPIKE: measured on device; fill in after test
            }))
        }
        Err(msg) => Err(msg),
    }
}
