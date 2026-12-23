use crate::common;
use crate::helpers::shared_fixtures::*;
use common::file;

#[test]
fn listing_on_every_context() {
    // A cue's and a probe's context list and hash files: the probe runs only if the cue's does.
    let rig = "def cue(ctx: CueContext) -> bool:
    return \"list_files\" in dir(ctx) and \"hash_files\" in dir(ctx)

def probe(ctx: ProbeContext) -> Verdict:
    return Verdict.Fail(\"probe %s %s\" % (\"list_files\" in dir(ctx), \"hash_files\" in dir(ctx)))

def main() -> Rig:
    return Rig().cue(cue).probe(probe)
";
    let dir = common::setup("daily", rig);
    assert_eq!(
        crate::helpers::rig::verdict(dir.path(), &[]),
        ("FAIL".into(), "probe True True".into())
    );
    // The creating function of a shared fixture lists and hashes files too.
    let star = "def create_listing(ctx: SharedFixtureContext) -> dict[str, typing.Any]:\n    return {\"members\": sorted(dir(ctx)), \"files\": ctx.list_files(\"data\").value, \"hash\": ctx.hash_files([\"data\"]).value}\n\n\
LISTING = SharedFixture(create_listing, timeout_in_ms = 30000)\n";
    let judge = "Verdict.Fail(\"%s %s %s\" % (\",\".join(value[\"members\"]), \",\".join(value[\"files\"]), value[\"hash\"] == ctx.hash_files([\"data\"]).value))";
    let rig = fixture_rig("listing.star", "LISTING", judge, 30000);
    let dir = fixture_project(
        &[("a", &rig)],
        &[(".oughta/shared/listing.star", star), ("data/a.txt", "a\n")],
    );
    let (_, found) = readings(dir.path(), &[]);
    assert_eq!(
        found["a"],
        (
            "FAIL".into(),
            "current_time,hash_files,list_files,read_file,run_command data/a.txt True".into()
        )
    );
}

/// The pages whose example cues fingerprint the files their probe reads.
const FINGERPRINTING_PAGES: [&str; 4] = [
    "docs/rig.md",
    "docs/cookbook/manual_check.md",
    "docs/cookbook/pinning.md",
    "docs/cookbook/rust_code.md",
];

/// The git commands the docs used to list and fingerprint files with.
const GIT_LISTING: [&str; 3] = ["ls-files", "ls-tree", "hash-object"];

#[test]
fn docs_fingerprint_with_hash_files() {
    for page in FINGERPRINTING_PAGES {
        let text = file(page);
        assert!(
            text.contains("ctx.hash_files("),
            "{page} doesn't fingerprint with ctx.hash_files"
        );
    }
    // No page or example project lists or fingerprints files with git.
    let mut pages = Vec::new();
    common::markdown_files(&common::root().join("docs"), &mut pages);
    let mut rigs = Vec::new();
    star_files(&common::root().join("examples"), &mut rigs);
    assert!(pages.len() > 20 && rigs.len() > 10, "{pages:?} {rigs:?}");
    for path in pages.iter().chain(&rigs) {
        let text = std::fs::read_to_string(path).unwrap();
        for command in GIT_LISTING {
            for line in text.lines().filter(|l| l.contains(command)) {
                assert!(
                    !line.contains("\"git\"") && !line.contains("git(ctx"),
                    "{} lists or fingerprints files with git: {line}",
                    path.display()
                );
            }
        }
    }
}

/// Every `.star` file under `dir`, except rigs' state.
fn star_files(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap().flatten() {
        let path = entry.path();
        if path.is_dir() {
            if path.file_name().is_some_and(|n| n != "state") {
                star_files(&path, out);
            }
        } else if path.extension().is_some_and(|e| e == "star") {
            out.push(path);
        }
    }
}
