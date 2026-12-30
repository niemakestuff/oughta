use crate::common;
use common::file;

/// The README's prose paragraphs and list items, each on one line, without code blocks, tables
/// and HTML: (is a list item, text).
fn blocks(readme: &str) -> Vec<(bool, String)> {
    let mut out = Vec::new();
    let mut paragraph: Vec<&str> = Vec::new();
    let mut in_code = false;
    let flush = |paragraph: &mut Vec<&str>, out: &mut Vec<(bool, String)>| {
        if !paragraph.is_empty() {
            out.push((false, paragraph.join(" ")));
            paragraph.clear();
        }
    };
    for line in readme.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("```") {
            in_code = !in_code;
            flush(&mut paragraph, &mut out);
            continue;
        }
        if in_code {
            continue;
        }
        let item = trimmed.starts_with("- ")
            || trimmed.starts_with("* ")
            || trimmed
                .split_once(". ")
                .is_some_and(|(n, _)| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()));
        if trimmed.is_empty()
            || trimmed.starts_with('#')
            || trimmed.starts_with('|')
            || trimmed.starts_with('<')
            || item
        {
            flush(&mut paragraph, &mut out);
            if item {
                out.push((true, trimmed.to_string()));
            }
            continue;
        }
        paragraph.push(trimmed);
    }
    flush(&mut paragraph, &mut out);
    out
}

#[test]
fn readme_paragraphs_short() {
    let sample = "Intro words here.\n\n```\na b c d e f\n```\n\n| a | b |\n\n- one two\n1. three four five\n";
    assert_eq!(
        blocks(sample),
        [
            (false, "Intro words here.".to_string()),
            (true, "- one two".to_string()),
            (true, "1. three four five".to_string()),
        ]
    );
    let long: Vec<String> = blocks(&file("README.md"))
        .into_iter()
        .filter(|(item, text)| {
            let words = text.split_whitespace().count() - usize::from(*item);
            words > if *item { 30 } else { 40 }
        })
        .map(|(_, text)| text)
        .collect();
    assert!(
        long.is_empty(),
        "too long for a reader who skims: {long:#?}"
    );
}
