use crate::helpers::cookbook::*;

#[test]
fn slow_ought_recipe_checks_links() {
    let (_d, r) = fresh("slow_ought");
    let ok = "200 OK";
    let base = http_server(vec![
        ("/ok", ok, "", ""),
        ("/old", "301 Moved Permanently", "Location: /ok\r\n", ""),
    ]);
    let links = |urls: &[String]| {
        std::fs::write(
            r.join("docs/links.txt"),
            format!("# One URL per line.\n{}\n", urls.join("\n")),
        )
        .unwrap();
        verdict(&r, "external_links_answer", &[])
    };
    let good = [format!("{base}/ok"), format!("{base}/old")];
    assert_eq!(links(&good).0, "PASS");
    let gone = format!("{base}/gone");
    let (v, reason) = links(&[good[0].clone(), gone.clone()]);
    assert_eq!(
        (v.as_str(), reason),
        ("FAIL", format!("broken: {gone} (404)"))
    );
    let down = [closed_url(), closed_url()];
    assert_eq!(
        links(&down),
        (
            "UNKNOWN".to_string(),
            "no URL answered: network down?".to_string()
        )
    );
    assert_eq!(
        links(&[]),
        (
            "FAIL".to_string(),
            "docs/links.txt lists no URL".to_string()
        )
    );
}
