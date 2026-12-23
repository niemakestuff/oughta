use crate::common;
use crate::helpers::wording::*;
use common::{markdown_files, root};

#[test]
fn help_pages_printed_verbatim() {
    let docs = root().join("docs");
    let mut pages = Vec::new();
    markdown_files(&docs, &mut pages);
    assert!(pages.len() > 40, "only {} pages in docs/", pages.len());
    let dir = tempfile::tempdir().unwrap();
    for page in pages {
        let rel = page
            .strip_prefix(&docs)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        let topic = rel.strip_suffix(".md").unwrap();
        let topic = topic.strip_prefix("errors/").unwrap_or(topic);
        let printed = stdout(dir.path(), &["help", topic]);
        let source = std::fs::read_to_string(&page)
            .unwrap()
            .replace("\r\n", "\n");
        assert_eq!(printed, source, "oughta help {topic}");
    }
}
