#[cfg(target_os = "linux")]
use crate::helpers::cookbook::*;

#[cfg(target_os = "linux")]
#[test]
fn pinning_recipe_passes_and_fails_with_docker() {
    let linux = std::process::Command::new("docker")
        .args(["info", "--format", "{{.OSType}}"])
        .output()
        .is_ok_and(|o| o.status.success() && String::from_utf8_lossy(&o.stdout).trim() == "linux");
    if !linux {
        println!("docker isn't running here; skipped");
        return;
    }
    let (_d, r) = fresh("pinning");
    let (v, reason) = verdict(&r, "scripts_pass_shellcheck", &[]);
    assert_eq!(v, "PASS", "{reason}");
    // The dump comes from an argument: shellcheck knows a fixed path needs no quotes.
    std::fs::write(
        r.join("scripts/restore.sh"),
        "#!/bin/sh\n# Copies a database dump back.\nset -eu\ndump=\"$1\"\ncp $dump /var/lib/app/db.dump\n",
    )
    .unwrap();
    let (v, reason) = verdict(&r, "scripts_pass_shellcheck", &[]);
    assert_eq!(v, "FAIL", "{reason}");
    assert!(
        reason.starts_with("shellcheck: restore.sh line 5") && reason.contains("SC2086"),
        "{reason}"
    );
}
