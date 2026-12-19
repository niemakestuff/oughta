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
