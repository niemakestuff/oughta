# Design note: no asynchronous probes

**Decision.** Every probe finishes within the run that started it. There are no background or asynchronous probes.

**Why.** Considered and rejected. They would need:
- a `PENDING` verdict, and rules for how it counts toward the exit code;
- processes that outlive `oughta`, against the rule that no process outlives a run;
- tracking of jobs lost when a machine restarts or a process dies;
- a second way of running things, next to cues and probes.

**What to do instead.**
- **Slow checks:** give the ought a cue that rarely fires (for example "nightly") and a long `timeout_in_ms` in its `.set_probe`, and invoke it separately: `oughta run slow_ought` from cron. Normal runs skip it instantly and show its last verdict. Parallel invocations don't block each other.
- **Manual checks:** an ought whose evidence a person writes. The probe reads a committed sign-off file (a date and a name) and compares it with the last change to what was reviewed: `PASS` if the sign-off is newer, `FAIL` otherwise.
- **Waiting on the world** (a deploy finishing, a sensor reporting): the probe returns `Verdict.Unknown("reason")` until it can tell, and the cue keeps firing while the last verdict isn't `PASS`.
