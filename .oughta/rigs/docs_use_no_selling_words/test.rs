use crate::common;
use common::{markdown_files, root};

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

/// The selling words in `text`, in any letter case, also as part of a hyphenated word
/// ("blazing-fast").
fn selling_words(text: &str) -> Vec<String> {
    text.to_lowercase()
        .split(|c: char| !(c.is_alphanumeric() || c == '-'))
        .filter(|word| {
            SELLING.contains(word) || word.split('-').any(|part| SELLING.contains(&part))
        })
        .map(str::to_string)
        .collect()
}

#[test]
fn docs_use_no_selling_words() {
    // The check matches what it should.
    assert_eq!(
        selling_words("Blazing-fast and robust-by-default, state-of-the-art."),
        ["blazing-fast", "robust-by-default", "state-of-the-art"]
    );
    assert!(selling_words("a fast, plain tool").is_empty());
    let mut pages = vec![root().join("README.md")];
    markdown_files(&root().join("docs"), &mut pages);
    let mut found = Vec::new();
    for page in pages {
        let text = std::fs::read_to_string(&page).unwrap();
        for word in selling_words(&text) {
            let rel = page.strip_prefix(root()).unwrap().display().to_string();
            found.push(format!("{rel}: {word}"));
        }
    }
    assert!(found.is_empty(), "selling words: {found:?}");
}
