# Cookbook: an ought over a machine

Backups and disk space on a server. The probe runs one command over `ssh` and gets back its raw output; all the decisions (which file is newest, which filesystem is a disk, the limits) are Starlark. The drill cases feed sample command output, so `oughta drill` needs no server.

Runnable project: `examples/cookbook/machine/`.

```text
cd examples/cookbook/machine
oughta drill
WEB_HOST=deploy@web1.example.com oughta run --skip-cue -v
```

## The spec

```yaml
# oughts/servers.yaml
intent: The production web server is healthy and recoverable.

backups_fresh:
  intent: The newest backup in /mnt/backup on the web server is under 26 hours old and not empty.
  when: once a day, in the morning

disk_has_room:
  intent: Every mounted disk on the web server has at least 15% free space.
  when: every hour
```

## The rigs

```python
# .oughta/rigs/backups_fresh/rig.star
# backups_fresh: lists /mnt/backup on the server over ssh; the decision is made here, in Starlark.
# WEB_HOST is the ssh destination, for example "deploy@web1.example.com".

MAX_AGE_IN_S = 26 * 3600
LIST = "find /mnt/backup -maxdepth 1 -type f -printf '%T@ %s %p\\n'"   # GNU find on the server

Listing = record(exit_code = int, output = str, now_in_s = int)

# The decision logic, shared by the probe and the drill probe.
# output: one line per file, "<mtime in seconds> <size in bytes> <path>".
def judge(listing: Listing) -> Verdict:
    if listing.exit_code == 255:
        return Verdict.Unknown("ssh failed: " + listing.output.strip())
    if listing.exit_code != 0:
        return Verdict.Fail("can't list /mnt/backup: " + listing.output.strip())
    newest = None
    for line in listing.output.splitlines():
        parts = line.strip().split(" ", 2)
        if len(parts) == 3:
            entry = (int(parts[0].split(".")[0]), int(parts[1]), parts[2])
            if newest == None or entry[0] > newest[0]:
                newest = entry
    if newest == None:
        return Verdict.Fail("no backup in /mnt/backup")
    age_in_s = listing.now_in_s - newest[0]
    if age_in_s >= MAX_AGE_IN_S:
        return Verdict.Fail("newest backup %s is %d hours old (limit 26)" % (newest[2], age_in_s // 3600))
    if newest[1] == 0:
        return Verdict.Fail("newest backup %s is empty" % newest[2])
    return Verdict.Pass

# Once a day from 06:00, and on every run while the last reading didn't pass.
def cue(ctx: CueContext) -> bool:
    now = ctx.current_time
    last = ctx.previous_reading
    if now.hour_of_day < 6:
        return False
    return last == None or last.verdict_kind != Verdict.Pass or last.read_at.date_iso != now.date_iso

def probe(ctx: ProbeContext, WEB_HOST: str) -> Verdict:
    result = ctx.run_command(["ssh", "-o", "BatchMode=yes", "-o", "ConnectTimeout=10", WEB_HOST, LIST])
    if not result.is_ok:
        return Verdict.Unknown(result.error.message)
    out = result.value
    return judge(Listing(
        exit_code = out.exit_code,
        output = out.standard_output + out.standard_error,
        now_in_s = ctx.current_time.unix_time_in_ms // 1000,
    ))

def drill_case(param: Listing) -> Verdict:
    return judge(param)

NOW = 1766044800   # 2025-12-18 08:00 UTC

def main() -> Rig:
    return (
        Rig()
        .set_cue(cue)
        .set_probe(probe, timeout_in_ms = 30000)
        .set_drill_probe(drill_case, cases = [
            (Listing(exit_code = 0, now_in_s = NOW, output = "1766030400.25 52428800 /mnt/backup/db-2025-12-18.tar.zst\n1765944000.5 52000000 /mnt/backup/db-2025-12-17.tar.zst\n"), Verdict.Pass),
            (Listing(exit_code = 0, now_in_s = NOW, output = "1765944000.5 52000000 /mnt/backup/db-2025-12-17.tar.zst\n"), Verdict.Fail),
            (Listing(exit_code = 0, now_in_s = NOW, output = "1766030400.25 0 /mnt/backup/db-2025-12-18.tar.zst\n"), Verdict.Fail),
            (Listing(exit_code = 0, now_in_s = NOW, output = ""), Verdict.Fail),
            (Listing(exit_code = 1, now_in_s = NOW, output = "find: '/mnt/backup': No such file or directory\n"), Verdict.Fail),
            (Listing(exit_code = 255, now_in_s = NOW, output = "ssh: connect to host web1 port 22: Connection timed out\n"), Verdict.Unknown),
        ])
    )
```

