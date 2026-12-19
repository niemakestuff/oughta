/// Every error code used in the source has a `help` page, and every page has a code.
#[test]
fn every_error_code_has_a_help_page() {
    let mut used = std::collections::BTreeSet::new();
    for entry in walk(std::path::Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/src"
    ))) {
        let text = std::fs::read_to_string(&entry).unwrap();
        let bytes = text.as_bytes();
        for i in 0..bytes.len().saturating_sub(5) {
            if bytes[i] == b'"'
                && bytes[i + 1] == b'E'
                && bytes[i + 2..i + 6].iter().all(u8::is_ascii_digit)
                && bytes[i + 6] == b':'
            {
                used.insert(text[i + 1..i + 6].to_string());
            }
        }
    }
    let pages: std::collections::BTreeSet<String> =
        crate::help::error_codes().into_iter().collect();
    let missing: Vec<_> = used.difference(&pages).collect();
    assert!(missing.is_empty(), "codes without a help page: {missing:?}");
    let unused: Vec<_> = pages.difference(&used).collect();
    assert!(unused.is_empty(), "help pages for unused codes: {unused:?}");
}

fn walk(dir: &std::path::Path) -> Vec<std::path::PathBuf> {
    let mut files = Vec::new();
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            files.extend(walk(&path));
        } else if path.extension().is_some_and(|e| e == "rs") {
            files.push(path);
        }
    }
    files
}
