use crate::common;
use common::output;

#[test]
fn unknown_help_topic_names_the_one_it_resembles() {
    let dir = tempfile::tempdir().unwrap();
    for (topic, meant) in [
        ("glossary", "guide/glossary"),
        ("Guide/Glossary", "guide/glossary"),
        (r"guide\glossary", "guide/glossary"),
        ("agents.md", "agents"),
        ("AGENTS", "agents"),
        ("Run", "run"),
        ("cookbook/manual-check", "cookbook/manual_check"),
        ("manual-check", "cookbook/manual_check"),
        ("errors/E0105", "E0105"),
        ("errors/e0105.md", "E0105"),
    ] {
        let (code, out, err) = output(dir.path(), &["help", topic]);
        assert_eq!(code, 2, "help {topic}: {out}");
        assert_eq!(out, "", "help {topic}");
        assert_eq!(
            err,
            format!(
                "E0105: unknown help topic `{topic}`. Did you mean `{meant}`? Run `oughta help` to list the topics, or run `oughta help search {topic}`\n"
            ),
            "help {topic}"
        );
    }
    // Nothing alike, or more than one alike: no guess.
    // hashing-boundary is both design/hashing-boundary and guide/hashing-boundary.
    for topic in ["nope", "guide", "E9999", "errors/E9999", "hashing-boundary"] {
        let (code, _, err) = output(dir.path(), &["help", topic]);
        assert_eq!(code, 2, "help {topic}");
        assert_eq!(
            err,
            format!(
                "E0105: unknown help topic `{topic}`. Run `oughta help` to list the topics, or run `oughta help search {topic}`\n"
            ),
            "help {topic}"
        );
    }
}
