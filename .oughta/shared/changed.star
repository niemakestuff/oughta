# Shared cue logic: fire when the files an ought depends on changed since its last reading.
#
# The fingerprint is the committed state of the paths (`git ls-tree HEAD`), plus the
# uncommitted state (`git status`) and the content hashes of every uncommitted file, so
# editing an already-modified file changes it too. With no paths, it's just the HEAD commit.
# Only fast git calls: cues have a fixed 1-second limit.

# Paths whose changes can change the outcome of the native test suite.
SOURCE = ["src", "tests", "docs", "build.rs", "Cargo.toml", "Cargo.lock", "rust-toolchain.toml"]

# The CLI definitions.
CLI = ["src/cli.rs", "src/main.rs", "src/help.rs", "Cargo.toml"]

# The source and the docs, including the README.
SOURCE_AND_DOCS = SOURCE + ["README.md"]

# The release files: what configures a release or goes into its packages, and the source.
RELEASE = SOURCE_AND_DOCS + ["npm", ".github", "dist-workspace.toml", "release-plz.toml", "CHANGELOG.md", "LICENSE-MIT", "LICENSE-APACHE"]

# The built-in docs.
DOCS = ["docs", "README.md", "src/help.rs", "build.rs", "tests/help.rs"]

# The spec parser and its tests.
SPEC_PARSER = ["src/spec.rs", "src/error.rs", "tests/spec.rs"]

# The spec parser and the reference example.
SPEC_PARSER_AND_EXAMPLE = SPEC_PARSER + ["examples/reference"]

def git_output(ctx: Context[str], arguments: list[str]) -> str | None:
    result = ctx.run_command(["git"] + arguments)
    if not result.is_ok:
        return None
    if result.value.exit_code != 0:
        return None
    return result.value.standard_output

def changed_files(status: str) -> list[str]:
    files = []
    for line in status.splitlines():
        if len(line) < 4:
            continue
        code = line[:2]
        path = line[3:]
        if " -> " in path:
            path = path.split(" -> ")[-1]
        if "D" in code:
            continue
        files.append(path)
    return files

def fingerprint(ctx: Context[str], paths: list[str]) -> str | None:
    if len(paths) == 0:
        return git_output(ctx, ["rev-parse", "HEAD"])
    tree = git_output(ctx, ["ls-tree", "HEAD", "--"] + paths)
    if tree == None:
        return None
    status = git_output(ctx, ["status", "--porcelain=v1", "--untracked-files=all", "--"] + paths)
    if status == None:
        return None
    files = changed_files(status)
    hashes = ""
    if len(files) > 0:
        found = git_output(ctx, ["hash-object", "--"] + files)
        if found == None:
            return None
        hashes = found
    return "%s\n--\n%s\n--\n%s" % (tree, status, hashes)

def changed(ctx: Context[str], paths: list[str]) -> bool:
    """True when the ought should be read: never read, not passing (G1), or `paths` changed."""
    current = fingerprint(ctx, paths)
    stored = ctx.read_store()
    if current != None:
        ctx.write_store(current)
    if current == None or stored == None:
        return True
    last = ctx.previous_reading
    if last == None or last.verdict_kind != Verdict.Pass:
        return True
    return stored != current
