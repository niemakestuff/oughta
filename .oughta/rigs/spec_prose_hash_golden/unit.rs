use super::*;

#[test]
fn golden_prose_hash() {
    assert_eq!(
        prose("always"),
        "sha256:9cdc6c47aa193ae7fdab6c57a88f118e0adbe254c82095d39531f5e5c1314bdd"
    );
}
