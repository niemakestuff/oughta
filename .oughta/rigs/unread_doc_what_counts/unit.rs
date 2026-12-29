use super::*;

fn project_with(files: &[&str]) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    for f in files {
        let path = dir.path().join(f);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, "text").unwrap();
    }
    dir
}

/// `unread` with these sources.
fn unread_by(root: &Path, intent: &str, sources: &[String]) -> Vec<String> {
    unread(root, intent, || sources.to_vec())
}

const INTENT: &str = "Every example in README.md and docs/api.md runs and prints what it shows.";

#[test]
fn a_doc_the_rig_reads_gives_no_note() {
    let dir = project_with(&["README.md", "docs/api.md"]);
    let rig = "README = \"README.md\"\nAPI = \"docs/api.md\"\n".to_string();
    assert!(unread_by(dir.path(), INTENT, &[rig]).is_empty());
    // A rig that lists the folder reads its files.
    let rig = "ctx.list_files(\"docs\")\nctx.read_file('README.md')\n".to_string();
    assert!(unread_by(dir.path(), INTENT, &[rig]).is_empty());
    let rig = "ctx.list_files('docs/')\nctx.read_file('README.md')\n".to_string();
    assert!(unread_by(dir.path(), INTENT, &[rig]).is_empty());
    // A script in the rig folder, in another case and with Windows separators.
    let script = "open(r'docs\\api.md')\nopen('readme.md')\n".to_string();
    assert!(unread_by(dir.path(), INTENT, &[String::new(), script]).is_empty());
}

#[test]
fn a_doc_the_rig_never_reads_gives_a_note() {
    let dir = project_with(&["README.md", "docs/api.md"]);
    let rig = "ctx.run_command([\"python\", \"app.py\", \"--total\"])\n".to_string();
    assert_eq!(
        unread_by(dir.path(), INTENT, std::slice::from_ref(&rig)),
        ["README.md", "docs/api.md"]
    );
    let rig = rig + "ctx.read_file(\"README.md\")\n";
    assert_eq!(unread_by(dir.path(), INTENT, &[rig]), ["docs/api.md"]);
    // A folder named unquoted, or a folder that doesn't hold it, isn't a read.
    let rig = "# reads docs and api.md\nctx.list_files(\"doc\")\n".to_string();
    assert_eq!(
        unread_by(dir.path(), INTENT, &[rig]),
        ["README.md", "docs/api.md"]
    );
    // Named twice, noted once.
    let intent = "README.md shows the total; ./README.md shows it once.";
    assert_eq!(
        unread_by(dir.path(), intent, &[String::new()]),
        ["README.md"]
    );
    assert_eq!(
        advice("README.md"),
        "note: the intent names README.md, but the rig never reads it. An ought about what a file says reads that file (`oughta help agents`, \"The spec is the source of truth\")."
    );
}

#[test]
fn a_doc_named_in_another_case_counts_on_every_file_system() {
    let dir = project_with(&["README.md", "docs/api.md"]);
    let intent = "Every example in readme.md and DOCS/API.MD runs.";
    assert_eq!(
        unread_by(dir.path(), intent, &[String::new()]),
        ["readme.md", "DOCS/API.MD"]
    );
    let rig = "ctx.read_file(\"README.md\")\nctx.read_file(\"docs/api.md\")\n".to_string();
    assert!(unread_by(dir.path(), intent, &[rig]).is_empty());
    // A folder in another case that doesn't hold it, or a folder named as a file: not a doc.
    let intent = "DOCS/README.md and docs.md/x.md say so.";
    assert!(unread_by(dir.path(), intent, &[String::new()]).is_empty());
}

#[test]
fn a_missing_doc_gives_no_note() {
    let dir = project_with(&["README.md"]);
    assert_eq!(
        unread_by(dir.path(), INTENT, &[String::new()]),
        ["README.md"]
    );
    let dir = project_with(&[]);
    assert!(unread_by(dir.path(), INTENT, &[String::new()]).is_empty());
    // A path outside the project isn't the project's doc.
    let dir = project_with(&["README.md"]);
    let intent = "../README.md and /README.md say so.";
    assert!(unread_by(dir.path(), intent, &[String::new()]).is_empty());
}

#[test]
fn only_docs_count() {
    let dir = project_with(&[
        "app.py",
        "src/main.rs",
        "notes.txt",
        "guide.rst",
        "oughts/x.md",
        ".oughta/y.md",
    ]);
    let intent = "app.py and src/main.rs keep one parser; oughts/x.md, .oughta/y.md, ./notes.txt, guide.rst.";
    assert_eq!(
        unread_by(dir.path(), intent, &[String::new()]),
        ["notes.txt", "guide.rst"]
    );
    let intent = "app.py and src/main.rs keep one parser, as .md files say.";
    assert!(unread_by(dir.path(), intent, &[String::new()]).is_empty());
    // With no doc named, the rig's sources aren't read.
    let no_sources = || -> Vec<String> { panic!("read the rig's sources") };
    assert!(unread(dir.path(), intent, no_sources).is_empty());
}

#[test]
fn rig_sources_hold_the_rig_shared_files_it_names_and_loaded_rigs() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let write = |rel: &str, text: &str| {
        let path = root.join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    };
    write(
        ".oughta/rigs/one/rig.star",
        "load(\"shared:docs.star\", \"PAGE\")\n",
    );
    write(".oughta/rigs/one/state/last.json", "README.md");
    write(
        ".oughta/shared/docs.star",
        "PAGE = \"docs/api.md\"\n# see pages.txt\n",
    );
    write(".oughta/shared/pages.txt", "guide.md\n");
    write(".oughta/shared/other.star", "OTHER = \"other.md\"\n");
    write(".oughta/rigs/two/rig.star", "TWO = \"two.md\"\n");
    let project = Project::at(root.to_path_buf());
    let ignores = Ignores::new(root);
    let rigs: BTreeSet<String> = ["one".to_string(), "two".to_string()].into();
    let all = rig_sources(&project, &ignores, &rigs).join("\n");
    for read in ["docs/api.md", "guide.md", "two.md"] {
        assert!(all.contains(read), "{read}: {all}");
    }
    // Not state/, nor a shared file no source names.
    for unread in ["README.md", "other.md"] {
        assert!(!all.contains(unread), "{unread}: {all}");
    }
}
