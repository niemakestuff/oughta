use crate::common;
use crate::helpers::rig_behaviors::*;
use common::setup;

/// A GitHub Actions workflow, and the same data as JSON.
const WORKFLOW: &str = "name: ci\non: [push]\njobs:\n  test:\n    runs-on: ubuntu-latest\n    timeout-minutes: 10\n    continue-on-error: false\n    steps:\n      - uses: actions/checkout@v4\n      - run: |\n          cargo test\n          cargo clippy\n    env: &env\n      RATIO: 0.5\n      EMPTY:\n      NOTHING: ~\n  lint:\n    env: *env\n";
const WORKFLOW_JSON: &str = r#"{"name": "ci", "on": ["push"], "jobs": {"test": {"runs-on": "ubuntu-latest", "timeout-minutes": 10, "continue-on-error": false, "steps": [{"uses": "actions/checkout@v4"}, {"run": "cargo test\ncargo clippy\n"}], "env": {"RATIO": 0.5, "EMPTY": null, "NOTHING": null}}, "lint": {"env": {"RATIO": 0.5, "EMPTY": null, "NOTHING": null}}}}"#;

/// `text` as a Starlark string literal.
fn literal(text: &str) -> String {
    serde_json::to_string(text).unwrap()
}

#[test]
fn yaml_decode_gives_json_values() {
    // The same values, in the same order, as json.decode gives for the equivalent JSON.
    let cases = [
        (WORKFLOW, WORKFLOW_JSON),
        ("1", "1"),
        ("-2.5e3", "-2500.0"),
        ("0x1F", "31"),
        ("True", "true"),
        ("hello", "\"hello\""),
        ("", "null"),
        ("---\n[a, 'b', \"c\"]\n...\n", "[\"a\", \"b\", \"c\"]"),
        // YAML 1.2: yes, no, on and off are text.
        ("[yes, no, on, off]", "[\"yes\", \"no\", \"on\", \"off\"]"),
        // A number or bool as a key is its text, as in JSON.
        (
            "200: ok\ntrue: 1\n1.5: x\n",
            "{\"200\": \"ok\", \"true\": 1, \"1.5\": \"x\"}",
        ),
        // A number with a leading zero is read differently by YAML 1.1 and 1.2: it stays text.
        ("[0644, -007, 0.5]", "[\"0644\", \"-007\", 0.5]"),
        ("!!str 1", "\"1\""),
    ];
    let mut body = String::from("    found = []\n");
    for (yaml, json) in cases {
        body.push_str(&format!(
            "    y = yaml.decode({})\n    j = json.decode({})\n    found.append(\"ok\" if y == j and json.encode(y) == json.encode(j) else \"%r != %r\" % (y, j))\n",
            literal(yaml),
            literal(json)
        ));
    }
    body.push_str("    return Verdict.Fail(\" \".join(found))");
    let dir = setup("always", &probe_rig("", &body));
    let (v, reason) = verdict(dir.path(), &[]);
    assert_eq!(v, "FAIL", "{reason}");
    assert_eq!(reason, vec!["ok"; cases.len()].join(" "));

    // Text that isn't valid YAML, or holds what JSON has no form for, is ERROR naming the line,
    // in the rig and in the text, and the rest of the function doesn't run.
    for (yaml, why) in [
        ("a: [1, 2\n", "line 1: "),
        ("a: 1\nb: {\n", "line 2: "),
        ("a: 1\na: 2\n", "line 2: duplicate mapping key `a`"),
        (
            "a: 1\n---\nb: 2\n",
            "line 3: the text holds one YAML document",
        ),
        (
            "a: 1\nb: .nan\n",
            "line 2: value `.nan` is not a finite number",
        ),
        ("a: -.inf\n", "line 1: value `-.inf` is not a finite number"),
        ("a: 1\nb: !Ref bucket\n", "line 2: unsupported tag `!Ref`"),
    ] {
        let rig = probe_rig(
            "",
            &format!(
                "    v = yaml.decode({})\n    return Verdict.Fail(\"decoded %r\" % v)",
                literal(yaml)
            ),
        );
        let dir = setup("always", &rig);
        let (v, reason) = verdict(dir.path(), &[]);
        assert_eq!(v, "ERROR", "{yaml:?}: {reason}");
        assert!(
            reason.contains("rig.star:5: yaml.decode: ")
                && reason.contains(why)
                && !reason.contains("decoded"),
            "{yaml:?}: {reason}"
        );
    }

    // The typechecker knows it: a call with something other than text, or a member yaml doesn't
    // have, makes the ought BROKEN.
    for misuse in ["yaml.decode(1)", "yaml.decode()", "yaml.encode(1)"] {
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
