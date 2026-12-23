//! `oughta init`: structure, re-run rules, questions.

use std::io::{IsTerminal, Write};
use std::path::Path;

use crate::cli::{CiSetup, InitArgs, YesNo};
use crate::error::{Error, Result};
use crate::project::{self, Project};

pub const GITIGNORE_LINES: [&str; 2] = ["rigs/*/state/", "run.guard"];

pub fn init(args: &InitArgs, out: &mut dyn Write) -> Result<()> {
    let cwd = std::env::current_dir().map_err(|e| Error::io(".", e))?;
    let cwd = project::canonical(&cwd);
    project::refuse_if_nested_at(&cwd, "init")?;
    let interactive = asks(
        std::io::stdin().is_terminal(),
        std::io::stdout().is_terminal(),
    );

    let creating = !cwd.join(".oughta").is_dir();
    if creating && let Some(parent_root) = cwd.parent().and_then(project::find_root) {
        let shown = relative_display(&parent_root, &cwd);
        if !interactive {
            return Err(Error::InitNested(shown));
        }
        let question = format!(
            "already inside the oughta project at `{shown}`; create a separate project here?"
        );
        if !ask_yes_no(&question, NESTED_DEFAULT, out)? {
            say(out, "Nothing created.")?;
            return Ok(());
        }
    }

    let project = Project { root: cwd };
    create_structure(&project, out)?;
    check_lock(&project)?;
    questions(&project, args, creating, interactive, out)?;
    closing_lines(&project, out)?;
    Ok(())
}

/// Whether init asks its questions: only on a terminal, where the human sees them.
fn asks(stdin_is_terminal: bool, stdout_is_terminal: bool) -> bool {
    stdin_is_terminal && stdout_is_terminal
}

fn create_structure(project: &Project, out: &mut dyn Write) -> Result<()> {
    let dirs = [
        project.oughts_dir(),
        project.dot_dir(),
        project.rigs_dir(),
        project.shared_dir(),
        project.audits_dir(),
    ];
    crate::spec::refuse_oughts_file(&project.root)?;
    for dir in dirs {
        if !dir.is_dir() {
            std::fs::create_dir_all(&dir).map_err(|e| Error::io(&dir, e))?;
            let shown = project::slash_relative(&dir, &project.root);
            say(out, &format!("Created {shown}/"))?;
        }
    }
    let gitignore = project.dot_dir().join(".gitignore");
    let existing = read_optional(&gitignore)?;
    let text = existing.as_deref().unwrap_or_default();
    // A byte order mark, as some Windows editors write, isn't part of the first line.
    let lines = text.trim_start_matches('\u{feff}').lines();
    let missing: Vec<&str> = GITIGNORE_LINES
        .iter()
        .copied()
        // As git reads a line: trailing spaces don't count, leading ones do.
        .filter(|line| !lines.clone().any(|l| l.trim_end_matches(' ') == *line))
        .collect();
    if !missing.is_empty() {
        let eol = line_ending(text);
        let mut new_text = text.to_string();
        if !new_text.is_empty() && !new_text.ends_with('\n') {
            new_text.push_str(eol);
        }
        for line in &missing {
            new_text.push_str(line);
            new_text.push_str(eol);
        }
        write_through(&gitignore, new_text.as_bytes())?;
        let verb = if existing.is_some() {
            "Updated"
        } else {
            "Created"
        };
        say(out, &format!("{verb} .oughta/.gitignore"))?;
    }
    Ok(())
}

fn say(out: &mut dyn Write, line: &str) -> Result<()> {
    writeln!(out, "{line}").map_err(|e| Error::io("<stdout>", e))
}

/// The answers an empty reply takes on a terminal.
const AGENTS_MD_DEFAULT: bool = true;
const CI_DEFAULT: bool = true;
const REPLACE_WORKFLOW_DEFAULT: bool = false;
/// A missing file of the CI setup, when the other is there: adding it changes nothing of yours.
const ADD_WORKFLOW_DEFAULT: bool = true;
const NESTED_DEFAULT: bool = false;

