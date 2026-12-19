use crate::common;
use crate::helpers::wording::*;
use common::{markdown_files, root};

#[test]
fn docs_have_one_source_printed_verbatim() {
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
    // No JSON Schema or man page anywhere in the project.
    let listed = std::process::Command::new("git")
        .args(["ls-files", "--cached", "--others", "--exclude-standard"])
        .current_dir(root())
        .output()
        .unwrap();
    assert!(listed.status.success(), "git ls-files failed");
    let files = String::from_utf8(listed.stdout).unwrap();
    assert!(files.lines().count() > 100, "git listed only {files}");
    for path in files.lines() {
        let name = path.rsplit('/').next().unwrap();
        let man_page = name
            .rsplit_once('.')
            .is_some_and(|(_, ext)| ext.len() == 1 && ext.as_bytes()[0].is_ascii_digit());
        assert!(
            !name.ends_with(".schema.json") && !man_page,
            "docs outside docs/: {path}"
        );
    }
    // Nothing else documents the tool: no website, llms.txt, man pages or JSON Schemas.
    let mut stray = Vec::new();
    for entry in std::fs::read_dir(root()).unwrap() {
        let name = entry.unwrap().file_name().to_string_lossy().into_owned();
        // Local files git ignores aren't part of the project.
        let ignored = std::process::Command::new("git")
            .args(["check-ignore", "-q", &name])
            .current_dir(root())
            .status()
            .is_ok_and(|status| status.success());
        if ignored {
            continue;
        }
        let allowed = [
            "README.md",
            "AGENTS.md",
            "CLAUDE.md",
            "CHANGELOG.md",
            "BACKLOG.md",
        ];
        if name.ends_with(".md") && !allowed.contains(&name.as_str()) {
            stray.push(name.clone());
        }
        if [
            "llms.txt",
            "llms-full.txt",
            "man",
            "site",
            "website",
            "book",
            "schemas",
        ]
        .contains(&name.as_str())
        {
            stray.push(name);
        }
    }
    assert!(stray.is_empty(), "docs outside docs/: {stray:?}");
}
