use crate::common;
use common::output;

const SAID: &str = "Without a terminal it asks nothing and takes the defaults: creating a project, it adds the oughta section to AGENTS.md and sets up CI on GitHub Actions; run again, it leaves what it would ask about as it is. `--agents-md` and `--ci-setup` answer the questions, with or without a terminal.";

#[test]
fn init_help_says_what_happens_without_a_terminal() {
    let dir = tempfile::tempdir().unwrap();
    for args in [vec!["init", "--help"], vec!["help", "init"]] {
        let (code, out, _) = output(dir.path(), &args);
        assert_eq!(code, 0, "{args:?}");
        // Wrapped or not, the words are the same.
        let text = out.split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(text.contains(SAID), "{args:?}: {out}");
    }
    // The defaults it names are the ones it takes.
    let (code, out, err) = output(dir.path(), &["init"]);
    assert_eq!(code, 0, "{err}");
    assert!(dir.path().join("AGENTS.md").is_file(), "{out}");
    assert!(
        dir.path().join(".github/workflows/oughta.yml").is_file(),
        "{out}"
    );
}