/// Asks on the terminal until the answer is yes or no.
fn ask_yes_no(question: &str, default: bool, out: &mut dyn Write) -> Result<bool> {
    let hint = if default { "[Y/n]" } else { "[y/N]" };
    loop {
        match yes_no(&prompt(&format!("{question} {hint} "), out)?, default) {
            Some(yes) => return Ok(yes),
            None => say(out, "Please answer yes or no.")?,
        }
    }
}

/// A yes/no answer in any case and with any surrounding spaces; an empty one takes the
/// default; `None` for anything else.
fn yes_no(answer: &str, default: bool) -> Option<bool> {
    match answer.trim().to_lowercase().as_str() {
        "" => Some(default),
        "y" | "yes" => Some(true),
        "n" | "no" => Some(false),
        _ => None,
    }
}

/// Shows `text` and reads one answer from the terminal.
fn prompt(text: &str, out: &mut dyn Write) -> Result<String> {
    write!(out, "{text}").map_err(|e| Error::io("<stdout>", e))?;
    out.flush().map_err(|e| Error::io("<stdout>", e))?;
    let mut answer = String::new();
    std::io::stdin()
        .read_line(&mut answer)
        .map_err(|e| Error::io("<stdin>", e))?;
    Ok(answer)
}

fn relative_display(target: &Path, from: &Path) -> String {
    let up = from
        .strip_prefix(target)
        .map(|rest| rest.components().count())
        .unwrap_or(0);
    vec![".."; up].join("/")
}

/// Checks the lock as `run` would: a newer or damaged lock stops `init`. A lock from an older
/// oughta doesn't: `oughta lock` rewrites it, before or after `init`.
fn check_lock(project: &Project) -> Result<()> {
    match crate::lock::Lock::read(&project.lock_file()) {
        Err(Error::LockOlder { .. }) => Ok(()),
        lock => lock.map(|_| ()),
    }
}

/// The AGENTS.md and CI questions: only unsettled ones are asked.
fn questions(
    project: &Project,
    args: &InitArgs,
    creating: bool,
    interactive: bool,
    out: &mut dyn Write,
) -> Result<()> {
    agents_md_question(project, args.agents_md, creating, interactive, out)?;
    ci_question(project, args.ci_setup, creating, interactive, out)
}

const AGENTS_START: &str = "<!-- oughta:start -->";
const AGENTS_END: &str = "<!-- oughta:end -->";

/// The marked `AGENTS.md` section, markers included.
const AGENTS_SECTION: &str = "<!-- oughta:start -->
## oughta
This project uses oughta. The spec in `oughts/` is the source of truth: every requirement, behavior and decision is an ought there. Rigs and state are in `.oughta/`.
Every request, plan or design doc becomes oughts first, test-first, before any code changes. Run `oughta help agents` before doing anything else. If oughta is a dev dependency, run it through the project: `npx oughta help agents`, `uv run oughta help agents`.
Found a bug, friction, or something oughta could do better? Report it on oughta's GitHub: `oughta help feedback`.
<!-- oughta:end -->";

