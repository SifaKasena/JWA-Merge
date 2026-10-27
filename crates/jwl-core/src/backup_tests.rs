use crate::error::JwlError;
#[test]
fn not_a_zip_variant_exists() {
    assert!(matches!(JwlError::NotAZip, JwlError::NotAZip));
}
