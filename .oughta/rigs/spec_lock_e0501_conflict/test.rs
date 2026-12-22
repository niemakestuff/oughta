use crate::helpers::spec_behaviors::*;

#[test]
fn spec_lock_e0501_conflict() {
    let message = "E0501: .oughta/oughta.lock has merge-conflict markers. Resolve the conflict (keep either side), then run `oughta lock`";
    for marker in ["<<<<<<< HEAD", "=======", ">>>>>>> theirs"] {
        let text = format!("format_version: 2\noughts:\n{ENTRY}{marker}\n");
        assert_eq!(lock_error(&text), message, "{marker}");
    }
}
