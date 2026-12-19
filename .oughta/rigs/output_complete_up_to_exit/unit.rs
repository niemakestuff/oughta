use super::unit_helpers::*;
use super::*;
use std::time::Instant;

#[test]
fn output_complete_up_to_exit() {
    // Everything written before the command exits is read, however much is still in the
    // pipe, even while a silent background process holds the pipe open.
    let dir = tempfile::tempdir().unwrap();
    let args: &[&str] = if cfg!(windows) {
        &[
            "cmd",
            "/c",
            "start /b powershell -NoProfile -Command Start-Sleep 20 & powershell -NoProfile -Command [Console]::Out.Write('x'*3000000+'END')",
        ]
    } else {
        &[
            "sh",
            "-c",
            "sleep 20 & head -c 3000000 /dev/zero | tr '\\0' x; printf END",
        ]
    };
    let started = Instant::now();
    let out = run_in(dir.path(), args, None, 30000).unwrap();
    assert!(started.elapsed() < Duration::from_secs(15));
    let text = out.standard_output;
    assert!(
        text.ends_with("xxxEND"),
        "{:?}",
        &text[text.len().saturating_sub(50)..]
    );
    assert!(
        text.starts_with("[oughta: "),
        "{:?}",
        &text[..50.min(text.len())]
    );
    assert_eq!(text.len() - text.find('\n').unwrap() - 1, OUTPUT_CAP);
}
