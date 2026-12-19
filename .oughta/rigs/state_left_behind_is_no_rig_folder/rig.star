# Runs oughta on throwaway projects in pairs: a local one, holding the state/ folders a pull
# leaves behind when it deletes or renames an ought, and a fresh clone of it, holding none.
# Pair a: held, locked with a passing rig, and the state/ of gone, an ought no longer in the
# spec. Pair b: kept, locked but with no rig folder (a lock entry written as one), and fresh,
# unlocked with no rig; the local one has a state/ for each. status, run and lock must answer
# the same in each pair; and the clones must really show something: run passes in pair a, and
# kept is BROKEN and fresh MISSING in pair b.

load("shared:changed.star", "SOURCE", "changed")
load("shared:sandbox.star", "oughta", "run", "sandbox", "write")

SPEC_A = "intent: Statements.\n\nheld:\n  intent: Held holds.\n  when: always\n"
SPEC_B = "intent: Statements.\n\nkept:\n  intent: Kept holds.\n  when: always\n\nfresh:\n  intent: Fresh holds.\n  when: always\n"
PASSING = "def probe(ctx: Context) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n"
ZERO = "\"sha256:" + "0" * 64 + "\""
LOCK_B = "version: 1\noughts:\n  kept:\n    intent_hash: %s\n    when_hash: %s\n    rig_hash: %s\n" % (ZERO, ZERO, ZERO)

# The state/ files a pull leaves in the local project of each pair.
LEFT = {
    "a": [".oughta/rigs/gone/state/history.jsonl"],
    "b": [".oughta/rigs/kept/state/last.json", ".oughta/rigs/fresh/state/last.json", ".oughta/rigs/gone/state/history.jsonl"],
}

# What each project runs once set up, in order, under these names.
COMMANDS = [
    ("status", ["status"]),
    ("status --format json", ["status", "--format", "json"]),
    ("run", ["run", "--format", "json"]),
    ("lock", ["lock"]),
]

# What a command gave in a pair's local project and in its clone, made comparable.
Seen = record(pair = str, command = str, local = str, clone = str)

def judge(seen: list[Seen]) -> Verdict:
    problems = []
    by = {}
    for s in seen:
        by[s.pair + " " + s.command] = s
        if s.local != s.clone:
            problems.append("oughta %s in pair %s answers otherwise with the state/ left behind:\n%s\nand on a fresh clone:\n%s" % (s.command, s.pair, s.local, s.clone))
    for command, _ in COMMANDS:
        for pair in ["a", "b"]:
            if pair + " " + command not in by:
                problems.append("oughta %s wasn't run in pair %s" % (command, pair))
    if problems:
        return Verdict.Fail("\n".join(problems))
    if not by["a run"].clone.startswith("exit 0\n"):
        return Verdict.Fail("run doesn't pass on pair a's clone, so it shows nothing:\n%s" % by["a run"].clone)
    drifts = by["b status --format json"].clone
    if "kept BROKEN" not in drifts or "fresh MISSING" not in drifts:
        return Verdict.Fail("kept isn't BROKEN or fresh isn't MISSING on pair b's clone, so it shows nothing:\n%s" % drifts)
    return Verdict.Pass

def comparable(arguments: list[str], done: dict) -> str:
    """The exit code and output, without what changes from one run to the next."""
    text = "exit %s\n" % done["exit_code"]
    out = done["stdout"] + done["stderr"]
    if "json" not in arguments:
        return text + out
    parsed = json.decode(done["stdout"])
    lines = []
    for o in parsed["oughts"]:
        lines.append("%s %s %s" % (o["name"], o.get("drift"), o.get("code")))
    if "orphans" in parsed:
        lines.append("orphans: %s" % parsed["orphans"])
    return text + "\n".join(lines) + "\n"

def setup(bin: str, folder: str, pair: str, local: bool) -> list[str]:
    steps = run([bin, "init", "--agents-md", "no", "--ci-setup", "none"], folder = folder)
    if pair == "a":
        steps += write(folder + "/oughts/s.yaml", SPEC_A)
        steps += write(folder + "/.oughta/rigs/held/rig.star", PASSING)
        steps += run([bin, "lock"], folder = folder)
    else:
        steps += write(folder + "/oughts/s.yaml", SPEC_B)
        steps += write(folder + "/.oughta/oughta.lock", LOCK_B)
    if local:
        for path in LEFT[pair]:
            steps += write(folder + "/" + path, "{}\n")
    return steps

def cue(ctx: Context[str]) -> bool:
    return changed(ctx, SOURCE)

