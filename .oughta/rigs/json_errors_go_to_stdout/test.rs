use crate::common;
use common::oughta;

#[test]
fn json_errors_include_the_code() {
    let dir = common::project();
    for command in ["run", "drill", "status", "history"] {
        let out = oughta(dir.path())
            .args([command, "nope", "--format", "json"])
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(2));
        // One line on stdout: the code, and the message after it.
        let stdout = String::from_utf8_lossy(&out.stdout);
        assert_eq!(stdout.lines().count(), 1, "{command}: {stdout}");
        let v: serde_json::Value = serde_json::from_str(&stdout).unwrap();
        let message = "`nope` is not an ought in the spec. Run `oughta status` to list the oughts";
        assert_eq!(
            v,
            serde_json::json!({ "error": { "code": "E0102", "message": message } }),
            "{command}"
        );
        // The whole message on stderr.
        assert_eq!(
            String::from_utf8_lossy(&out.stderr),
            format!("E0102: {message}\n"),
            "{command}"
        );
    }
}
