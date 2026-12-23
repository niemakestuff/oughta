use crate::common;
use crate::helpers::spec_tree::*;
use common::{drift_of, lock, oughta, status_json, write};
use serde_json::Value;

#[test]
fn reference_example_shape() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path();
    copy_dir(&reference(), p);
    // The layout on disk, which the status fields can't tell: directories, files, and billing
    // as an abstract ought with no `checked` inside behavior.yaml.
    let oughts = p.join("oughts");
    for folder in ["app", "infra", "company", "home"] {
        assert!(oughts.join(folder).is_dir(), "{folder}");
    }
    assert!(oughts.join("meta.yaml").is_file());
    let behavior = std::fs::read_to_string(oughts.join("app/behavior.yaml")).unwrap();
    let billing: Vec<&str> = behavior
        .lines()
        .skip_while(|l| *l != "billing:")
        .skip(1)
        .take_while(|l| l.is_empty() || l.starts_with(' '))
        .collect();
    assert!(
        billing.iter().any(|l| l.starts_with("  intent:")),
        "{behavior}"
    );
    assert!(
        !billing.iter().any(|l| l.starts_with("  checked:")),
        "{behavior}"
    );
    let s = status_json(p);
    let tree = [
        ("app", "abstract", None),
        ("architecture", "abstract", Some("app")),
        (
            "domain_has_no_framework_imports",
            "concrete",
            Some("architecture"),
        ),
        ("no_secrets_in_repo", "concrete", Some("architecture")),
        ("behavior", "abstract", Some("app")),
        ("api_unit_tests", "concrete", Some("behavior")),
        ("login_rate_limited", "concrete", Some("behavior")),
        ("billing", "abstract", Some("behavior")),
        ("refund_window", "concrete", Some("billing")),
        ("export_csv", "concrete", Some("billing")),
        ("infra", "abstract", None),
        ("servers", "abstract", Some("infra")),
        ("backups_fresh", "concrete", Some("servers")),
        ("disk_has_room", "concrete", Some("servers")),
        ("tls_cert_valid", "concrete", Some("servers")),
        ("company", "abstract", None),
        ("compliance", "abstract", Some("company")),
        (
            "processing_records_reviewed",
            "concrete",
            Some("compliance"),
        ),
        (
            "breaches_reported_within_72_hours",
            "concrete",
            Some("compliance"),
        ),
        ("erasure_requests_answered", "concrete", Some("compliance")),
        ("team", "abstract", Some("company")),
        ("retrospective_every_sprint", "concrete", Some("team")),
        ("work_in_progress_limited", "concrete", Some("team")),
        ("home", "abstract", None),
        ("greenhouse", "abstract", Some("home")),
        ("greenhouse_humidity", "concrete", Some("greenhouse")),
        ("greenhouse_not_freezing", "concrete", Some("greenhouse")),
        ("household", "abstract", Some("home")),
        ("groceries_restocked", "concrete", Some("household")),
        ("room_cleaned", "concrete", Some("household")),
        ("bills_paid_on_time", "concrete", Some("household")),
        ("meta", "abstract", None),
        ("every_probe_can_fail", "concrete", Some("meta")),
        ("nothing_rots", "concrete", Some("meta")),
    ];
    assert_eq!(s.len(), tree.len() + 1, "{s:?}");
    for (name, kind, parent) in tree {
        assert_eq!(s[name]["kind"], kind, "{name}");
        assert_eq!(
            s[name]["parent"],
            parent.map_or(Value::Null, Value::from),
            "{name}"
        );
    }
    assert_eq!(s["api_unit_tests"]["checked"], "always");
    assert_eq!(s["api_unit_tests"]["needs"], serde_json::json!(["probe"]));
    assert_eq!(s["export_csv"]["drift"], "WIP");
    assert!(
        s["export_csv"].get("needs").is_none(),
        "WIP oughts get no needs"
    );
    // `oughta run app` selects every concrete ought under app/ (WIP ones aren't read).
    let out = oughta(p)
        .args(["run", "app", "--format", "json"])
        .output()
        .unwrap();
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    let mut names: Vec<&str> = v["oughts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["name"].as_str().unwrap())
        .collect();
    names.sort();
    assert_eq!(
        names,
        [
            "api_unit_tests",
            "domain_has_no_framework_imports",
            "login_rate_limited",
            "no_secrets_in_repo",
            "refund_window"
        ]
    );
    // billing's derived verdict leaves the WIP export_csv out.
    write(
        p,
        ".oughta/rigs/refund_window/rig.star",
        "def cue(ctx: CueContext) -> bool:\n    return True\n\ndef probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().cue(cue).probe(probe)\n",
    );
    assert_eq!(lock(p, &["refund_window"]).0, 0);
    oughta(p).args(["run", "billing"]).assert().success();
    let billing = entries(p, &["billing"]);
    assert_eq!(billing[0]["name"], "billing");
    assert_eq!(billing[0]["verdict"], "PASS", "{billing:?}");
    assert_eq!(drift_of(p, "export_csv"), "WIP");
}
