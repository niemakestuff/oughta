load("shared:changed.star", "SOURCE", "changed")

# A static check: no source file names a configuration file or a configuration directory, and
# no dependency is a crate for reading configuration or finding configuration directories.
# APPDATA isn't listed: the minimal environment passes it on to commands by name, and reading it
# would be an environment read, which environment_reads catches.
FORBIDDEN_IN_SOURCE = [
    "oughta.toml", "oughtarc", "\"oughta.yml\"", "\"oughta.yaml\"", "\"oughta.json\"",
    "\".oughta.yml\"", "\".oughta.yaml\"", "\".oughta.json\"", "\"oughta.config\"",
    "\"config\"", "config.toml", "config.yml", "config.yaml", "config.json", "settings.json",
    "config_dir", "config_local_dir", "preference_dir", "home_dir", "XDG_CONFIG",
    "dirs::", "dirs_next::", "directories::", "etcetera::", "confy::", "figment::", "config::", "toml::",
]
FORBIDDEN_CRATES = ["config", "confy", "figment", "dirs", "dirs-next", "directories", "etcetera", "home", "toml", "dotenv", "dotenvy"]

# The only reads of the environment: OUGHTA_IS_RUNNING (G10), the variables a rig declares, the
# minimal environment passed on to commands, the color conventions (through anstyle-query, which
# change only colors) and TZ (through jiff's system time zone, which sets only ctx.current_time).
# Any other line that reads a variable (or imports the functions that do) is a setting outside
# the spec, the lock and the flags.
ALLOWED_ENVIRONMENT_READS = {
    "src/project.rs": ["if let Some(value) = std::env::var_os(IS_RUNNING_VAR) {"],
    "src/rig/mod.rs": ["ParamRole::Env { name, required } => match std::env::var(name) {"],
    "src/command.rs": ["for (key, value) in std::env::vars_os() {"],
    "src/main.rs": [
        # Debug builds only (#[cfg(debug_assertions)]), for g26_crash_reported_as_a_bug.
        "if std::env::var_os(CRASH_FOR_TESTS).is_some() {",
        "no_color: anstyle_query::no_color(),",
        "clicolor_force: anstyle_query::clicolor_force(),",
        "clicolor: anstyle_query::clicolor(),",
        "term_supports_color: anstyle_query::term_supports_color(),",
    ],
    "src/rig/context.rs": ["let zoned = at.to_zoned_datetime(jiff::tz::TimeZone::system());"],
}
ENVIRONMENT_READS = ["env::var", "env::{", "getenv", "anstyle_query::", "TimeZone::system", "TimeZone::try_system", "Zoned::now"]

# A clap attribute that gives a flag a value from a variable: `#[arg(long, env = "NAME")]`, on one
# line or spread over several.
CLAP_ATTRIBUTES = ["#[arg(", "#[command(", "#[clap("]

def environment_reads(path: str, text: str) -> list[str]:
    problems = []
    in_attribute = False
    for line in text.splitlines():
        line = line.strip()
        if line.startswith("//"):
            continue
        if any([line.startswith(start) for start in CLAP_ATTRIBUTES]):
            in_attribute = True
        if in_attribute and (line.startswith("env") or ", env" in line or "(env" in line):
            problems.append("%s gives a flag a value from the environment: %s" % (path, line))
        if in_attribute and line.endswith(")]"):
            in_attribute = False
        if not any([pattern in line for pattern in ENVIRONMENT_READS]):
            continue
        if line in ALLOWED_ENVIRONMENT_READS.get(path, []):
            continue
        problems.append("%s reads the environment: %s" % (path, line))
    return problems

Sources = record(files = dict[str, str], manifest = str)

def dependencies(manifest: str) -> list[typing.Any]:
    """Each dependency's name and its line."""
    found = []
    inside = False
    for line in manifest.splitlines():
        line = line.strip()
        if line.startswith("["):
            inside = line.endswith("dependencies]") and not line.endswith("dev-dependencies]")
            continue
        if inside and "=" in line and not line.startswith("#"):
            found.append((line.split("=")[0].strip().strip("\""), line))
    return found

def judge(sources: Sources) -> Verdict:
    problems = []
    for path in sorted(sources.files.keys()):
        text = sources.files[path]
        for pattern in FORBIDDEN_IN_SOURCE:
            if pattern in text:
                problems.append("%s mentions %s" % (path, pattern))
        problems.extend(environment_reads(path, text))
    for name, line in dependencies(sources.manifest):
        if name in FORBIDDEN_CRATES:
            problems.append("Cargo.toml depends on the configuration crate %s" % name)
        # clap's env feature lets a flag take its value from a variable.
        if name == "clap" and "\"env\"" in line:
            problems.append("Cargo.toml turns on clap's env feature: %s" % line)
    if len(problems) > 0:
        return Verdict.Fail("\n".join(problems))
    return Verdict.Pass

def cue(ctx: CueContext[str]) -> bool:
    return changed(ctx, SOURCE)

def probe(ctx: ProbeContext) -> Verdict:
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
            (Sources(files = {
                "src/project.rs": "    if let Some(value) = std::env::var_os(IS_RUNNING_VAR) {\n",
                "src/rig/mod.rs": "    ParamRole::Env { name, required } => match std::env::var(name) {\n        Err(std::env::VarError::NotUnicode(_)) => {}\n",
                "src/command.rs": "    for (key, value) in std::env::vars_os() {\n    for dir in std::env::split_paths(&path) {\n",
            }, manifest = MANIFEST), Verdict.Pass),
            (Sources(files = {"src/main.rs": "let format = std::env::var(\"OUGHTA_FORMAT\");\n"}, manifest = MANIFEST), Verdict.Fail),
            (Sources(files = {"src/report.rs": "use std::env::{var_os, current_dir};\n"}, manifest = MANIFEST), Verdict.Fail),
            (Sources(files = {"src/project.rs": "let other = std::env::var_os(\"OUGHTA_HOME\");\n"}, manifest = MANIFEST), Verdict.Fail),
            (Sources(files = {
                "src/cli.rs": "    #[arg(long, value_name = \"KINDS\")]\n    drift: Vec<String>,\n    #[arg(\n        long,\n        default_value = \"human\",\n    )]\n    format: Format,\n    let env = minimal_environment();\n",
            }, manifest = MANIFEST.replace("version = \"4\"", "version = \"4\", features = [\"derive\"]")), Verdict.Pass),
            (Sources(files = {"src/cli.rs": "    #[arg(long, env = \"OUGHTA_FORMAT\")]\n    format: Format,\n"}, manifest = MANIFEST), Verdict.Fail),
            (Sources(files = {"src/cli.rs": "    #[arg(\n        long,\n        env = \"OUGHTA_DRIFT\",\n    )]\n    drift: Vec<String>,\n"}, manifest = MANIFEST), Verdict.Fail),
            (Sources(files = {"src/main.rs": "fn main() {}\n"}, manifest = MANIFEST.replace("version = \"4\"", "version = \"4\", features = [\"derive\", \"env\"]")), Verdict.Fail),
        ])
    )
