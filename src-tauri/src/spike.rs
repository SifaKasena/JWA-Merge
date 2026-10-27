use sha2::{Digest, Sha256};
use std::io::{Read, Write};
use std::path::PathBuf;
use tauri::Manager;
use tauri_plugin_fs::{FilePath, FsExt, OpenOptions};

// SPIKE: Step 2 spike command. Will be rewritten in M4.
#[tauri::command]
pub async fn cache_input(uri: String, app: tauri::AppHandle) -> Result<serde_json::Value, String> {
    let app_clone = app.clone();
    let result = tauri::async_runtime::spawn_blocking(move || {
        let file_path: FilePath = uri
            .parse::<FilePath>()
            .map_err(|e| format!("parse error: {e}"))?;

        let fs = app_clone.fs();
        let mut opts = OpenOptions::new();
        opts.read(true);
        let mut file = fs
            .open(file_path, opts)
            .map_err(|e| format!("open error: {e}"))?;

        let cache_dir: PathBuf = app_clone
            .path()
            .app_cache_dir()
            .map_err(|e| format!("cache dir: {e}"))?;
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
            if n == 0 {
                break;
            }
            hasher.update(&buf[..n]);
            out.write_all(&buf[..n])
                .map_err(|e| format!("write: {e}"))?;
            size += n as u64;
        }
        out.flush().map_err(|e| format!("flush: {e}"))?;

        let sha256_hex = format!("{:x}", hasher.finalize());
        Ok((out_path.to_string_lossy().to_string(), size, sha256_hex))
    })
    .await
    .map_err(|e| format!("spawn error: {e}"))?;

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

// SPIKE: Step 3 save_output command. Will be rewritten in M4.
#[tauri::command]
pub async fn save_output(
    temp_path: String,
    destination: String,
    app: tauri::AppHandle,
) -> Result<serde_json::Value, String> {
    let app_clone = app.clone();
    let start = std::time::Instant::now();
    let result = tauri::async_runtime::spawn_blocking(move || {
        // 1. Verify temp_path inside app cache dir
        let cache_dir: PathBuf = app_clone
            .path()
            .app_cache_dir()
            .map_err(|e| format!("cache dir error: {e}"))?;
        let temp = PathBuf::from(&temp_path);
        let canonical_temp = std::fs::canonicalize(&temp).map_err(|e| {
            format!("temp_path canonicalize failed (possible missing file or traversal): {e}")
        })?;
        let canonical_cache = std::fs::canonicalize(&cache_dir)
            .map_err(|e| format!("cache_dir canonicalize failed: {e}"))?;
        if !canonical_temp.starts_with(&canonical_cache) {
            return Err(format!("temp_path not inside cache dir: {temp_path}"));
        }

        // Open source with std::fs (not plugin)
        let mut src_file =
            std::fs::File::open(&temp_path).map_err(|e| format!("source open error: {e}"))?;

        // 2. Parse destination into FilePath
        let dest_path: FilePath = destination.parse::<FilePath>().map_err(|_| {
            "destination parse failed (FilePath FromStr is infallible; check input)".to_string()
        })?;
        let fs = app_clone.fs();

        // First attempt: write + truncate, no create
        let mut opts1 = OpenOptions::new();
        opts1.write(true);
        opts1.truncate(true);
        let (mut dest_file, opts_used) = match fs.open(dest_path.clone(), opts1.clone()) {
            Ok(f) => (f, "write+truncate (no create)"),
            Err(e1) => {
                // Retry once with create added
                let mut opts2 = OpenOptions::new();
                opts2.write(true);
                opts2.truncate(true);
                opts2.create(true);
                match fs.open(dest_path.clone(), opts2.clone()) {
                    Ok(f) => (f, "write+truncate+create (retry)"),
                    Err(e2) => {
                        return Err(format!("open attempt 1 error: {e1}; attempt 2 error: {e2}"));
                    }
                }
            }
        };

        // 3. Stream source into destination with 64 KiB buffer, hashing
        let mut hasher = Sha256::new();
        let mut buf = [0u8; 65536];
        let mut bytes_written: u64 = 0;
        loop {
            let n = src_file
                .read(&mut buf)
                .map_err(|e| format!("read source error: {e}"))?;
            if n == 0 {
                break;
            }
            hasher.update(&buf[..n]);
            dest_file
                .write_all(&buf[..n])
                .map_err(|e| format!("write dest error: {e}"))?;
            bytes_written += n as u64;
        }
        dest_file.flush().map_err(|e| format!("flush error: {e}"))?;
        drop(dest_file); // drop handle

        let source_sha256 = format!("{:x}", hasher.finalize());

        // 4. Read-back check: reopen destination with read options, hash, compare
        let mut readback_sha256: Option<String> = None;
        let mut readback_error: Option<String> = None;
        let mut rb_hasher = Sha256::new();
        let rb_opts = OpenOptions::new(); // default read=true
        match fs.open(dest_path.clone(), rb_opts) {
            Ok(mut rb_file) => {
                let mut rb_buf = [0u8; 65536];
                loop {
                    match rb_file.read(&mut rb_buf) {
                        Ok(0) => break,
                        Ok(n) => {
                            rb_hasher.update(&rb_buf[..n]);
                        }
                        Err(e) => {
                            readback_error = Some(format!("readback read error: {e}"));
                            break;
                        }
                    }
                }
                readback_sha256 = Some(format!("{:x}", rb_hasher.finalize()));
            }
            Err(e) => {
                readback_error = Some(format!("readback open error: {e}"));
            }
        }

        let elapsed = start.elapsed().as_millis() as u64;
        Ok(serde_json::json!({
            "bytesWritten": bytes_written,
            "sourceSha256": source_sha256,
            "readbackSha256": readback_sha256,
            "readbackError": readback_error,
            "optionsUsed": opts_used,
            "elapsedMs": elapsed
        }))
    })
    .await
    .map_err(|e| format!("spawn_blocking error: {e}"))?;

    result.map_err(|msg: String| msg)
}
