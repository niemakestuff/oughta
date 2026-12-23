# A static check: HistoryAppend::write in src/state.rs syncs the file (sync_all) after writing
# the line. Whether the line then survives a crash isn't something a test can show.

load("shared:changed.star", "SOURCE", "changed")

def judge(text: str) -> Verdict:
    start = text.find("impl HistoryAppend {")
    if start < 0:
        return Verdict.Fail("src/state.rs has no impl HistoryAppend")
    rest = text[start:]
    write = rest.find("fn write(self)")
    if write < 0:
        return Verdict.Fail("impl HistoryAppend has no fn write(self)")
    body = rest[write:]
    end = body.find("\n    }\n")
    body = body if end < 0 else body[:end]
    appended = body.find("write_all(")
    synced = body.find("sync_all()")
    if appended < 0:
        return Verdict.Fail("HistoryAppend::write writes no line with write_all")
    if synced < appended:
        return Verdict.Fail("HistoryAppend::write doesn't call sync_all() after write_all")
    return Verdict.Pass

def cue(ctx: CueContext[str]) -> bool:
    return changed(ctx, SOURCE)

def probe(ctx: ProbeContext) -> Verdict:
    text = ctx.read_file("src/state.rs")
    if not text.is_ok:
        return Verdict.Unknown("could not read src/state.rs: %s" % text.error.message)
    return judge(text.value)

def drill(param: str) -> Verdict:
    return judge(param)

SYNCED = "impl HistoryAppend {\n    fn write(self) -> Result<()> {\n        file.write_all(&self.bytes)\n            .and_then(|()| file.sync_all())\n            .map_err(io)\n    }\n}\n"

def main() -> Rig:
    return (
        Rig()
        .cue(cue)
        .probe(probe)
        .drill_probe(drill, cases = [
            (SYNCED, Verdict.Pass),
            (SYNCED.replace("\n            .and_then(|()| file.sync_all())", ""), Verdict.Fail),
            (SYNCED.replace("sync_all", "flush"), Verdict.Fail),
            (SYNCED + "fn other() { file.sync_all(); }\n", Verdict.Pass),
            (SYNCED.replace("\n            .and_then(|()| file.sync_all())", "") + "fn other() { file.sync_all(); }\n", Verdict.Fail),
            ("fn main() {}\n", Verdict.Fail),
        ])
    )
