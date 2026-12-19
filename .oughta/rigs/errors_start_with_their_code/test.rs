use crate::common;
use common::{file, oughta, root};

#[test]
fn errors_start_with_their_code() {
    let source = file("src/error.rs");
    let mut codes = Vec::new();
    for (at, _) in source.match_indices("#[error(") {
        let rest = source[at + "#[error(".len()..].trim_start();
        let message = rest.strip_prefix('"').expect("an error message literal");
        let code = &message[..message.len().min(7)];
        let b = code.as_bytes();
        assert!(
            b.len() == 7
                && b[0] == b'E'
                && b[1..5].iter().all(u8::is_ascii_digit)
                && &code[5..] == ": ",
            "an error doesn't start with its code: {}",
            &message[..message.len().min(60)]
        );
        codes.push(code[..5].to_string());
    }
    assert!(codes.len() > 30, "found only {} errors", codes.len());
    let mut unique = codes.clone();
    unique.sort();
    unique.dedup();
    assert_eq!(unique.len(), codes.len(), "an error code is used twice");
    // Every coded message comes from src/error.rs: no code outside it, tests aside, starts a
    // message (a string literal or a format string).
    let mut sources = Vec::new();
    common::rust_files(&root().join("src"), &mut sources);
    for path in sources {
        if path.ends_with("src/error.rs") {
            continue;
        }
        let shown = path.strip_prefix(root()).unwrap().display().to_string();
        let text = std::fs::read_to_string(&path).unwrap();
        let code_part = text.split("#[cfg(test)]").next().unwrap();
        for (at, _) in code_part.match_indices("\"E") {
            let message = &code_part[at + 1..];
            let digits = message[1..]
                .chars()
                .take_while(char::is_ascii_digit)
                .count();
            assert!(
                digits == 0,
                "{shown}: a coded message built outside src/error.rs: {}",
                &message[..message.len().min(60)]
            );
        }
    }
    // Human output starts with the code; JSON carries it as a field.
    let dir = common::project();
    let out = oughta(dir.path()).args(["run", "nope"]).output().unwrap();
    assert!(String::from_utf8_lossy(&out.stderr).starts_with("E0102: "));
    let out = oughta(dir.path())
        .args(["run", "nope", "--format", "json"])
        .output()
        .unwrap();
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["error"]["code"], "E0102");
}
