load("shared:changed.star", "CLI", "changed")

# The commands, in order, and each command's flags (the plan's section 6). Every command
# also takes -h/--help and -V/--version.
COMMANDS = ["init", "run", "drill", "status", "lock", "history", "help"]
FLAGS = {
    "init": ["--agents-md", "--ci-setup"],
    "run": ["--skip-cue", "--drift", "--format", "-v", "--verbose"],
    "drill": ["--drift", "--format", "-v", "--verbose"],
    "status": ["--drift", "--depth", "-v", "--verbose", "--format"],
    "lock": [],
    "history": ["-n", "--stats", "--format"],
}
ALWAYS = ["-h", "--help", "-V", "--version"]

Cli = record(listing = str, helps = dict[str, str], version = str)

def section(text: str, title: str) -> list[str]:
    """The lines of a Markdown `## title` section."""
    lines = []
    inside = False
    for line in text.splitlines():
        if line.startswith("## "):
            inside = line[3:].strip() == title
            continue
        if inside and line.strip() != "":
            lines.append(line.strip())
    return lines

def listed_commands(listing: str) -> list[str]:
    names = []
    for line in section(listing, "Commands"):
        if line.startswith("- `"):
            names.append(line[3:].split("`")[0])
    return names

def flags_of(help_text: str) -> list[str]:
    """The flags in clap's `Options:` block."""
    flags = []
    inside = False
    for line in help_text.splitlines():
        if line.strip() == "Options:":
            inside = True
            continue
        if not inside:
            continue
        if line.strip() == "" or not line.startswith(" "):
            inside = False
            continue
        for word in line.strip().split(" "):
            if word.startswith("<") or word == "":
                continue
            if not word.startswith("-"):
                break
            flags.append(word.rstrip(","))
    return flags

def judge(cli: Cli) -> Verdict:
    problems = []
    names = listed_commands(cli.listing)
    if names != COMMANDS:
        problems.append("`oughta help` lists the commands %s, expected %s" % (names, COMMANDS))
    for command in FLAGS:
        if command not in cli.helps:
            problems.append("no help for `%s`" % command)
            continue
        found = sorted([flag for flag in flags_of(cli.helps[command]) if flag not in ALWAYS])
        expected = sorted(FLAGS[command])
        if found != expected:
            problems.append("`oughta %s` has the flags %s, expected %s" % (command, found, expected))
    if not cli.version.startswith("oughta "):
        problems.append("`oughta --version` printed %r" % cli.version)
    if len(problems) > 0:
        return Verdict.Fail("\n".join(problems))
    return Verdict.Pass

def cue(ctx: Context[str]) -> bool:
    return changed(ctx, CLI)

# PROGRAMDATA: on Windows, rustc needs it to find the MSVC linker; elsewhere it's unset.
def probe(ctx: Context, PROGRAMDATA: str = "") -> Verdict:
    outputs = {}
    for arguments in [["help"], ["--version"]] + [[command, "--help"] for command in FLAGS]:
        result = ctx.run_command(["cargo", "run", "-q", "--"] + arguments)
        if not result.is_ok:
            return Verdict.Unknown("could not run cargo: %s" % result.error.message)
        if result.value.exit_code != 0:
            return Verdict.Fail("`oughta %s` exited %d:\n%s" % (" ".join(arguments), result.value.exit_code, result.value.standard_error))
        outputs[arguments[0]] = result.value.standard_output
    helps = {command: outputs[command] for command in FLAGS}
    return judge(Cli(listing = outputs["help"], helps = helps, version = outputs["--version"].strip()))

def drill(param: Cli) -> Verdict:
    return judge(param)

GOOD_LISTING = "# oughta help\n\n## Commands\n\n- `init`: Set up\n- `run`: Run cues\n- `drill`: Drill\n- `status`: Tree\n- `lock`: Lock\n- `history`: Past readings\n- `help`: Help\n\n## Topics\n\n- `contract`: The rig contract\n"
GOOD_HELPS = {
    "init": "Set up\n\nUsage: oughta init [OPTIONS]\n\nOptions:\n      --agents-md <yes|no>      Answer\n      --ci-setup <github|none>  Answer\n  -h, --help                    Print help\n  -V, --version                 Print version\n",
    "run": "Run\n\nUsage: oughta run [OPTIONS] [TARGETS]...\n\nArguments:\n  [TARGETS]...  Ought names\n\nOptions:\n      --skip-cue         Don't run cues\n      --drift <LIST>     Also read\n      --format <FORMAT>  [default: human]\n  -v, --verbose          Show probe output\n  -h, --help             Print help\n",
    "drill": "Drill\n\nOptions:\n      --drift <LIST>     Also drill\n      --format <FORMAT>  [default: human]\n  -v, --verbose          Show output\n  -h, --help             Print help\n",
    "status": "Tree\n\nOptions:\n      --drift <LIST>     Show only\n      --depth <N>        Show only N levels\n  -v, --verbose          Also show intent\n      --format <FORMAT>  [default: human]\n  -h, --help             Print help\n",
    "lock": "Lock\n\nUsage: oughta lock [TARGETS]...\n\nOptions:\n  -h, --help     Print help\n  -V, --version  Print version\n",
    "history": "Past readings\n\nOptions:\n  -n <N>                 Last N readings [default: 20]\n      --stats            Timing stats\n      --format <FORMAT>  [default: human]\n  -h, --help             Print help\n",
}
EXTRA_FLAG_HELPS = dict(GOOD_HELPS, lock = "Lock\n\nOptions:\n      --force  Lock anyway\n  -h, --help     Print help\n")

def main() -> Rig:
    return (
        Rig()
        .cue(cue)
        .probe(probe, timeout_in_ms = 900000)
        .drill_probe(drill, cases = [
            (Cli(listing = GOOD_LISTING, helps = GOOD_HELPS, version = "oughta 0.1.0"), Verdict.Pass),
            (Cli(listing = GOOD_LISTING.replace("- `history`: Past readings\n", ""), helps = GOOD_HELPS, version = "oughta 0.1.0"), Verdict.Fail),
            (Cli(listing = GOOD_LISTING.replace("## Topics", "- `serve`: Serve\n\n## Topics"), helps = GOOD_HELPS, version = "oughta 0.1.0"), Verdict.Fail),
            (Cli(listing = GOOD_LISTING, helps = EXTRA_FLAG_HELPS, version = "oughta 0.1.0"), Verdict.Fail),
            (Cli(listing = GOOD_LISTING, helps = GOOD_HELPS, version = ""), Verdict.Fail),
        ])
    )
