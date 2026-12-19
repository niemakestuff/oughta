use crate::common;
use crate::helpers::spec_lock_and_status::*;

#[test]
fn spec_e0315_link_checked_out_as_a_file() {
    let dir = locked_project();
    let p = dir.path();
    std::fs::create_dir(p.join("elsewhere")).unwrap();
    // Files that aren't a link's placeholder are read as before: a line break, a name that can't
    // be an ought or a folder of them, a path that doesn't exist, no content.
    placeholder(p, "oughts/ends_in_a_line_break", "../elsewhere\n");
    placeholder(p, "oughts/two_lines", "../elsewhere\n../elsewhere");
    placeholder(p, "oughts/README.md", "../elsewhere");
    placeholder(p, "oughts/.#top", "../elsewhere");
    placeholder(p, "oughts/notes", "../nowhere");
    placeholder(p, "oughts/plain_words", "see the docs");
    placeholder(p, "oughts/empty", "");
    let (code, out, err) = run(p, &["status"]);
    assert_eq!(code, 0, "{out}{err}");
    assert_eq!(names(p), ["top", "one", "two"]);
    // The message names the file and the path, and says how to get the link back.
    placeholder(p, "oughts/linked", "../elsewhere");
    let (code, _, err) = run(p, &["status"]);
    assert_eq!(code, 2);
    assert_eq!(
        err.trim_end(),
        "E0315: oughts/linked: a symbolic link checked out as a plain file: it holds only the path `../elsewhere`, so the spec would miss what it links to. Turn on links with `git config core.symlinks true` (on Windows, also Developer Mode or git run as administrator), then run `git checkout -- oughts/linked` from the project root"
    );
    std::fs::remove_file(p.join("oughts/linked")).unwrap();
    // Named like an ought file in any capitals, or as a `.yml` file, it's a link all the same.
    for name in ["Linked.YAML", "linked.yml"] {
        let rel = format!("oughts/{name}");
        placeholder(p, &rel, "../elsewhere");
        let (code, _, err) = run(p, &["status"]);
        assert_eq!(code, 2, "{name}");
        assert!(err.starts_with(&format!("E0315: {rel}: ")), "{err}");
        std::fs::remove_file(p.join(&rel)).unwrap();
    }
    // `oughta init` says the same of `oughts` itself.
    let dir = common::project();
    let p = dir.path();
    std::fs::rename(p.join("oughts"), p.join("elsewhere")).unwrap();
    placeholder(p, "oughts", "elsewhere");
    let (code, _, err) = run(p, &["init"]);
    assert_eq!(code, 2);
    assert!(err.starts_with("E0315: oughts: "), "{err}");
}