fn agents_md_question(
    project: &Project,
    answer: Option<YesNo>,
    creating: bool,
    interactive: bool,
    out: &mut dyn Write,
) -> Result<()> {
    let path = project.root.join("AGENTS.md");
    // A file that can't be read as text stops init only when it would write the section.
    let current = read_optional(&path);
    if let Ok(Some(text)) = &current
        && let Ok(Some((start, end))) = section_bounds(text)
        && same_lines(&text[start..end], AGENTS_SECTION)
    {
        return Ok(());
    }
    let outdated = matches!(&current, Ok(Some(text)) if marker_at(text, AGENTS_START).is_some());
    let yes = match answer {
        Some(answer) => answer == YesNo::Yes,
        None if interactive => {
            ask_yes_no(agents_md_question_text(outdated), AGENTS_MD_DEFAULT, out)?
        }
        None if creating => true,
        None => {
            let state = if outdated {
                "the oughta section is out of date"
            } else {
                "no oughta section"
            };
            say(
                out,
                &format!(
                    "AGENTS.md: {state}; left as it is (`oughta init --agents-md yes` writes it)."
                ),
            )?;
            false
        }
    };
    if !yes {
        if answer == Some(YesNo::No) && creating {
            say(
                out,
                "AGENTS.md: skipped (`oughta init --agents-md yes` adds the oughta section).",
            )?;
        }
        return Ok(());
    }
    let current = current?;
    let (text, done) = match &current {
        None => (format!("{AGENTS_SECTION}\n"), "Created AGENTS.md"),
        Some(text) => match section_bounds(text)? {
            Some((start, end)) => {
                let section = AGENTS_SECTION.replace('\n', line_ending(text));
                let text = format!("{}{section}{}", &text[..start], &text[end..]);
                (text, "Updated")
            }
            None => {
                let eol = line_ending(text);
                let mut text = text.clone();
                // A byte order mark alone, as some Windows editors save an empty file, is empty.
                if !text.trim_start_matches('\u{feff}').is_empty() {
                    if !text.ends_with('\n') {
                        text.push_str(eol);
                    }
                    text.push_str(eol);
                }
                text.push_str(&AGENTS_SECTION.replace('\n', eol));
                text.push_str(eol);
                (text, "Added")
            }
        },
    };
    write_through(&path, text.as_bytes())?;
    if current.is_some() {
        say(out, &format!("{done} the oughta section in AGENTS.md."))?;
    } else {
        say(out, done)?;
    }
    say(
        out,
        "Agents that read a different file won't see it: point that file at AGENTS.md (CLAUDE.md can import it with the line @AGENTS.md).",
    )
}

fn agents_md_question_text(outdated: bool) -> &'static str {
    if outdated {
        "Update the oughta section in AGENTS.md?"
    } else {
        "Add the oughta section to AGENTS.md (recommended)?"
    }
}

/// Where the marked section starts and ends (markers included), if there is one.
fn section_bounds(text: &str) -> Result<Option<(usize, usize)>> {
    match marker_at(text, AGENTS_START) {
        Some(start) => match marker_at(&text[start..], AGENTS_END) {
            Some(len) => Ok(Some((start, start + len + AGENTS_END.len()))),
            None => Err(Error::AgentsMdMarkers),
        },
        None if marker_at(text, AGENTS_END).is_some() => Err(Error::AgentsMdMarkers),
        None => Ok(None),
    }
}

/// Where the first `marker` on a line of its own starts (spaces and a byte order mark aside):
/// one mentioned among other text on a line is the user's text, not a marker.
fn marker_at(text: &str, marker: &str) -> Option<usize> {
    let mut at = 0;
    for line in text.split_inclusive('\n') {
        if line.trim_start_matches('\u{feff}').trim() == marker {
            return Some(at + line.find(marker).unwrap_or(0));
        }
        at += line.len();
    }
    None
}

/// The file's own line ending, so a CRLF file stays CRLF.
fn line_ending(text: &str) -> &'static str {
    if text.contains("\r\n") { "\r\n" } else { "\n" }
}

/// Equal line by line, so CRLF and LF copies of the same text count as the same.
fn same_lines(a: &str, b: &str) -> bool {
    a.lines().eq(b.lines())
}

const WORKFLOW_PATH: &str = ".github/workflows/oughta.yml";

