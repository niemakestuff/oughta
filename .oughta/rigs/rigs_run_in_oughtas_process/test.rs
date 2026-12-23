use crate::common;
use common::{bin, root, rust_files, setup};

/// What code that starts oughta again would name.
const STARTS_ITSELF: [&str; 4] = [
    "current_exe",
    "Command::new(\"oughta\")",
    "args_os",
    "/proc/self/exe",
];

/// oughta never starts itself: no reading or rig load runs in a child oughta. A text search, a
/// cheap second check to `probe_commands_are_children_of_oughta`.
#[test]
fn rigs_run_in_oughtas_process() {
    let mut files = Vec::new();
    rust_files(&root().join("src"), &mut files);
    let mut found = Vec::new();
    for f in files {
        let text = std::fs::read_to_string(&f).unwrap();
        for (n, line) in text.lines().enumerate() {
            if STARTS_ITSELF.iter().any(|s| line.contains(s)) {
                found.push(format!("{}:{}: {}", f.display(), n + 1, line.trim()));
            }
        }
    }
    assert!(
        found.is_empty(),
        "oughta starts itself:\n{}",
        found.join("\n")
    );
}

/// The command a probe runs is a child of the very `oughta run` process the test started, however
/// oughta might start another oughta: the rig is read in that process, not in a child oughta.
#[test]
fn probe_commands_are_children_of_oughta() {
    let parent = if cfg!(windows) {
        r#"["powershell", "-NoProfile", "-Command", "(Get-CimInstance Win32_Process -Filter \"ProcessId=$PID\").ParentProcessId"]"#
    } else {
        r#"["sh", "-c", "echo $PPID"]"#
    };
    let rig = format!(
        "def probe(ctx: ProbeContext) -> Verdict:\n    \
         ran = ctx.run_command({parent})\n    \
         if not ran.is_ok:\n        \
         return Verdict.Unknown(ran.error.message)\n    \
         print(ran.value.standard_output.strip())\n    \
         return Verdict.Pass\n\n\
         def main() -> Rig:\n    \
         return Rig().probe(probe)\n"
    );
    let dir = setup("always", &rig);
    let child = std::process::Command::new(bin())
        .current_dir(dir.path())
        .env_remove("OUGHTA_IS_RUNNING")
        .env("NO_COLOR", "1")
        .args(["run", "--format", "json"])
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let pid = child.id();
    let out = child.wait_with_output().unwrap();
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap_or_else(|_| {
        panic!(
            "no json: {}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        )
    });
    let row = &v["oughts"][0];
    assert_eq!(row["verdict"], "PASS", "{row}");
    assert_eq!(
        row["output"].as_str().unwrap().trim(),
        pid.to_string(),
        "the probe's command wasn't started by the oughta process the test ran (pid {pid}): {row}"
    );
}
