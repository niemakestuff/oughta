use super::unit_helpers::*;
use super::*;
use std::time::Instant;

#[test]
fn background_output_holders_dont_block() {
    let dir = tempfile::tempdir().unwrap();
    let args: &[&str] = if cfg!(windows) {
        &[
            "cmd",
            "/c",
            "start /b powershell -NoProfile -Command Start-Sleep 2; 'late'; Start-Sleep 20 & echo hi",
        ]
    } else {
        &["sh", "-c", "(sleep 2; echo late; sleep 20) & echo hi"]
    };
    let started = Instant::now();
    let out = run_in(dir.path(), args, None, 30000).unwrap();
    assert!(
        started.elapsed() < Duration::from_secs(5),
        "waited {:?} for the background process",
        started.elapsed()
    );
    assert_eq!(out.standard_output.trim(), "hi", "{out:?}");
}
