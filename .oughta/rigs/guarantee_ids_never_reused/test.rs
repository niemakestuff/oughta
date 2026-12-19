use crate::common;
use common::file;

#[test]
fn guarantee_ids_never_reused() {
    let spec = file("oughts/tool/project/guarantees.yaml");
    let page = file("docs/reference/guarantees.md");
    let names: Vec<&str> = spec
        .lines()
        .filter_map(|l| l.strip_suffix(':'))
        .filter(|key| {
            let b = key.as_bytes();
            b.len() > 4
                && b[0] == b'g'
                && b[1].is_ascii_digit()
                && b[2].is_ascii_digit()
                && b[3] == b'_'
        })
        .collect();
    let mut ids: Vec<&str> = names.iter().map(|n| &n[..3]).collect();
    ids.sort();
    let count = ids.len();
    ids.dedup();
    assert_eq!(ids.len(), count, "a guarantee ID is used twice: {names:?}");
    // One row per guarantee, under its own ID, and no other row.
    let rows: Vec<(String, String)> = page
        .lines()
        .filter_map(|l| {
            let cells: Vec<&str> = l.split('|').map(str::trim).collect();
            let id = cells.get(1)?;
            let ought = cells.get(2)?;
            (id.starts_with('G') && id[1..].chars().all(|c| c.is_ascii_digit()))
                .then(|| (id.to_string(), ought.trim_matches('`').to_string()))
        })
        .collect();
    assert_eq!(rows.len(), names.len(), "{rows:?}");
    for name in &names {
        let id = format!("G{}", name[1..3].parse::<u32>().unwrap());
        assert!(
            rows.iter().any(|(i, o)| *i == id && o == name),
            "docs/reference/guarantees.md has no row {id} for {name}"
        );
    }
    for retired in ["G13", "G23"] {
        assert!(
            !rows.iter().any(|(i, _)| i == retired),
            "{retired} is retired"
        );
    }
}
