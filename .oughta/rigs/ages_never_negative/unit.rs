use super::*;

#[test]
fn ages_never_negative() {
    let now = jiff::Timestamp::now();
    for secs in [1, 30, 3600, 10 * 86400] {
        assert_eq!(
            ago(&(now + jiff::SignedDuration::from_secs(secs))),
            "0s ago"
        );
    }
}
