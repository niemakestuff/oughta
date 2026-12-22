use crate::common;
use crate::helpers::workflow::*;
use common::write;
use serde_json::Value;

#[test]
fn status_json_agent_example() {
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/app/behavior.yaml",
        "intent: The app behaves as its users and the business expect.\n\nbilling:\n  intent: Customers are charged and refunded correctly.\n\n  refund_window:\n    intent: Orders can be refunded within 30 days of delivery, and not after.\n    checked: whenever billing code changes\n",
    );
    let expected = r#"{
  "oughts": [
    { "name": "app", "kind": "abstract", "parent": null, "verdict": "UNKNOWN", "intent": "",
      "detail": "1 ought not locked yet" },
    { "name": "behavior", "kind": "abstract", "parent": "app", "verdict": "UNKNOWN",
      "intent": "The app behaves as its users and the business expect.", "detail": "1 ought not locked yet" },
    { "name": "billing", "kind": "abstract", "parent": "behavior", "verdict": "UNKNOWN",
      "intent": "Customers are charged and refunded correctly.", "detail": "1 ought not locked yet" },
    { "name": "refund_window", "kind": "concrete", "parent": "billing", "drift": "MISSING", "verdict": null,
      "intent": "Orders can be refunded within 30 days of delivery, and not after.",
      "checked": "whenever billing code changes", "needs": ["cue", "probe"], "rig_exists": false,
      "detail": "not locked yet" }
  ],
  "orphans": []
}"#;
    let expected: Value = serde_json::from_str(expected).unwrap();
    let got = status(p, &["--drift", "MISSING,STALE,MODIFIED,BROKEN"]);
    // Compared as text, so key order counts too.
    assert_eq!(
        serde_json::to_string_pretty(&got).unwrap(),
        serde_json::to_string_pretty(&expected).unwrap()
    );
}