/// The GitHub Actions workflow (sections 6.1 and 9.5). It installs the `oughta` version in the
/// project's lockfile, read as `ci_version` reads it, or else the version pinned in it: this
/// `oughta`'s.
const WORKFLOW: &str = concat!(
    r#"name: oughta

permissions:
  contents: read

on:
  push:
  pull_request:

concurrency:
  group: ${{ github.workflow }}-${{ github.ref }}
  cancel-in-progress: true

# The oughta version CI installs when neither package-lock.json nor uv.lock has oughta.
env:
  OUGHTA_VERSION: ""#,
    env!("CARGO_PKG_VERSION"),
    r#""

jobs:
  drill:
    strategy:
      fail-fast: false
      matrix:
        os: [ubuntu-latest, macos-latest, windows-latest]
    runs-on: ${{ matrix.os }}
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
      # The version in the project's lockfile, read from the file alone: the project's
      # dependencies aren't installed.
      - name: Choose oughta's version
        id: version
        shell: bash
        run: |
          version= from=
          if [ -f package-lock.json ]; then
            version=$(node -e 'try { const p = JSON.parse(require("fs").readFileSync("package-lock.json", "utf8")).packages["node_modules/oughta"]; if (typeof p.version === "string") console.log(p.version) } catch {}')
            from=package-lock.json
          fi
          if [ -z "$version" ] && [ -f uv.lock ]; then
            version=$(awk '{ sub(/\r$/, "") } /^\[/ { p = ($0 == "[[package]]"); o = 0 } p && $0 == "name = \"oughta\"" { o = 1 } o && /^version = "/ { sub(/^version = "/, ""); sub(/"$/, ""); print; exit }' uv.lock)
            from=uv.lock
          fi
          if [ -z "$version" ]; then
            version=$OUGHTA_VERSION from=.github/workflows/oughta.yml
          fi
          case $version in
            *[!0-9A-Za-z.+-]*) echo "::error::$from gives oughta's version as $version"; exit 1 ;;
          esac
          echo "oughta $version, from $from"
          echo "version=$version" >> "$GITHUB_OUTPUT"
      - name: Install oughta
        if: runner.os != 'Windows'
        env:
          VERSION: ${{ steps.version.outputs.version }}
        run: curl --proto '=https' --tlsv1.2 -LsSf "https://github.com/niemakestuff/oughta/releases/download/v$VERSION/oughta-installer.sh" | sh
      - name: Install oughta
        if: runner.os == 'Windows'
        env:
          VERSION: ${{ steps.version.outputs.version }}
        run: powershell -ExecutionPolicy Bypass -c "irm https://github.com/niemakestuff/oughta/releases/download/v$env:VERSION/oughta-installer.ps1 | iex"
      - run: oughta drill
"#
);

const RERUN_PATH: &str = ".github/workflows/oughta-rerun.yml";

/// Reruns a run of the oughta workflow with a job GitHub never gives a runner (macOS most of
/// all): the same steps as oughta's own `.github/workflows/rerun.yml`.
const RERUN_WORKFLOW: &str = r##"name: oughta rerun

# GitHub sometimes never gives a queued job a runner (on macOS most of all), and drops it after
# about 15 minutes; a job still waiting after 5 minutes often gets one when GitHub tries again
# then. This watches each run of the oughta workflow, starting when it's requested and whenever an attempt
# ends, one watcher per run at a time. Once every job still to run has had no runner for 6
# minutes and nothing else is running, it cancels the run. When the run ends with jobs GitHub
# dropped or a watcher cancelled, it reruns the failed jobs, unless a job failed on its own, a
# person cancelled the run or a newer run replaced it, and watches each rerun the same way, for up
# to 3 hours. It ends successfully whatever GitHub's API answers, and runs no code from the
# repository.
on:
  workflow_run:
    workflows: [oughta]
    types: [requested, completed]

permissions:
  actions: write
  contents: read

# A watcher that starts while another watches the same run waits for it to end.
concurrency:
  group: oughta-rerun-${{ github.event.workflow_run.id }}

