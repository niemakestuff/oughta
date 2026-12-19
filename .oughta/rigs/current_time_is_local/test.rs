use crate::common;
use crate::helpers::rig::*;
use common::setup;

#[test]
fn current_time_is_local_time() {
    let body = "    t = ctx.current_time\n    return Verdict.Fail(\"%s %d %d %d\" % (t.date_iso, t.hour_of_day, t.day_of_week, t.unix_time_in_ms))";
    let dir = setup("always", &probe_rig("", body));
    let before = jiff::Timestamp::now();
    let (_, reason) = verdict(dir.path(), &[]);
    let after = jiff::Timestamp::now();
    let parts: Vec<&str> = reason.split(' ').collect();
    let ms: i64 = parts[3].parse().unwrap();
    assert!(
        before.as_millisecond() <= ms && ms <= after.as_millisecond(),
        "{reason}"
    );
    let at = jiff::Timestamp::from_millisecond(ms)
        .unwrap()
        .to_zoned_datetime(jiff::tz::TimeZone::system());
    assert_eq!(parts[0], at.date().to_string());
    assert_eq!(parts[1], at.hour().to_string());
    // 1 = Monday … 7 = Sunday.
    assert_eq!(parts[2], at.weekday().to_monday_one_offset().to_string());

    // The run's start, not the moment it's read: the cue's value and the probe's, read after a
    // command and a sleep, are the same, and come before the sleep.
    let sleep = common::sleep_cmd(1);
    let rig = format!(
        "def cue(ctx: CueContext[int]) -> bool:\n    ctx.write_store(ctx.current_time.unix_time_in_ms)\n    ctx.run_command([\"git\", \"--version\"])\n    return True\n\n\
def probe(ctx: ProbeContext[int]) -> Verdict:\n    ctx.run_command({sleep})\n    return Verdict.Fail(\"%d %d\" % (ctx.read_store(), ctx.current_time.unix_time_in_ms))\n\n\
def main() -> Rig:\n    return Rig().set_cue(cue).set_probe(probe, timeout_in_ms = 30000)\n"
    );
    let dir = setup("hourly", &rig);
    let before = jiff::Timestamp::now();
    let (_, reason) = verdict(dir.path(), &[]);
    let after = jiff::Timestamp::now();
    let ms: Vec<i64> = reason.split(' ').map(|n| n.parse().unwrap()).collect();
    assert_eq!(ms[0], ms[1], "{reason}");
    assert!(
        before.as_millisecond() <= ms[1] && ms[1] + 1000 <= after.as_millisecond(),
        "{before} {reason} {after}"
    );
}
