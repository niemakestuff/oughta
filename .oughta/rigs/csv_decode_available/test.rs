use crate::common;
use crate::helpers::rig_behaviors::*;
use common::setup;

/// `text` as a Starlark string literal.
fn literal(text: &str) -> String {
    serde_json::to_string(text).unwrap()
}

#[test]
fn csv_decode_gives_rows_of_strings() {
    // Each text and its rows, as JSON.
    let cases = [
        ("name,age\nAda,36\n", r#"[["name", "age"], ["Ada", "36"]]"#),
        // CRLF or LF, and the last line end adds no row, with or without one.
        ("a,b\r\nc,d\r\n", r#"[["a", "b"], ["c", "d"]]"#),
        ("a,b\r\nc,d", r#"[["a", "b"], ["c", "d"]]"#),
        ("a,b\nc,d", r#"[["a", "b"], ["c", "d"]]"#),
        // Empty text has no rows; an empty line is a row with one empty field.
        ("", "[]"),
        ("\n", r#"[[""]]"#),
        ("a\n\nb\n", r#"[["a"], [""], ["b"]]"#),
        ("a,b\n\n", r#"[["a", "b"], [""]]"#),
        (",,\n", r#"[["", "", ""]]"#),
        // Quoted fields hold commas, quotes written twice and line ends, kept as written.
        (
            "\"x, y\",\"say \"\"hi\"\"\",\"two\nlines\"\n",
            r#"[["x, y", "say \"hi\"", "two\nlines"]]"#,
        ),
        ("\"a\r\nb\",c\r\n", r#"[["a\r\nb", "c"]]"#),
        ("\"\",x\n", r#"[["", "x"]]"#),
        ("\"a\"\n\"\"", r#"[["a"], [""]]"#),
        // Spaces are part of a field; rows can differ in length; nothing is converted.
        (" a , b \n", r#"[[" a ", " b "]]"#),
        ("a,b\nc\n", r#"[["a", "b"], ["c"]]"#),
        ("1,2.5,true,\n", r#"[["1", "2.5", "true", ""]]"#),
        ("é,日本\n", r#"[["é", "日本"]]"#),
        // A byte order mark at the start is dropped: the first header is `id`.
        ("\u{feff}id,v\n1,2\n", r#"[["id", "v"], ["1", "2"]]"#),
    ];
    let mut body = String::from("    found = []\n");
    for (csv, json) in cases {
        body.push_str(&format!(
            "    c = csv.decode({})\n    j = json.decode({})\n    found.append(\"ok\" if c == j else \"%r != %r\" % (c, j))\n",
            literal(csv),
            literal(json)
        ));
    }
    body.push_str("    return Verdict.Fail(\" \".join(found))");
    let dir = setup("always", &probe_rig("", &body));
    let (v, reason) = verdict(dir.path(), &[]);
    assert_eq!(v, "FAIL", "{reason}");
    assert_eq!(reason, vec!["ok"; cases.len()].join(" "));

    // Malformed text is ERROR naming the line, in the rig and in the text, and the rest of the
    // function doesn't run.
    for (csv, why) in [
        (
            "a,b\n\"c,d\n",
            "line 2: a quoted field starting on this line is never closed",
        ),
        (
            "a\nb\nc\nd,\"e",
            "line 4: a quoted field starting on this line is never closed",
        ),
        (
            "a,b\nc,d\"e\n",
            "line 2: a quote in a field that doesn't start with one",
        ),
        (
            "a, \"b\"\n",
            "line 1: a quote in a field that doesn't start with one",
        ),
        (
            "a,\"b\"c\n",
            "line 1: `c` after the closing quote of a field",
        ),
        (
            "x\r\n\"a\r\nb\" \r\n",
            "line 3: ` ` after the closing quote of a field",
        ),
    ] {
        let rig = probe_rig(
            "",
            &format!(
                "    v = csv.decode({})\n    return Verdict.Fail(\"decoded %r\" % v)",
                literal(csv)
            ),
        );
        let dir = setup("always", &rig);
        let (v, reason) = verdict(dir.path(), &[]);
        assert_eq!(v, "ERROR", "{csv:?}: {reason}");
        assert!(
            reason.contains("rig.star:5: csv.decode: ")
                && reason.contains(why)
                && !reason.contains("decoded"),
            "{csv:?}: {reason}"
        );
    }

    // The typechecker knows it: a call with something other than text, a member csv doesn't
    // have, or a field used as a number makes the ought BROKEN.
    for misuse in [
        "csv.decode(1)",
        "csv.decode()",
        "csv.encode(1)",
        "abs(csv.decode(\"1\")[0][0])",
    ] {
        assert_broken(
            "always",
            &probe_rig(
                "",
                &format!("    v = {misuse}\n    return Verdict.Fail(str(v))"),
            ),
            "BROKEN",
        );
    }
}
