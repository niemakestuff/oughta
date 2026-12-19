use crate::helpers::init_cli_and_guides::*;

#[test]
fn help_index_sends_agents_to_help_agents() {
    let dir = tempfile::tempdir().unwrap();
    let out = stdout(dir.path(), &["help"]);
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(
        lines[..3],
        [
            "# oughta help",
            "",
            "Run `oughta help TOPIC` for any of these. Agents: start with `oughta help agents`."
        ]
    );
}
