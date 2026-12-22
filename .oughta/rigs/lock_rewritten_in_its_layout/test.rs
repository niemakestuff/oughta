use crate::common;
use crate::helpers::spec_lock_and_status::*;
use common::{lock, read, status_json, write};

#[test]
fn lock_rewritten_in_its_layout() {
    let dir = locked_project();
    let p = dir.path();
    let canonical = read(p, ".oughta/oughta.lock");
    let crlf = canonical.replace('\n', "\r\n");
    let loose = format!(
        "# hand-written\n{}\n",
        canonical
            .replace('"', "")
            .replace("format_version: 2\n", "format_version: 2\n\n")
    );
    for text in [crlf, loose] {
        write(p, ".oughta/oughta.lock", &text);
        assert_eq!(status_json(p)["one"]["drift"], "OK", "{text}");
        let (code, out) = lock(p, &[]);
        assert_eq!(code, 0, "{out}");
        assert!(
            out.starts_with("Nothing to lock: the lock already matches.\n"),
            "{out}"
        );
        assert_eq!(read(p, ".oughta/oughta.lock"), canonical);
    }
}
