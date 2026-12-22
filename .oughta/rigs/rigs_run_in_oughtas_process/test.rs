use crate::common;
use common::{root, rust_files};

/// oughta never starts itself: no reading or rig load runs in a child oughta.
#[test]
fn rigs_run_in_oughtas_process() {
    let mut files = Vec::new();
    rust_files(&root().join("src"), &mut files);
    let mut found = Vec::new();
    for f in files {
        let text = std::fs::read_to_string(&f).unwrap();
        for (n, line) in text.lines().enumerate() {
            if line.contains("current_exe") || line.contains("Command::new(\"oughta\")") {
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
