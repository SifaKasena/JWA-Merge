use jwl_core;

#[test]
fn version_not_empty() {
    assert!(!jwl_core::version().is_empty());
}
