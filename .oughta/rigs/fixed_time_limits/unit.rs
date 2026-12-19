use super::*;

#[test]
fn time_limits_match_the_contract() {
    assert_eq!(CUE_TIMEOUT, Duration::from_secs(1));
    assert_eq!(DRILL_TIMEOUT, Duration::from_secs(5));
    assert_eq!(builder::DEFAULT_PROBE_TIMEOUT_MS, 60_000);
}
