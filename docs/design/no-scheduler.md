# Design note: no scheduler

**Decision.** `oughta` doesn't schedule. It has no daemon, watcher or timer. Whatever invokes it (cron, git hooks, file watchers, systemd timers, CI, a human) is outside its job. Cues decide whether to look at the moment of invocation.

**Why.**
- Scheduling is a solved problem with many good tools. Building one in would duplicate them badly and add configuration, which `oughta` doesn't have.
- A `checked` is prose ("every hour", "whenever the auth code changes"), implemented by the rig's cue. The cue answers one question, "should we look now?", which works the same whether `oughta run` is called every minute or once a day.
- No process outlives a run, so there's nothing to keep alive, restart or monitor.

**Consequences.**
- `oughta run` is cheap to call often: cues have a 1-second limit, and cue-skipped oughts keep their last verdict.
- Slow oughts get a cue that rarely fires and are invoked separately, for example `oughta run slow_ought` from cron.
- The CI workflow `oughta init` writes runs on push and pull request only, with no schedule trigger.
- Scheduling, serving and dashboards belong to tools built on `oughta`.
