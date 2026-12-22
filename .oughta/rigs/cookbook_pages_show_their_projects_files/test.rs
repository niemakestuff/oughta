use crate::common;
use common::{markdown_files, root};

#[test]
fn cookbook_pages_show_their_projects_files() {
    let mut pages = Vec::new();
    markdown_files(&root().join("docs/cookbook"), &mut pages);
    assert_eq!(pages.len(), 11);
    for page in pages {
        let name = page.file_stem().unwrap().to_string_lossy().into_owned();
        let text = std::fs::read_to_string(&page)
            .unwrap()
            .replace("\r\n", "\n");
        let project = root().join("examples/cookbook").join(&name);
        assert!(
            text.contains(&format!("Runnable project: `examples/cookbook/{name}/`")),
            "{name}: no runnable project"
        );
        assert!(
            text.contains(&format!("cd examples/cookbook/{name}\noughta drill\n")),
            "{name}: doesn't show how to drill it"
        );
        let (mut specs, mut rigs) = (0, 0);
        for block in text.split("```").skip(1).step_by(2) {
            let body = block.split_once('\n').map(|(_, b)| b).unwrap_or("");
            let Some((first, rest)) = body.split_once('\n') else {
                continue;
            };
            let Some(path) = first.strip_prefix("# ") else {
                continue;
            };
            if path.starts_with("oughts/") {
                specs += 1;
            } else if path.starts_with(".oughta/rigs/") {
                rigs += 1;
            } else {
                continue;
            }
            let actual = std::fs::read_to_string(project.join(path))
                .unwrap_or_else(|e| panic!("{name}: {path}: {e}"))
                .replace("\r\n", "\n");
            assert_eq!(
                rest, actual,
                "{name}: the page's {path} isn't the project's"
            );
        }
        assert!(specs > 0 && rigs > 0, "{name}: shows no spec or no rig");
    }
}
