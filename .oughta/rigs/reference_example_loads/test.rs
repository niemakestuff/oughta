use crate::common;
use common::oughta;

#[test]
fn reference_example_loads_and_lists_every_ought() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/reference");
    let out = oughta(&root).arg("status").output().unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = String::from_utf8(out.stdout).unwrap();
    // Every ought in the example's files: its directories, its files and each key whose value is
    // a map (a key alone on its line), so an ought added to the example is expected too.
    fn oughts_in(dir: &std::path::Path, names: &mut Vec<String>) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            let stem = path.file_stem().unwrap().to_str().unwrap().to_string();
            if path.is_dir() {
                names.push(stem);
                oughts_in(&path, names);
            } else if path.extension().is_some_and(|e| e == "yaml") {
                names.push(stem);
                for line in std::fs::read_to_string(&path).unwrap().lines() {
                    if let Some(key) = line.trim().strip_suffix(':')
                        && !key.is_empty()
                        && key
                            .bytes()
                            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
                    {
                        names.push(key.to_string());
                    }
                }
            }
        }
    }
    let mut expected = Vec::new();
    oughts_in(&root.join("oughts"), &mut expected);
    expected.sort();
    let mut shown: Vec<String> = text
        .lines()
        .map(|l| l.split_whitespace().nth(2).unwrap().to_string())
        .collect();
    shown.sort();
    assert_eq!(shown, expected, "{text}");
}
