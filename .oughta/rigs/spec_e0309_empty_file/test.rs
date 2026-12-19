use crate::helpers::spec_behaviors::*;

#[test]
fn spec_e0309_empty_file() {
    for text in [
        "",
        "   \n\t\n",
        "# only a comment\n",
        "---\n# notes\n\n---\n",
        // With a UTF-8 byte order mark, as some Windows editors save files.
        "\u{feff}",
        "\u{feff}# only a comment\n",
        "...\n",
        "---\n...\n",
        // A comment on a marker's line.
        "--- # notes\n",
        "---\n...\t# end\n",
    ] {
        let err = file_error(text);
        assert_eq!(
            err,
            "E0309: oughts/a.yaml: the file is empty; a spec file holds an ought: at least an `intent`",
            "{text:?}"
        );
    }
}