jobs:
  watch:
    runs-on: ubuntu-latest
    timeout-minutes: 190
    steps:
      - name: Rerun stranded jobs
        env:
          GH_TOKEN: ${{ github.token }}
          REPO: ${{ github.repository }}
          RUN: ${{ github.event.workflow_run.id }}
          ATTEMPT: ${{ github.event.workflow_run.run_attempt }}
        run: |
          limit=360
          run="repos/$REPO/actions/runs/$RUN"
          # Makes a request up to three times.
          retry() { for _ in 1 2 3; do "$@" && return 0; sleep 10; done; return 1; }
          # Waits for the run's status to be (=) or not be (!=) completed, while there's time.
          wait_for() {
            until status=$(gh api "$run" --jq .status) && [ "$status" "$1" completed ]; do
              [ "$SECONDS" -lt 10800 ] || return 1
              sleep 5
            done
          }
          # Prints who cancelled each cancelled job of the run, from its annotations: github (no
          # runner took it), watcher (a watcher, with the workflow's token), newer (a newer run
          # replaced it) or someone (a person); nothing for a job cancelled before it started.
          cancellers() {
            local url notes
            for url in $(jq -r '.jobs[] | select(.conclusion == "cancelled") | .check_run_url' <<< "$jobs"); do
              notes=$(gh api "repos/${url#*/repos/}/annotations" --jq '.[].message') || return 1
              case "$notes" in
                *"not acquired by Runner"*) echo github ;;
                *"canceled by @github-actions[bot]"*) echo watcher ;;
                *"higher priority waiting request"*) echo newer ;;
                *"canceled by @"*) echo someone ;;
              esac
            done
          }
          # Prints the id of the newest run of the run's workflow for its branch, event and
          # repository: rerunning an older run would cancel that one, in the same concurrency group.
          newest() {
            local info workflow event fork branch runs
            info=$(gh api "$run" --jq '"\(.workflow_id) \(.event) \(.head_repository.full_name) \(.head_branch)"') || return 1
            read -r workflow event fork branch <<< "$info"
            runs=$(gh api -X GET "repos/$REPO/actions/workflows/$workflow/runs" -f branch="$branch" -f event="$event" -f per_page=100) || return 1
            jq -er --arg fork "$fork" '[.workflow_runs[] | select(.head_repository.full_name == $fork)][0].id' <<< "$runs"
          }
          # A later attempt is watched already: by the watcher that started it, or the one its end
          # starts.
          attempt=$(retry gh api "$run" --jq .run_attempt) || attempt=$ATTEMPT
          if [ "$attempt" != "$ATTEMPT" ]; then echo "attempt $ATTEMPT was rerun: nothing to do"; exit 0; fi
          # Watches every rerun it starts. It stops after 3 hours, before the job's timeout-minutes,
          # so it never fails on its own.
          while [ "$SECONDS" -lt 10800 ]; do
            sleep 20
            # A failed request only skips this poll.
            status=$(gh api "$run" --jq .status) || continue
            jobs=$(gh api "$run/jobs?filter=latest&per_page=100") || continue
            counts=$(jq -r --argjson limit "$limit" '.jobs | [
              map(select(.status == "in_progress")),
              map(select(.status == "queued")),
              map(select(.status == "waiting")),
              map(select(.conclusion == "failure" or .conclusion == "timed_out")),
              map(select(.status == "queued" and (.runner_name // "") == "" and now - (.created_at | fromdate) > $limit)),
              map(select(.conclusion == "cancelled"))
            ] | map(length) | @tsv' <<< "$jobs") || continue
            read -r busy queued waiting failed stranded cancelled <<< "$counts"
            if [ "$status" = completed ]; then
              if [ "$failed" -gt 0 ]; then echo "a job failed: not rerunning"; exit 0; fi
              if [ "$cancelled" = 0 ]; then echo "the run is over"; exit 0; fi
              if ! by=$(retry cancellers); then
                echo "::warning::couldn't tell who cancelled the jobs of run $RUN: unless a person did, rerun them by hand"
                exit 0
              fi
              case "$by" in
                *someone*) echo "a person cancelled the run: not rerunning"; exit 0 ;;
                *newer*) echo "a newer run replaced this one: not rerunning"; exit 0 ;;
                *github*|*watcher*) ;;
                *) echo "the run is over"; exit 0 ;;
              esac
              if ! latest=$(retry newest); then
                echo "::warning::couldn't tell whether a newer run replaced run $RUN: unless one did, rerun its failed jobs by hand"
                exit 0
              fi
              if [ "$latest" != "$RUN" ]; then echo "a newer run replaced this one: not rerunning"; exit 0; fi
              echo "jobs got no runner: rerunning the failed jobs"
              if ! retry gh run rerun "$RUN" --failed --repo "$REPO"; then
                echo "::warning::couldn't rerun the failed jobs of run $RUN: rerun them by hand"
                exit 0
              fi
              # Watch the rerun too, once it has started.
              wait_for != || break
              continue
            fi
            if [ "$waiting" -gt 0 ] && [ "$queued" = 0 ] && [ "$busy" = 0 ]; then echo "only an approval is left"; exit 0; fi
            # Only when every job still to run is stranded: a job just queued may yet get a runner.
            if [ "$busy" = 0 ] && [ "$stranded" -gt 0 ] && [ "$stranded" = "$queued" ]; then
              echo "$stranded job(s) got no runner in $limit s: cancelling the run"
              retry gh run cancel "$RUN" --repo "$REPO" || echo "couldn't cancel the run: waiting for it to end"
              # Once it has ended, the next poll reruns it.
              wait_for = || break
            fi
          done
          echo "::warning::stopped watching run $RUN after 3 hours: rerun its stranded jobs by hand if it's still stuck"
