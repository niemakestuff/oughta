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
