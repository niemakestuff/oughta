load("shared:changed.star", "SOURCE", "changed")

# A static check: no source file names a configuration file or a configuration directory, and
# no dependency is a crate for reading configuration or finding configuration directories.
FORBIDDEN_IN_SOURCE = [
    "oughta.toml", "oughtarc", "\"oughta.yml\"", "\"oughta.yaml\"", "\"oughta.json\"",
    "\".oughta.yml\"", "\".oughta.yaml\"", "\".oughta.json\"", "\"oughta.config\"",
    "\"config\"", "config.toml", "config.yml", "config.yaml", "config.json", "settings.json",
    "config_dir", "config_local_dir", "preference_dir", "home_dir", "XDG_CONFIG", "APPDATA",
    "dirs::", "dirs_next::", "directories::", "etcetera::", "confy::", "figment::", "config::", "toml::",
]
FORBIDDEN_CRATES = ["config", "confy", "figment", "dirs", "dirs-next", "directories", "etcetera", "home", "toml", "dotenv", "dotenvy"]

Sources = record(files = dict[str, str], manifest = str)

def dependencies(manifest: str) -> list[str]:
    names = []
    inside = False
    for line in manifest.splitlines():
        line = line.strip()
        if line.startswith("["):
            inside = line.endswith("dependencies]") and not line.endswith("dev-dependencies]")
            continue
        if inside and "=" in line and not line.startswith("#"):
            names.append(line.split("=")[0].strip().strip("\""))
    return names

def judge(sources: Sources) -> Verdict:
    problems = []
    for path in sorted(sources.files.keys()):
        text = sources.files[path]
        for pattern in FORBIDDEN_IN_SOURCE:
            if pattern in text:
                problems.append("%s mentions %s" % (path, pattern))
    for name in dependencies(sources.manifest):
        if name in FORBIDDEN_CRATES:
            problems.append("Cargo.toml depends on the configuration crate %s" % name)
    if len(problems) > 0:
        return Verdict.Fail("\n".join(problems))
    return Verdict.Pass

def cue(ctx: Context[str]) -> bool:
    return changed(ctx, SOURCE)

def probe(ctx: Context) -> Verdict:
    listed = ctx.run_command(["git", "ls-files", "--cached", "--others", "--exclude-standard", "--", "src", "build.rs"])
    if not listed.is_ok:
        return Verdict.Unknown("could not run git: %s" % listed.error.message)
    if listed.value.exit_code != 0:
        return Verdict.Unknown("git ls-files exited %d: %s" % (listed.value.exit_code, listed.value.standard_error.strip()))
    files = {}
    for path in listed.value.standard_output.splitlines():
        if not path.endswith(".rs"):
            continue
        text = ctx.read_file(path)
        if not text.is_ok:
            # Listed by git but deleted in the working tree: nothing left to check.
            continue
        files[path] = text.value
    if len(files) == 0:
        return Verdict.Unknown("found no Rust source files")
    manifest = ctx.read_file("Cargo.toml")
    if not manifest.is_ok:
        return Verdict.Unknown("could not read Cargo.toml: %s" % manifest.error.message)
    return judge(Sources(files = files, manifest = manifest.value))

def drill(param: Sources) -> Verdict:
    return judge(param)

MANIFEST = "[package]\nname = \"oughta\"\n\n[dependencies]\nclap = { version = \"4\" }\nserde = \"1\"\n\n[dev-dependencies]\ntempfile = \"3\"\n"

def main() -> Rig:
    return (
        Rig()
        .cue(cue)
        .probe(probe)
        .drill_probe(drill, cases = [
            (Sources(files = {"src/lock.rs": "let path = root.join(\".oughta/oughta.lock\");\n"}, manifest = MANIFEST), Verdict.Pass),
            (Sources(files = {"src/main.rs": "let config = root.join(\"oughta.toml\");\n"}, manifest = MANIFEST), Verdict.Fail),
            (Sources(files = {"src/main.rs": "let dir = dirs::config_dir();\n"}, manifest = MANIFEST), Verdict.Fail),
            (Sources(files = {"src/main.rs": "fn main() {}\n"}, manifest = MANIFEST.replace("serde = \"1\"", "figment = \"0.10\"")), Verdict.Fail),
        ])
    )
