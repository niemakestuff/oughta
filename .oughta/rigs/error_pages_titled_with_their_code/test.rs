use crate::common;
use common::{file, root};

#[test]
fn error_pages_titled_with_their_code() {
    let mut pages = 0;
    for entry in std::fs::read_dir(root().join("docs/errors")).unwrap() {
        let path = entry.unwrap().path();
        let code = path.file_stem().unwrap().to_string_lossy().into_owned();
        let text = file(&format!("docs/errors/{code}.md"));
        let mut lines = text.lines();
        let first = lines.next().unwrap_or("");
        let title = first
            .strip_prefix(&format!("# {code}: "))
            .unwrap_or_else(|| panic!("{code}.md opens with `{first}`"));
        assert!(!title.trim().is_empty(), "{code}.md has no title");
        assert_eq!(
            lines.next(),
            Some(""),
            "{code}.md: no blank line after the title"
        );
        assert!(
            lines.any(|l| !l.trim().is_empty()),
            "{code}.md explains nothing"
        );
        pages += 1;
    }
    assert!(pages > 0);
}
