use crate::common;
use crate::helpers::architecture::*;
use common::oughta;

#[test]
fn no_daemon_scheduler_or_watcher() {
    let found = locked_among(&[
        "notify",
        "notify-debouncer-mini",
        "notify-debouncer-full",
        "hotwatch",
        "watchexec",
        "cron",
        "job_scheduler",
        "tokio-cron-scheduler",
        "clokwerk",
        "daemonize",
        "fork",
    ]);
    assert!(
        found.is_empty(),
        "watcher, scheduler or daemon crates: {found:?}"
    );
    let dir = common::project();
    oughta(dir.path())
        .args(["init", "--ci-setup", "github"])
        .assert()
        .success();
    let workflow = common::read(dir.path(), ".github/workflows/oughta.yml");
    assert!(
        !workflow.contains("schedule"),
        "the generated CI workflow schedules runs"
    );
}
