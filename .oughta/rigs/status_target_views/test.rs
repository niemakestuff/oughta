use crate::helpers::spec_lock_and_status::*;

#[test]
fn status_target_views() {
    let dir = locked_project();
    let p = dir.path();
    let (code, twice, _) = run(p, &["status", "one", "one"]);
    assert_eq!(code, 0);
    let (_, once, _) = run(p, &["status", "one"]);
    assert_eq!(twice, once);
    assert_eq!(once.lines().count(), 1, "{once}");
    let (_, text, _) = run(p, &["status", "two", "top"]);
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 4, "{text}");
    let name_at = |l: &str, name: &str| {
        let at = l.find(name).unwrap();
        assert_eq!(&l[at..at + name.len()], name);
        l[..at].chars().count()
    };
    // Each target is its own view, in the order given, the target unindented.
    let base = name_at(lines[0], "two");
    assert_eq!(name_at(lines[1], "top"), base, "{text}");
    assert_eq!(name_at(lines[2], "one"), base + 2, "{text}");
    assert_eq!(name_at(lines[3], "two"), base + 2, "{text}");
    // --depth counts within each view: a target under another target doesn't show in that one's
    // view beyond its depth, in either order.
    for args in [["one", "top"], ["top", "one"]] {
        let (code, text, _) = run(p, &["status", args[0], args[1], "--depth", "0"]);
        assert_eq!(code, 0);
        let shown: Vec<&str> = text
            .lines()
            .map(|l| l.split_whitespace().nth(2).unwrap())
            .collect();
        assert_eq!(shown, args, "{text}");
    }
}
