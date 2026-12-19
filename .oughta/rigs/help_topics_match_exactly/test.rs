use crate::common;
use crate::helpers::init_cli_and_guides::*;
use common::output;

#[test]
fn help_topics_match_exactly() {
    let dir = tempfile::tempdir().unwrap();
    for topic in [
        "AGENTS",
        "Agents",
        "Run",
        "RUN",
        "Guide/Glossary",
        "guide/Glossary",
        r"guide\glossary",
        "errors/E0105",
    ] {
        let (code, out, err) = output(dir.path(), &["help", topic]);
        assert_eq!(code, 2, "help {topic}: {out}");
        assert!(out.is_empty(), "{out}");
        assert!(
            err.starts_with(&format!("E0105: unknown help topic `{topic}`")),
            "{err}"
        );
    }
    for topic in ["agents", "run", "guide/glossary", "e0105", "E0105"] {
        stdout(dir.path(), &["help", topic]);
    }
}
