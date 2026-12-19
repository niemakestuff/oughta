use crate::helpers::spec_tree::*;
use std::path::Path;

#[test]
fn docs_show_the_reference_example() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut docs = vec![root.join("README.md")];
    markdown_files(&root.join("docs"), &mut docs);
    // Cookbook recipes are projects of their own.
    docs.retain(|d| !d.starts_with(root.join("docs/cookbook")));
    let mut shown = 0;
    for doc in docs {
        let text = std::fs::read_to_string(&doc).unwrap().replace("\r\n", "\n");
        for block in text.split("```yaml\n").skip(1) {
            let block = block.split("```").next().unwrap();
            let Some(path) = block
                .lines()
                .next()
                .and_then(|l| l.strip_prefix("# oughts/"))
            else {
                continue;
            };
            let file = reference().join("oughts").join(path.trim());
            if !file.is_file() {
                continue;
            }
            shown += 1;
            let example = parse(&std::fs::read_to_string(&file).unwrap());
            for ought in parse(block) {
                if ought.0.is_empty() && ought.1.is_empty() {
                    continue;
                }
                assert!(
                    example.contains(&ought),
                    "{} shows `{}` from oughts/{path} differently from examples/reference: {ought:?}",
                    doc.display(),
                    if ought.0.is_empty() {
                        "the file's intent"
                    } else {
                        &ought.0
                    },
                );
            }
        }
    }
    assert!(shown > 0, "no doc shows a file of the reference example");
}
