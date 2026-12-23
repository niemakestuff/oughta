use crate::helpers::cookbook::*;

#[test]
fn cookbook_real_probes_fail_on_a_broken_subject() {
    // invoking: an empty Usage section, then no README.md.
    let (_d, r) = fresh("invoking");
    std::fs::write(
        r.join("README.md"),
        "# Example project\n\n## Usage\n\n## License\n\nMIT\n",
    )
    .unwrap();
    let (v, reason) = verdict(&r, "readme_has_usage", &[]);
    assert_eq!(
        (v.as_str(), reason.as_str()),
        ("FAIL", "the Usage section of README.md is empty")
    );
    std::fs::remove_file(r.join("README.md")).unwrap();
    let (v, reason) = verdict(&r, "readme_has_usage", &[]);
    assert_eq!(
        (v.as_str(), reason.as_str()),
        ("FAIL", "README.md is missing")
    );
    // native_tests: a failing test, then no tests at all.
    let (_d, r) = fresh("native_tests");
    let lib = r.join("services/api/src/lib.rs");
    let text = std::fs::read_to_string(&lib).unwrap();
    std::fs::write(
        &lib,
        text.replace(
            "assert_eq!(total_in_cents(&[1000], 15), 850)",
            "assert_eq!(total_in_cents(&[1000], 15), 851)",
        ),
    )
    .unwrap();
    let (v, reason) = verdict(&r, "api_unit_tests", &[]);
    assert_eq!(v, "FAIL", "{reason}");
    assert!(reason.contains("applies_discount"), "{reason}");
    std::fs::write(&lib, &text[..text.find("#[cfg(test)]").unwrap()]).unwrap();
    let (v, reason) = verdict(&r, "api_unit_tests", &[]);
    assert_eq!(
        (v.as_str(), reason.as_str()),
        ("FAIL", "services/api has no tests")
    );
    // cli: words with non-ASCII letters not counted, so only the accents sample is wrong.
    let (_d, r) = fresh("cli");
    let main = r.join("src/main.rs");
    let text = std::fs::read_to_string(&main).unwrap();
    std::fs::write(
        &main,
        text.replace(
            "split_whitespace().count()",
            "split_whitespace().filter(|w| w.is_ascii()).count()",
        ),
    )
    .unwrap();
    let (v, reason) = verdict(&r, "counts_words", &[]);
    assert_eq!(v, "FAIL", "{reason}");
    assert!(reason.contains("accents.txt: printed"), "{reason}");
    assert!(
        !reason.contains("two_lines.txt") && !reason.contains("empty.txt"),
        "{reason}"
    );
    // rust_code: day 30 refused, then the function renamed.
    let (_d, r) = fresh("rust_code");
    let lib = r.join("src/lib.rs");
    let text = std::fs::read_to_string(&lib).unwrap();
    std::fs::write(&lib, text.replace("<= 30", "< 30")).unwrap();
    let (v, reason) = verdict(&r, "refund_window", &[]);
    assert_eq!(
        (v.as_str(), reason.as_str()),
        ("FAIL", "failing: day_30_can_be_refunded")
    );
    std::fs::write(
        &lib,
        text.replace("fn refund_allowed", "fn refund_permitted"),
    )
    .unwrap();
    let (v, reason) = verdict(&r, "refund_window", &[]);
    assert_eq!(v, "FAIL", "{reason}");
    assert!(
        reason.starts_with("the test doesn't compile against the crate: error"),
        "{reason}"
    );
}
