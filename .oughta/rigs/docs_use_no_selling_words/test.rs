use crate::common;
use common::{markdown_files, root};

#[test]
fn docs_use_no_selling_words() {
    const SELLING: &[&str] = &[
        "amazing",
        "awesome",
        "beautiful",
        "blazing",
        "blazingly",
        "cutting-edge",
        "delightful",
        "easiest",
        "easily",
        "effortless",
        "effortlessly",
        "elegant",
        "fastest",
        "game-changing",
        "incredibly",
        "innovative",
        "lightning-fast",
        "magic",
        "magical",
        "perfect",
        "perfectly",
        "powerful",
        "revolutionary",
        "robust",
        "seamless",
        "seamlessly",
        "simply",
        "state-of-the-art",
        "ultimate",
        "world-class",
    ];
    let mut pages = vec![root().join("README.md")];
    markdown_files(&root().join("docs"), &mut pages);
    let mut found = Vec::new();
    for page in pages {
        let text = std::fs::read_to_string(&page).unwrap().to_lowercase();
        let words = text.split(|c: char| !(c.is_alphanumeric() || c == '-'));
        for word in words {
            if SELLING.contains(&word) {
                let rel = page.strip_prefix(root()).unwrap().display().to_string();
                found.push(format!("{rel}: {word}"));
            }
        }
    }
    assert!(found.is_empty(), "selling words: {found:?}");
}
