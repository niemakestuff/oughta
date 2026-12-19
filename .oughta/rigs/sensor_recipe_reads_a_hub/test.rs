use crate::helpers::cookbook::*;

#[test]
fn sensor_recipe_reads_a_hub() {
    let base = http_server(vec![
        ("/ok/api/humidity", "200 OK", "", "{\"humidity\": 71.5}"),
        ("/wet/api/humidity", "200 OK", "", "{\"humidity\": 84.2}"),
        (
            "/offline/api/humidity",
            "200 OK",
            "",
            "{\"humidity\": null}",
        ),
        ("/busy/api/humidity", "503 Service Unavailable", "", "busy"),
    ]);
    let (_d, r) = fresh("sensor");
    let read = |hub: &str| verdict(&r, "greenhouse_humidity", &[("SENSOR_HUB", hub)]);
    assert_eq!(read(&format!("{base}/ok")).0, "PASS");
    assert_eq!(
        read(&format!("{base}/wet")),
        (
            "FAIL".to_string(),
            "humidity is 84.2%, allowed 60% to 80%".to_string()
        )
    );
    assert_eq!(
        read(&format!("{base}/offline")),
        (
            "UNKNOWN".to_string(),
            "the hub has no humidity reading: sensor offline".to_string()
        )
    );
    let (v, reason) = read(&format!("{base}/busy"));
    assert_eq!(v, "UNKNOWN", "{reason}");
    assert!(
        reason.starts_with("sensor hub unreachable (curl exit code 22)"),
        "{reason}"
    );
    let (v, reason) = read(&closed_url());
    assert_eq!(v, "UNKNOWN", "{reason}");
    assert!(reason.starts_with("sensor hub unreachable"), "{reason}");
    // SENSOR_HUB is required.
    let (_, rows) = read_rows(&r, &["--skip-cue"], &[], &["SENSOR_HUB"]);
    let (v, reason) = &rows["greenhouse_humidity"];
    assert_eq!(v, "ERROR", "{reason}");
    assert!(reason.contains("SENSOR_HUB"), "{reason}");
}
