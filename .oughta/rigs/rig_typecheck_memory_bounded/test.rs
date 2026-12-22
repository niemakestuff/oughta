use crate::common;
use crate::helpers::rig_runtime::*;
use common::write;

#[test]
fn rig_typecheck_memory_bounded() {
    use std::process::Stdio;
    use wait_timeout::ChildExt;
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/t.yaml",
        "intent: t\nx:\n  intent: X.\n  checked: always\n",
    );
    write(p, ".oughta/rigs/x/rig.star", ENDLESS_TYPECHECK);
    let mut child = std::process::Command::new(common::bin())
        .args(["lock", "x"])
        .current_dir(p)
        .env_remove("OUGHTA_IS_RUNNING")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // Without the guard oughta would use memory until the machine runs out: stop it here.
    let Some(status) = child
        .wait_timeout(std::time::Duration::from_secs(30))
        .unwrap()
    else {
        let _ = child.kill();
        let _ = child.wait();
        panic!("oughta lock was still running after 30 s");
    };
    let out = child.wait_with_output().unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(status.code(), Some(2), "{stderr}");
    assert!(stderr.contains("E0421"), "{stderr}");
    assert!(stderr.contains("`x`"), "names the ought: {stderr}");
    assert!(
        !p.join(".oughta/oughta.lock").exists(),
        "nothing is written"
    );
}