# CARGO_TARGET_DIR: where cargo builds, if not target/. PROGRAMDATA: on Windows, rustc needs it
# to find the MSVC linker; elsewhere it's unset.
def probe(ctx: Context, CARGO_TARGET_DIR: str = "", PROGRAMDATA: str = "") -> Verdict:
    bin = oughta(CARGO_TARGET_DIR)
    steps = []
    # Where each project's reports start, and how many setup reports come first.
    projects = []
    for pair in ["a", "b"]:
        for local in [True, False]:
            folder = pair + ("-local" if local else "-clone")
            projects.append((pair, local))
            steps += setup(bin, folder, pair, local)
            for _, arguments in COMMANDS:
                steps += run([bin] + arguments, folder = folder)
    done = sandbox(ctx, CARGO_TARGET_DIR, steps)
    if type(done) != "list":
        return done
    results = {}
    at = 0
    for pair, local in projects:
        setups = 2 if pair == "a" else 1
        for n in range(setups):
            if done[at + n]["exit_code"] != 0:
                return Verdict.Fail("setting up pair %s failed: %s%s" % (pair, done[at + n]["stdout"], done[at + n]["stderr"]))
        at += setups
        for name, arguments in COMMANDS:
            out = done[at]
            at += 1
            if out["exit_code"] == None:
                return Verdict.Fail("oughta %s didn't end within 60 seconds" % name)
            results[(pair, name, local)] = comparable(arguments, out)
    seen = []
    for pair in ["a", "b"]:
        for name, _ in COMMANDS:
            seen.append(Seen(pair = pair, command = name, local = results[(pair, name, True)], clone = results[(pair, name, False)]))
    return judge(seen)

def drill(param: list[Seen]) -> Verdict:
    return judge(param)

def same(changes: dict[str, str] = {}, missing: str = "") -> list[Seen]:
    """What a pass looks like, with the local answers in `changes`, by "PAIR COMMAND"."""
    clones = {
        "a status": "exit 0\n? UNKNOWN  s\n· OK         held  not read yet\n",
        "a status --format json": "exit 0\ns None None\nheld OK None\norphans: []\n",
        "a run": "exit 0\nheld OK None\n",
        "a lock": "exit 0\nNothing to lock: the lock already matches.\n",
        "b status": "exit 0\n! BROKEN     kept\n! MISSING    fresh\n",
        "b status --format json": "exit 0\ns None None\nkept BROKEN None\nfresh MISSING None\norphans: []\n",
        "b run": "exit 1\nkept BROKEN E0205\nfresh MISSING E0201\n",
        "b lock": "exit 1\n✗ not locked: kept\n✗ not locked: fresh\n",
    }
    seen = []
    for pair in ["a", "b"]:
        for name, _ in COMMANDS:
            key = pair + " " + name
            if key == missing:
                continue
            seen.append(Seen(pair = pair, command = name, local = changes.get(key, clones[key]), clone = clones[key]))
    return seen

def main() -> Rig:
    return (
        Rig()
        .cue(cue)
        .probe(probe, timeout_in_ms = 900000)
        .drill_probe(drill, cases = [
            (same(), Verdict.Pass),
            # The state/ left behind made gone an orphan, failing run.
            (same({"a run": "exit 1\nheld OK None\ngone ORPHAN E0206\n"}), Verdict.Fail),
            (same({"a status --format json": "exit 0\ns None None\nheld OK None\norphans: [\"gone\"]\n"}), Verdict.Fail),
            # lock deleted it as an orphan folder.
            (same({"a lock": "exit 0\n- removed orphan rig folder .oughta/rigs/gone/\n"}), Verdict.Fail),
            # kept's and fresh's state/ made them BROKEN for a missing rig.star.
            (same({"b status --format json": "exit 0\ns None None\nkept BROKEN None\nfresh BROKEN None\norphans: [\"gone\"]\n"}), Verdict.Fail),
            (same(missing = "b lock"), Verdict.Fail),
            # Both answer alike, but the clones show nothing.
            (both("a run", "exit 1\nheld BROKEN E0205\n"), Verdict.Fail),
            (both("b status --format json", "exit 0\ns None None\nkept OK None\nfresh OK None\norphans: []\n"), Verdict.Fail),
        ])
    )

def both(key: str, text: str) -> list[Seen]:
    """What a pass looks like, but with `text` as both answers to "PAIR COMMAND" `key`."""
    return [Seen(pair = s.pair, command = s.command, local = text, clone = text) if s.pair + " " + s.command == key else s for s in same()]
