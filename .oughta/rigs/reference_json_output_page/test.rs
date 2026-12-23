use crate::common;
use crate::helpers::init_cli_and_guides::help;
use crate::helpers::run_behaviors::{DRILL_ERROR_RIG, DRILL_RIG, project, spec};
use common::{PASSING_RIG, json, lock, write};
use serde_json::Value;
use std::collections::BTreeSet;

/// Every field in `v`, by path: `oughts`, `oughts[].name`, `error.code`.
fn fields(v: &Value, path: &str, out: &mut BTreeSet<String>) {
    match v {
        Value::Object(map) => {
            for (key, x) in map {
                let p = if path.is_empty() {
                    key.clone()
                } else {
                    format!("{path}.{key}")
                };
                out.insert(p.clone());
                fields(x, &p, out);
            }
        }
        Value::Array(items) => {
            for x in items {
                fields(x, &format!("{path}[]"), out);
            }
        }
        _ => {}
    }
}

/// The fields the page's tables list under the heading `## {section}`.
fn listed(page: &str, section: &str) -> BTreeSet<String> {
    let start = page
        .find(&format!("\n## {section}\n"))
        .unwrap_or_else(|| panic!("no section {section}"));
    let text = &page[start + 1..];
    let text = &text[..text[1..].find("\n## ").map_or(text.len(), |e| e + 1)];
    text.lines()
        .filter_map(|l| l.strip_prefix("| `"))
        .map(|l| l.split('`').next().unwrap().to_string())
        .collect()
}

#[test]
fn reference_json_output_page() {
    let page = help("reference/json-output");
    // A project with every kind of row and entry: p passes, c fails and is then skipped by its
    // cue, m is missing, df and de have drill probes that mismatch and fail, gone is an orphan.
    let cue = "def cue(ctx: CueContext) -> bool:\n    return ctx.previous_reading == None\n\ndef probe(ctx: ProbeContext) -> Verdict:\n    print(\"looked\")\n    return Verdict.Fail(\"bad\")\n\ndef main() -> Rig:\n    return Rig().cue(cue).probe(probe)\n";
    let dir = project(
        &spec(
            &[
                ("p", "always"),
                ("c", "whenever it changes"),
                ("m", "always"),
                ("df", "always"),
                ("de", "always"),
            ],
            "",
        ),
        &[
            ("p", PASSING_RIG),
            ("c", cue),
            ("df", DRILL_RIG),
            ("de", DRILL_ERROR_RIG),
        ],
    );
    let p = dir.path();
    let (code, out) = lock(p, &["p", "c"]);
    assert_eq!(code, 0, "{out}");
    write(p, ".oughta/rigs/gone/rig.star", PASSING_RIG);

    let mut printed = BTreeSet::new();
    for args in [&["run"][..], &["run"], &["drill", "--drift", "MISSING"]] {
        fields(&json(p, args).1, "", &mut printed);
    }
    assert_eq!(printed, listed(&page, "run and drill"), "run and drill");

    let mut printed = BTreeSet::new();
    fields(&json(p, &["status"]).1, "", &mut printed);
    assert_eq!(printed, listed(&page, "status"), "status");

    let mut printed = BTreeSet::new();
    fields(&json(p, &["history"]).1, "", &mut printed);
    fields(&json(p, &["history", "--stats"]).1, "", &mut printed);
    assert_eq!(printed, listed(&page, "history"), "history");

    write(p, "oughts/bad.yaml", "a: [\n");
    let (code, error) = json(p, &["status"]);
    assert_eq!(code, 2, "{error}");
    let mut printed = BTreeSet::new();
    fields(&error, "", &mut printed);
    assert_eq!(printed, listed(&page, "Errors"), "errors");
}
