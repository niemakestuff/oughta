use super::*;

#[test]
fn ages_in_largest_whole_unit() {
    let now = jiff::Timestamp::now();
    let before = |secs: i64| ago(&(now - jiff::SignedDuration::from_secs(secs)));
    assert_eq!(before(0), "0s ago");
    assert_eq!(before(59), "59s ago");
    assert_eq!(before(60), "1m ago");
    assert_eq!(before(3599), "59m ago");
    assert_eq!(before(3600), "1h ago");
    assert_eq!(before(86399), "23h ago");
    assert_eq!(before(86400), "1d ago");
    assert_eq!(before(10 * 86400 + 86399), "10d ago");
    // Rounded down from the exact time, whatever the fractions of a second.
    let at = |ms: i64| jiff::Timestamp::from_millisecond(ms).unwrap();
    for (now, then, expected) in [
        (100_300, 40_800, "59s ago"),
        (100_999, 41_000, "59s ago"),
        (3_700_100, 100_500, "59m ago"),
        (86_400_200, 200_201, "23h ago"),
        (172_800_000, 86_400_001, "23h ago"),
        (100_000, 100_500, "0s ago"),
    ] {
        assert_eq!(age(at(now), at(then)), expected, "{now} {then}");
    }
}