"##;

/// The CI setup's files, in the order init reports them.
const WORKFLOWS: [(&str, &str); 2] = [(WORKFLOW_PATH, WORKFLOW), (RERUN_PATH, RERUN_WORKFLOW)];

const CI_NOT_SET_UP: &str =
    "CI: not set up (`oughta init --ci-setup github` adds a GitHub Actions workflow).";

fn ci_question(
    project: &Project,
    answer: Option<CiSetup>,
    creating: bool,
    interactive: bool,
    out: &mut dyn Write,
) -> Result<()> {
    let mut current = Vec::new();
    for (path, _) in WORKFLOWS {
        current.push(read_optional(&project.root.join(path))?);
    }
    // Neither file: the CI question, whose yes adds both. Otherwise each file on its own.
    let mut confirmed = false;
    if current.iter().all(Option::is_none) {
        confirmed = match answer {
            Some(answer) => answer == CiSetup::Github,
            None if interactive => ask_yes_no(CI_QUESTION, CI_DEFAULT, out)?,
            None if creating => CI_DEFAULT,
            None => {
                say(out, CI_NOT_SET_UP)?;
                false
            }
        };
        if !confirmed {
            if answer == Some(CiSetup::None) && creating {
                say(out, CI_NOT_SET_UP)?;
            }
            return Ok(());
        }
    }
    for ((path, text), current) in WORKFLOWS.iter().zip(&current) {
        let decision = Decision {
            answer,
            interactive,
            confirmed,
        };
        workflow_file(project, path, text, current.as_deref(), decision, out)?;
    }
    Ok(())
}

/// How a missing or out-of-date file of the CI setup gets decided.
#[derive(Clone, Copy)]
struct Decision {
    answer: Option<CiSetup>,
    interactive: bool,
    /// The CI question was just answered yes.
    confirmed: bool,
}

/// Writes one file of the CI setup if it's missing or differs, and it's wanted.
fn workflow_file(
    project: &Project,
    path: &str,
    text: &str,
    current: Option<&str>,
    decision: Decision,
    out: &mut dyn Write,
) -> Result<()> {
    let decide = |question: String, default: bool, out: &mut dyn Write| -> Result<bool> {
        Ok(match decision.answer {
            Some(answer) => answer == CiSetup::Github,
            None if decision.confirmed => true,
            None if decision.interactive => ask_yes_no(&question, default, out)?,
            None => false,
        })
    };
    // A byte order mark, as some Windows editors write, isn't a difference.
    let write = match current.map(|t| t.trim_start_matches('\u{feff}')) {
        Some(existing) if same_lines(existing, text) => return Ok(()),
        Some(existing) => {
            say(
                out,
                &format!(
                    "{path} differs from the one this oughta writes (- yours, + this version's):"
                ),
            )?;
            for line in line_diff(existing, text) {
                say(out, &line)?;
            }
            decide(format!("Replace {path}?"), REPLACE_WORKFLOW_DEFAULT, out)?
        }
        None => decide(format!("Add {path}?"), ADD_WORKFLOW_DEFAULT, out)?,
    };
    if !write {
        let note = if current.is_some() {
            format!("Left {path} as it is (`oughta init --ci-setup github` replaces it).")
        } else {
            format!("Didn't add {path} (`oughta init --ci-setup github` adds it).")
        };
        return say(out, &note);
    }
    let file = project.root.join(path);
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir).map_err(|e| Error::io(dir, e))?;
    }
    write_through(&file, text.as_bytes())?;
    let verb = if current.is_some() {
        "Replaced"
    } else {
        "Created"
    };
    say(out, &format!("{verb} {path}"))
}

const CI_QUESTION: &str = "Run oughta's checks on GitHub Actions (recommended)?";

