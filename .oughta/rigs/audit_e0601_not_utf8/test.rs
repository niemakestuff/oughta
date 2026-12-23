use crate::common;
use crate::common::output;
use crate::helpers::docs_behaviors::*;

/// `oughta status`'s error for a log holding exactly these bytes.
fn error_for(bytes: &[u8]) -> String {
    let dir = common::project();
    let audits = dir.path().join(".oughta/audits");
    std::fs::create_dir_all(&audits).unwrap();
    std::fs::write(audits.join(NAME), bytes).unwrap();
    let (code, _, err) = output(dir.path(), &["status"]);
    assert_eq!(code, 2, "{err}");
    err.trim_end().to_string()
}

#[test]
fn audit_e0601_not_utf8() {
    let expected = |line: u64| {
        format!(
            "E0601: .oughta/audits/{NAME}:{line}: not a valid audit log: not UTF-8 text; save the file as UTF-8. Fix it; `oughta help audit` lists the fields"
        )
    };
    // A Latin-1 é on the summary's line, after valid lines.
    let (before, after) = LOG.split_once("Nothing to fix.").unwrap();
    let latin1 = [before.as_bytes(), b"Caf\xE9.", after.as_bytes()].concat();
    let line = 1 + LOG.lines().position(|l| l.starts_with("summary:")).unwrap() as u64;
    assert_eq!(error_for(&latin1), expected(line));
    // The same log saved as UTF-16, with its byte order mark: the first byte isn't UTF-8.
    let mut utf16 = vec![0xFF, 0xFE];
    utf16.extend(LOG.encode_utf16().flat_map(u16::to_le_bytes));
    assert_eq!(error_for(&utf16), expected(1));
}
