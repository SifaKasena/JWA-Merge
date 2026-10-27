use jwl_core::{DATA_TABLES, JwlError, inspect_backup};
use std::path::Path;

#[test]
fn fixtures_inspect_all() {
    let fixtures = std::fs::read_dir("../../fixtures").unwrap(); // relative from crates/jwl-core/tests -> repo fixtures
    let mut count = 0;
    for entry in fixtures {
        let entry = entry.unwrap();
        let name = entry.file_name();
        let s = name.to_string_lossy();
        if s.ends_with(".jwlibrary") {
            count += 1;
            let work = tempfile::tempdir().unwrap();
            let res = inspect_backup(&entry.path(), work.path());
            assert!(res.is_ok(), "fixture {} failed: {:?}", s, res.err());
            let summary = res.unwrap();
            assert_eq!(summary.schema_version, 16, "fixture {} wrong schema", s);
            for tbl in DATA_TABLES {
                assert!(
                    summary.counts.contains_key(*tbl),
                    "fixture {} missing table {}",
                    s,
                    tbl
                );
            }
            println!("fixture {} counts: {:?}", s, summary.counts);
        }
    }
    if count == 0 {
        println!("SKIP: no fixtures in fixtures/");
    }
}