/// Writes atomically to the file `path` points at, so a symlink stays one, even when its file
/// doesn't exist yet.
fn write_through(path: &Path, bytes: &[u8]) -> Result<()> {
    let mut target = path.to_path_buf();
    // A bound, for a loop of links.
    for _ in 0..40 {
        let Ok(link) = std::fs::read_link(&target) else {
            break;
        };
        target = target.parent().unwrap_or(Path::new("")).join(link);
    }
    crate::fsutil::write_atomic(&target, bytes)
}

fn read_optional(path: &Path) -> Result<Option<String>> {
    match std::fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(Error::io(path, e)),
    }
}

/// A plain line diff (longest common subsequence): `- ` old lines, `+ ` new ones, `  ` both.
fn line_diff(old: &str, new: &str) -> Vec<String> {
    let a: Vec<&str> = old.lines().collect();
    let b: Vec<&str> = new.lines().collect();
    // lcs[i][j]: length of the longest common subsequence of a[i..] and b[j..].
    let mut lcs = vec![vec![0usize; b.len() + 1]; a.len() + 1];
    for i in (0..a.len()).rev() {
        for j in (0..b.len()).rev() {
            lcs[i][j] = if a[i] == b[j] {
                lcs[i + 1][j + 1] + 1
            } else {
                lcs[i + 1][j].max(lcs[i][j + 1])
            };
        }
    }
    let (mut i, mut j) = (0, 0);
    let mut lines = Vec::new();
    while i < a.len() || j < b.len() {
        if i < a.len() && j < b.len() && a[i] == b[j] {
            lines.push(format!("  {}", a[i]));
            i += 1;
            j += 1;
        } else if i < a.len() && (j == b.len() || lcs[i + 1][j] >= lcs[i][j + 1]) {
            lines.push(format!("- {}", a[i]));
            i += 1;
        } else {
            lines.push(format!("+ {}", b[j]));
            j += 1;
        }
    }
    lines
}

fn closing_lines(project: &Project, out: &mut dyn Write) -> Result<()> {
    let empty = crate::spec::Spec::load(&project.root).is_ok_and(|s| s.oughts.is_empty());
    if empty {
        // Yellow, as the stream shows styles: on a terminal, not where output is piped.
        let style = anstyle::Style::new().fg_color(Some(anstyle::AnsiColor::Yellow.into()));
        say(out, "")?;
        // Who reviews what, said once at setup: the person reads the requirements, not the checks.
        say(
            out,
            "You review the requirements in oughts/; the checks are your agent's job.",
        )?;
        say(
            out,
            "Want the checks reviewed? Ask your agent for an audit, e.g. before a release.",
        )?;
        say(
            out,
            &format!(
                "{}Existing tests or docs? Ask your agent to move them into oughta.{}",
                style.render(),
                style.render_reset()
            ),
        )?;
    }
    Ok(())
}

/// Where the `oughta` version CI installs comes from.
#[derive(Debug, PartialEq, Eq)]
enum CiSource {
    Workflow,
    PackageLock,
    UvLock,
}

/// The warning for a project whose CI installs another `oughta` version than this one, if it
/// does: the line says both versions, where CI's comes from, and how to make them the same.
pub fn ci_version_warning(root: &Path) -> Option<String> {
    let (ci, source) = ci_version(root)?;
    let this = env!("CARGO_PKG_VERSION");
    if ci == this {
        return None;
    }
    let (from, fix) = match source {
        CiSource::Workflow => (
            format!("pinned in {WORKFLOW_PATH}"),
            "run `oughta init` to update the workflow".to_string(),
        ),
        CiSource::PackageLock => (
            "from package-lock.json".to_string(),
            format!(
                "run oughta through the project (`npx oughta`), or update package-lock.json (`npm install --save-dev oughta@{this}`)"
            ),
        ),
        CiSource::UvLock => (
            "from uv.lock".to_string(),
            format!(
                "run oughta through the project (`uv run oughta`), or update uv.lock (`uv add --dev oughta=={this}`)"
            ),
        ),
    };
    Some(format!(
        "warning: CI runs oughta {ci}, {from}, and this is {this}: {fix}."
    ))
}

