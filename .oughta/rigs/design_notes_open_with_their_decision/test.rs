use crate::common;
use common::{markdown_files, root};

#[test]
fn design_notes_open_with_their_decision() {
    let mut notes = Vec::new();
    markdown_files(&root().join("docs/design"), &mut notes);
    assert_eq!(notes.len(), 7);
    for note in notes {
        if note.file_stem().unwrap() == "principles" {
            continue;
        }
        let text = std::fs::read_to_string(&note)
            .unwrap()
            .replace("\r\n", "\n");
        let mut lines = text.lines();
        let title = lines.next().unwrap();
        assert!(title.starts_with("# Design note: "), "{}", note.display());
        assert_eq!(lines.next(), Some(""), "{}", note.display());
        let decision = lines.next().unwrap();
        assert!(
            decision.starts_with("**Decision.** ") && decision.len() > 20,
            "{} doesn't open with its decision",
            note.display()
        );
    }
}
