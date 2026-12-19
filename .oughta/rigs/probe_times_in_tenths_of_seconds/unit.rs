use super::*;

#[test]
fn probe_times_in_tenths_of_seconds() {
    assert_eq!(seconds(0), "0.0s");
    assert_eq!(seconds(40), "0.0s");
    assert_eq!(seconds(60), "0.1s");
    assert_eq!(seconds(1234), "1.2s");
    assert_eq!(seconds(1260), "1.3s");
    assert_eq!(seconds(61_000), "61.0s");
    // Halves round up, whether or not a float can hold them exactly.
    for (ms, shown) in [
        (50, "0.1s"),
        (150, "0.2s"),
        (250, "0.3s"),
        (350, "0.4s"),
        (1250, "1.3s"),
        (149, "0.1s"),
        (u64::MAX, "18446744073709551.6s"),
    ] {
        assert_eq!(seconds(ms), shown, "{ms}");
    }
}
