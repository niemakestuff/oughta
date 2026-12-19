use crate::helpers::design_and_mechanisms::*;

#[test]
fn current_time_follows_tz() {
    let rig = probe_rig(
        "",
        "    t = ctx.current_time\n    return Verdict.Fail(\"%d %d %s\" % (t.unix_time_in_ms, t.hour_of_day, t.date_iso))",
    );
    let dir = locked(&[("x", "always", &rig)]);
    let p = dir.path();
    for (tz, offset_h) in [("UTC", 0), ("Asia/Tokyo", 9), ("UTC-9", 9), ("UTC+5", -5)] {
        let reason = verdict(p, "x", &["run"], &[("TZ", tz)]).1;
        let parts: Vec<&str> = reason.split(' ').collect();
        let ms: i64 = parts[0].parse().unwrap();
        let local = jiff::Timestamp::from_millisecond(ms).unwrap()
            + jiff::SignedDuration::from_hours(offset_h);
        let utc = local.to_zoned_datetime(jiff::tz::TimeZone::UTC);
        assert_eq!(
            (parts[1], parts[2]),
            (
                utc.hour().to_string().as_str(),
                utc.date().to_string().as_str()
            ),
            "TZ={tz}"
        );
    }
}