```python
# .oughta/rigs/disk_has_room/rig.star
# disk_has_room: runs `df -P` on the server over ssh; the decision is made here, in Starlark.
# WEB_HOST is the ssh destination, for example "deploy@web1.example.com".

MIN_FREE_PERCENT = 15

Df = record(exit_code = int, output = str)

# A disk is a filesystem backed by a /dev device; loop devices (snaps, images) are always full.
def is_disk(source: str) -> bool:
    return source.startswith("/dev/") and not source.startswith("/dev/loop")

# The decision logic, shared by the probe and the drill probe.
def judge(df: Df) -> Verdict:
    if df.exit_code == 255:
        return Verdict.Unknown("ssh failed: " + df.output.strip())
    if df.exit_code != 0:
        return Verdict.Unknown("df failed: " + df.output.strip())
    full = []
    disks = 0
    for line in df.output.splitlines()[1:]:
        fields = line.split()
        if len(fields) < 6 or not is_disk(fields[0]):
            continue
        disks += 1
        used = int(fields[2])
        available = int(fields[3])
        if available * 100 < MIN_FREE_PERCENT * (used + available):
            full.append("%s has %d%% free" % (" ".join(fields[5:]), available * 100 // (used + available)))
    if disks == 0:
        return Verdict.Unknown("df listed no disks")
    if full:
        return Verdict.Fail("; ".join(full) + " (minimum %d%%)" % MIN_FREE_PERCENT)
    return Verdict.Pass

# Every hour, and on every run while the last reading didn't pass.
def cue(ctx: CueContext) -> bool:
    last = ctx.previous_reading
    if last == None or last.verdict_kind != Verdict.Pass:
        return True
    return ctx.current_time.unix_time_in_ms - last.read_at.unix_time_in_ms >= 3600 * 1000

def probe(ctx: ProbeContext, WEB_HOST: str) -> Verdict:
    result = ctx.run_command(["ssh", "-o", "BatchMode=yes", "-o", "ConnectTimeout=10", WEB_HOST, "df", "-P"])
    if not result.is_ok:
        return Verdict.Unknown(result.error.message)
    out = result.value
    return judge(Df(exit_code = out.exit_code, output = out.standard_output + out.standard_error))

def drill_case(param: Df) -> Verdict:
    return judge(param)

HEADER = "Filesystem     1024-blocks      Used Available Capacity Mounted on\n"
ROOT_OK = "/dev/sda1         41152736  30000000   9038944      77% /\n"
TMPFS = "tmpfs              4000000         0   4000000       0% /dev/shm\n"
SNAP = "/dev/loop0           65536     65536         0     100% /snap/core/1\n"
DATA_FULL = "/dev/sdb1        103081248  95000000   2838000      98% /var/lib/data\n"

def main() -> Rig:
    return (
        Rig()
        .set_cue(cue)
        .set_probe(probe, timeout_in_ms = 30000)
        .set_drill_probe(drill_case, cases = [
            (Df(exit_code = 0, output = HEADER + ROOT_OK + TMPFS + SNAP), Verdict.Pass),
            (Df(exit_code = 0, output = HEADER + ROOT_OK + DATA_FULL), Verdict.Fail),
            (Df(exit_code = 255, output = "ssh: Could not resolve hostname web1\n"), Verdict.Unknown),
        ])
    )
```

## Notes

- `WEB_HOST` is an environment variable the probe declares; a required one that isn't set gives `ERROR` naming it. Set it where `oughta run` runs (shell, crontab, CI secrets).
- `ssh` exits 255 when it can't connect: `UNKNOWN`, not `FAIL`. `BatchMode=yes` makes it fail instead of asking for a password.
- The command runs on the server, so it can use the server's tools (GNU `find`, `df -P`); the rig itself still runs on any OS.
- Time cues read `ctx.current_time` (local time of the machine running `oughta`) and keep firing while the last reading isn't `PASS`.