/// The `oughta` version the project's workflow installs, found as the workflow finds it: the
/// lockfile's, else the one pinned as `OUGHTA_VERSION`. None without a workflow, or with one
/// that has no `OUGHTA_VERSION`.
fn ci_version(root: &Path) -> Option<(String, CiSource)> {
    let workflow = std::fs::read_to_string(root.join(WORKFLOW_PATH)).ok()?;
    let pinned = workflow.lines().find_map(|line| {
        let value = line.trim().strip_prefix("OUGHTA_VERSION:")?.trim();
        Some(value.trim_matches(|c| c == '"' || c == '\'').to_string())
    })?;
    if let Some(version) = package_lock_version(root) {
        return Some((version, CiSource::PackageLock));
    }
    if let Some(version) = uv_lock_version(root) {
        return Some((version, CiSource::UvLock));
    }
    Some((pinned, CiSource::Workflow))
}

/// `packages["node_modules/oughta"].version` in package-lock.json, as the workflow's `node`
/// reads it: nothing from a file that isn't JSON.
fn package_lock_version(root: &Path) -> Option<String> {
    let text = std::fs::read_to_string(root.join("package-lock.json")).ok()?;
    let lock: serde_json::Value = serde_json::from_str(&text).ok()?;
    let version = lock["packages"]["node_modules/oughta"]["version"].as_str()?;
    (!version.is_empty()).then(|| version.to_string())
}

/// The version of the `[[package]]` named oughta in uv.lock, as the workflow's `awk` reads it:
/// line by line, its `name` line before its `version` line.
fn uv_lock_version(root: &Path) -> Option<String> {
    let bytes = std::fs::read(root.join("uv.lock")).ok()?;
    let text = String::from_utf8_lossy(&bytes);
    let (mut package, mut oughta) = (false, false);
    for line in text.split('\n') {
        let line = line.strip_suffix('\r').unwrap_or(line);
        if line.starts_with('[') {
            package = line == "[[package]]";
            oughta = false;
        }
        if package && line == "name = \"oughta\"" {
            oughta = true;
        }
        if oughta && let Some(rest) = line.strip_prefix("version = \"") {
            let version = rest.strip_suffix('"').unwrap_or(rest);
            return (!version.is_empty()).then(|| version.to_string());
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn init_terminal_questions() {
        // An empty answer: AGENTS.md and CI yes (on a re-run too), replacing a differing
        // workflow and creating a project inside another no.
        assert_eq!(
            [
                AGENTS_MD_DEFAULT,
                CI_DEFAULT,
                REPLACE_WORKFLOW_DEFAULT,
                ADD_WORKFLOW_DEFAULT,
                NESTED_DEFAULT
            ],
            [true, true, false, true, false]
        );
        assert_eq!(
            CI_QUESTION,
            "Run oughta's checks on GitHub Actions (recommended)?"
        );
        // The AGENTS.md question says whether the section is missing or out of date.
        assert_eq!(
            agents_md_question_text(false),
            "Add the oughta section to AGENTS.md (recommended)?"
        );
        assert_eq!(
            agents_md_question_text(true),
            "Update the oughta section in AGENTS.md?"
        );
        for default in [true, false] {
            assert_eq!(yes_no("\n", default), Some(default));
            assert_eq!(yes_no("  ", default), Some(default));
        }
        // Answers in any case, trimmed.
        for (answer, yes) in [("y", true), (" YES\r\n", true), ("Yes", true)] {
            assert_eq!(yes_no(answer, !yes), Some(yes), "{answer:?}");
        }
        for (answer, yes) in [("n", false), ("No\n", false), (" NO ", false)] {
            assert_eq!(yes_no(answer, !yes), Some(yes), "{answer:?}");
        }
        // Anything else asks again.
        for answer in ["maybe", "yess", "1", "github", "none"] {
            assert_eq!(yes_no(answer, true), None, "{answer:?}");
        }
    }
}

#[cfg(all(test, rigs))]
#[path = "../.oughta/rigs/init_asks_only_on_a_terminal/unit.rs"]
mod init_asks_only_on_a_terminal;

#[cfg(all(test, rigs))]
#[path = "../.oughta/rigs/init_ci_workflow_drills_on_three_systems/unit.rs"]
mod init_ci_workflow_drills_on_three_systems;

#[cfg(all(test, rigs))]
#[path = "../.oughta/rigs/init_diff_marks_lines/unit.rs"]
mod init_diff_marks_lines;
