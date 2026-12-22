use crate::helpers::spec_behaviors::*;

#[test]
fn spec_lock_e0502_damaged() {
    let fix =
        "It's written only by oughta: restore it from version control, then run `oughta lock`";
    let damaged = |text: &str| {
        let err = lock_error(text);
        assert!(
            err.starts_with("E0502: .oughta/oughta.lock is damaged: "),
            "{text:?}: {err}"
        );
        assert!(err.ends_with(fix), "{text:?}: {err}");
        err
    };
    let good = format!("format_version: 2\noughts:\n{ENTRY}");
    for text in [
        "format_version: [1\n".to_string(),
        "oughts: {}\n".to_string(),
        "format_version: 2\nformat_version: 2\noughts: {}\n".to_string(),
        "format_version: 2\noughts: {}\nmade_at: today\n".to_string(),
        format!("{good}    path: rigs/one\n"),
        good.replace("    rig_hash: \"sha256:cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc\"\n", ""),
    ] {
        damaged(&text);
    }
    let err = damaged("format_version: 0\noughts: {}\n");
    assert!(err.contains("format_version 0 doesn't exist"), "{err}");
    for bad in [
        "sha256:CCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCC",
        "sha256:ccc",
        "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc",
        "sha1:cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc",
    ] {
        let text = good.replace(
            "sha256:cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc",
            bad,
        );
        let err = damaged(&text);
        assert!(
            err.contains("`rig_hash` of `one` is not a sha256 hash"),
            "{err}"
        );
    }
}
