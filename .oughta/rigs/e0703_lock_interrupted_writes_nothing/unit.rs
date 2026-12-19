use super::*;
use std::sync::atomic::{AtomicBool, Ordering};

#[test]
fn e0703_lock_interrupted_while_hashing() {
    // The interrupt comes while the boundary is hashed after the drill cases: nothing is locked.
    let interrupted = AtomicBool::new(false);
    let hash = || {
        interrupted.store(true, Ordering::SeqCst);
        "same".to_string()
    };
    let result = unchanged(hash, "same", &interrupted);
    assert!(matches!(result, Err(Error::Interrupted)), "{result:?}");
    // Not interrupted: whether the boundary changed.
    let calm = AtomicBool::new(false);
    assert!(matches!(
        unchanged(|| "same".into(), "same", &calm),
        Ok(true)
    ));
    assert!(matches!(
        unchanged(|| "other".into(), "same", &calm),
        Ok(false)
    ));
}
