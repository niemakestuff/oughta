use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

use wait_timeout::ChildExt;

use crate::common;
use common::{assert_has, file};

/// Plays `gh`: each call of a kind (attempt, status, jobs, notes, info, runs, cancel, rerun) answers
/// with the next line of `$FAKE/KIND`, the last line answering every later call, and is logged to
/// `$FAKE/calls`. A jobs answer lists jobs as `status/conclusion/seconds since created`, with
/// `/none` after a completed job no runner took, each job's check run numbered from 0; a notes
/// answer is a check run's annotations; an info answer is the run's workflow, event, repository
/// and branch; a runs answer lists the workflow's runs, newest first, as `id/repository`; `fail`
/// fails the request and `garbage` answers with something that isn't JSON.
const FAKE_GH: &str = r#"#!/usr/bin/env bash
case "$*" in
  "run cancel "*) kind=cancel ;;
  "run rerun "*) kind=rerun ;;
  "api -X GET "*) kind=runs ;;
  *head_branch*) kind=info ;;
  api\ */annotations*) kind=notes ;;
  api\ */jobs*) kind=jobs ;;
  *"--jq .run_attempt") kind=attempt ;;
  *"--jq .status") kind=status ;;
  *) echo "unexpected: gh $*" >&2; exit 2 ;;
esac
lines=()
while IFS= read -r line; do lines+=("$line"); done < "$FAKE/$kind"
answer=${lines[0]}
if [ "${#lines[@]}" -gt 1 ]; then printf '%s\n' "${lines[@]:1}" > "$FAKE/$kind"; fi
printf '%s %s\t%s\n' "$kind" "$answer" "$*" >> "$FAKE/calls"
case "$answer" in
  fail) echo "HTTP 502: Bad Gateway" >&2; exit 1 ;;
  garbage) echo "<html>busy</html>" ;;
  ok) ;;
  *)
    if [ "$kind" = runs ]; then
      jq -n --arg runs "$answer" '{workflow_runs: [$runs | splits(" ") | split("/") | {
        id: (.[0] | tonumber),
        head_repository: {full_name: (.[1] + "/" + .[2])}
      }]}'
    elif [ "$kind" = jobs ]; then
      jq -n --arg jobs "$answer" '{jobs: ([$jobs | splits(" ")] | to_entries | map(.key as $i | .value | split("/") | {
        status: .[0],
        conclusion: (if .[1] == "" then null else .[1] end),
        runner_name: (if .[3] != "none" and (.[0] == "in_progress" or .[0] == "completed") then "runner" else "" end),
        created_at: (now - (.[2] | tonumber) | todate),
        completed_at: (if .[0] == "completed" then now | todate else null end),
        check_run_url: "https://api.github.com/repos/o/r/check-runs/\($i)"
      }))}'
    else
      echo "$answer"
    fi
    ;;
esac
"#;

const FAKE_SLEEP: &str = "#!/usr/bin/env bash\nprintf 'sleep %s\\n' \"$*\" >> \"$FAKE/calls\"\n";

/// A job queued with no runner for longer than the watcher waits, the run's others succeeded.
const STRANDED: &str = "completed/success/500 queued//370";

/// That job, once the watcher cancelled the run.
const CANCELLED: &str = "completed/success/500 completed/cancelled/380/none";

/// A job GitHub dropped after 15 minutes with no runner while another ran, and one that never
/// started because of it.
const DROPPED: &str =
    "completed/success/900 completed/cancelled/900/none completed/cancelled/0/none";

/// The rerun, under way and done.
const RERUNNING: &str = "completed/success/900 in_progress//30";
const DONE: &str = "completed/success/900 completed/success/60";

/// What GitHub notes on a cancelled job, depending on who cancelled it.
const BY_WATCHER: &str = "The run was canceled by @github-actions[bot].";
const BY_GITHUB: &str =
    "The job was not acquired by Runner of type hosted even after multiple attempts";
const BY_NEWER: &str =
    "Canceling since a higher priority waiting request for ci-refs/heads/main exists";
const BY_PERSON: &str = "The run was canceled by @someone.";

/// The seconds the watcher watches for: 3 hours.
const WATCHED: u32 = 10800;

/// Bash as GitHub Actions runs a step: Git Bash on Windows, never WSL's.
fn bash() -> Option<PathBuf> {
    if cfg!(windows) {
        let git = PathBuf::from(r"C:\Program Files\Git\bin\bash.exe");
        return git.is_file().then_some(git);
    }
    let found = Command::new("bash")
        .arg("--version")
        .output()
        .is_ok_and(|o| o.status.success());
    found.then(|| PathBuf::from("bash"))
}

fn has_jq() -> bool {
    Command::new("jq")
        .arg("--version")
        .output()
        .is_ok_and(|o| o.status.success())
}

/// The script of the workflow's one `run: |` step, as GitHub runs it.
fn step_script(workflow: &str) -> String {
    let start = workflow.find("        run: |\n").expect("a run step") + "        run: |\n".len();
    workflow[start..]
        .lines()
        .map(|l| format!("{}\n", l.strip_prefix("          ").unwrap_or(l)))
        .collect()
}

/// What the API answers, what the watcher must do and say.
struct Scenario {
    name: &'static str,
    /// The attempt the watcher was started for is 1.
    attempt: &'static [&'static str],
    status: &'static [&'static str],
    jobs: &'static [&'static str],
    notes: &'static [&'static str],
    info: &'static [&'static str],
    runs: &'static [&'static str],
    cancel: &'static [&'static str],
    rerun: &'static [&'static str],
    /// Seconds the step has run when the script starts (bash's `SECONDS`): 100 s before it stops
    /// watching by default, so a script that doesn't stop on its own soon stops at that limit.
    seconds: u32,
    /// The cancel and rerun requests, in order, with their answers.
    actions: &'static [&'static str],
    says: &'static [&'static str],
}

const OK: &[&str] = &["ok"];

fn scenarios() -> Vec<Scenario> {
    let base = || Scenario {
        name: "",
        attempt: &["1"],
        status: &[],
        jobs: &[],
        notes: &[BY_WATCHER],
        info: &["42 push o/r main"],
        // A fork's newer run of a branch of the same name doesn't count.
        runs: &["9/fork/r 7/o/r 5/o/r"],
        cancel: OK,
        rerun: OK,
        seconds: WATCHED - 100,
        actions: &[],
        says: &[],
    };
    vec![
        Scenario {
            name: "the run finishes",
            status: &["in_progress", "in_progress", "completed"],
            jobs: &[
                "in_progress//100 queued//50",
                "in_progress//150 in_progress//100",
                DONE,
            ],
            says: &["the run is over"],
            ..base()
        },
        Scenario {
            name: "a job gets a runner after 5 minutes",
            status: &["in_progress", "in_progress", "completed"],
            jobs: &[
                "completed/success/600 queued//350",
                "completed/success/620 in_progress//370",
                DONE,
            ],
            says: &["the run is over"],
            ..base()
        },
        Scenario {
            name: "a job gets no runner, the others succeeded",
            // Polled, waited for the cancel; polled, waited for the rerun to start; polled twice.
            status: &[
                "in_progress",
                "in_progress",
                "completed",
                "completed",
                "completed",
                "queued",
                "in_progress",
                "completed",
            ],
            jobs: &[STRANDED, CANCELLED, RERUNNING, DONE],
            actions: &["cancel ok", "rerun ok"],
            says: &[
                "1 job(s) got no runner in 360 s: cancelling the run",
                "jobs got no runner: rerunning the failed jobs",
                "the run is over",
            ],
            ..base()
        },
        Scenario {
            name: "a job gets no runner while another runs, and GitHub drops it",
            status: &[
                "in_progress",
                "completed",
                "queued",
                "in_progress",
                "completed",
            ],
            jobs: &["in_progress//400 queued//370", DROPPED, RERUNNING, DONE],
            notes: &[BY_GITHUB, ""],
            actions: &["rerun ok"],
            says: &[
                "jobs got no runner: rerunning the failed jobs",
                "the run is over",
            ],
            ..base()
        },
        Scenario {
            name: "a job just queued holds the cancel back",
            status: &["in_progress", "in_progress", "completed"],
            jobs: &[
                "queued//370 queued//30",
                "in_progress//400 in_progress//60",
                DONE,
            ],
            says: &["the run is over"],
            ..base()
        },
        Scenario {
            name: "a newer run replaced it",
            status: &["completed"],
            jobs: &["completed/cancelled/300 completed/cancelled/300/none"],
            notes: &[BY_NEWER],
            says: &["a newer run replaced this one: not rerunning"],
            ..base()
        },
        Scenario {
            name: "a newer run started for the branch since",
            status: &["completed"],
            jobs: &[DROPPED],
            notes: &[BY_GITHUB, ""],
            runs: &["8/o/r 7/o/r"],
            says: &["a newer run replaced this one: not rerunning"],
            ..base()
        },
        Scenario {
            name: "newer runs can't be listed",
            status: &["completed"],
            jobs: &[DROPPED],
            notes: &[BY_GITHUB, ""],
            runs: &["fail"],
            says: &[
                "::warning::couldn't tell whether a newer run replaced run 7: unless one did, rerun its failed jobs by hand",
            ],
            ..base()
        },
        Scenario {
            name: "a person cancelled it while a job had no runner",
            status: &["completed"],
            jobs: &["completed/success/500 completed/cancelled/500/none"],
            notes: &[BY_PERSON],
            says: &["a person cancelled the run: not rerunning"],
            ..base()
        },
        Scenario {
            name: "a job gets no runner, another failed",
            status: &["in_progress", "completed", "completed"],
            jobs: &[
                "completed/failure/500 queued//370",
                "completed/failure/500 completed/cancelled/380/none",
            ],
            actions: &["cancel ok"],
            says: &["a job failed: not rerunning"],
            ..base()
        },
        Scenario {
            name: "a job gets no runner, another timed out",
            status: &["in_progress", "completed", "completed"],
            jobs: &[
                "completed/timed_out/500 queued//370",
                "completed/timed_out/500 completed/cancelled/380/none",
            ],
            actions: &["cancel ok"],
            says: &["a job failed: not rerunning"],
            ..base()
        },
        Scenario {
            name: "a job gets no runner in four attempts",
            // Each attempt: polled, waited for the cancel, polled, waited for the rerun to start.
            status: &[
                "in_progress",
                "completed",
                "completed",
                "queued",
                "in_progress",
                "completed",
                "completed",
                "queued",
                "in_progress",
                "completed",
                "completed",
                "queued",
                "in_progress",
                "completed",
                "completed",
                "queued",
                "completed",
            ],
            jobs: &[
                STRANDED, CANCELLED, STRANDED, CANCELLED, STRANDED, CANCELLED, STRANDED, CANCELLED,
                DONE,
            ],
            actions: &[
                "cancel ok",
                "rerun ok",
                "cancel ok",
                "rerun ok",
                "cancel ok",
                "rerun ok",
                "cancel ok",
                "rerun ok",
            ],
            says: &["the run is over"],
            ..base()
        },
        Scenario {
            name: "a later attempt replaced the one it was started for",
            attempt: &["2"],
            says: &["attempt 1 was rerun: nothing to do"],
            ..base()
        },
        Scenario {
            name: "only an approval is left",
            status: &["waiting"],
            jobs: &["completed/success/100 waiting//50"],
            says: &["only an approval is left"],
            ..base()
        },
        Scenario {
            name: "requests fail now and then",
            // The attempt can't be read, a failed poll, a failed and a garbled jobs list, then as
            // above, with a failed request in each wait and in reading the annotations.
            attempt: &["fail"],
            status: &[
                "fail",
                "in_progress",
                "in_progress",
                "in_progress",
                "fail",
                "completed",
                "completed",
                "fail",
                "completed",
                "queued",
                "in_progress",
                "completed",
            ],
            jobs: &["fail", "garbage", STRANDED, CANCELLED, RERUNNING, DONE],
            notes: &["fail", BY_WATCHER],
            info: &["fail", "42 push o/r main"],
            runs: &["garbage", "9/fork/r 7/o/r"],
            cancel: &["fail", "ok"],
            rerun: &["fail", "ok"],
            actions: &["cancel fail", "cancel ok", "rerun fail", "rerun ok"],
            says: &["the run is over"],
            ..base()
        },
        Scenario {
            name: "the cancel can't be requested",
            // GitHub drops the job itself in the end.
            status: &[
                "in_progress",
                "in_progress",
                "completed",
                "completed",
                "queued",
                "completed",
            ],
            jobs: &[STRANDED, DROPPED, DONE],
            notes: &[BY_GITHUB, ""],
            cancel: &["fail"],
            actions: &["cancel fail", "cancel fail", "cancel fail", "rerun ok"],
            says: &[
                "couldn't cancel the run: waiting for it to end",
                "the run is over",
            ],
            ..base()
        },
        Scenario {
            name: "the rerun can't be requested",
            status: &["completed"],
            jobs: &[DROPPED],
            notes: &[BY_GITHUB, ""],
            rerun: &["fail"],
            actions: &["rerun fail", "rerun fail", "rerun fail"],
            says: &["::warning::couldn't rerun the failed jobs of run 7: rerun them by hand"],
            ..base()
        },
        Scenario {
            name: "the annotations can't be read",
            status: &["completed"],
            jobs: &[DROPPED],
            notes: &["fail"],
            says: &[
                "::warning::couldn't tell who cancelled the jobs of run 7: unless a person did, rerun them by hand",
            ],
            ..base()
        },
        Scenario {
            name: "3 hours are up",
            seconds: WATCHED,
            says: &[
                "::warning::stopped watching run 7 after 3 hours: rerun its stranded jobs by hand if it's still stuck",
            ],
            ..base()
        },
        Scenario {
            name: "3 hours are up while the cancel is awaited",
            status: &["in_progress"],
            jobs: &[STRANDED],
            seconds: WATCHED - 5,
            actions: &["cancel ok"],
            says: &[
                "::warning::stopped watching run 7 after 3 hours: rerun its stranded jobs by hand if it's still stuck",
            ],
            ..base()
        },
    ]
}

/// What the watcher did: its exit code, stdout, stderr and the calls the fakes logged.
struct Watched {
    code: i32,
    out: String,
    err: String,
    calls: Vec<String>,
}

/// Runs the watcher's script as GitHub runs a step (`bash -e`), against the scenario's answers.
fn watch(bash: &Path, script: &str, s: &Scenario) -> Watched {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    let fakes = dir.join("bin");
    std::fs::create_dir(&fakes).unwrap();
    // A native jq.exe writes CRLF unless told --binary; the runner's jq writes LF, as the script
    // expects.
    let jq = if cfg!(windows) {
        let found = Command::new(bash)
            .args(["--noprofile", "--norc", "-c", "command -v jq"])
            .output()
            .unwrap();
        let path = String::from_utf8_lossy(&found.stdout).trim().to_string();
        format!(
            "#!/usr/bin/env bash
exec '{path}' --binary \"$@\"
"
        )
    } else {
        String::new()
    };
    let mut fakes_to_write = vec![("gh", FAKE_GH), ("sleep", FAKE_SLEEP)];
    if !jq.is_empty() {
        fakes_to_write.push(("jq", &jq));
    }
    for (name, text) in fakes_to_write {
        let path = fakes.join(name);
        std::fs::write(&path, text).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
    }
    for (kind, answers) in [
        ("status", s.status),
        ("attempt", s.attempt),
        ("jobs", s.jobs),
        ("notes", s.notes),
        ("info", s.info),
        ("runs", s.runs),
        ("cancel", s.cancel),
        ("rerun", s.rerun),
    ] {
        let text: String = answers.iter().map(|a| format!("{a}\n")).collect();
        std::fs::write(dir.join(kind), text).unwrap();
    }
    std::fs::write(dir.join("calls"), "").unwrap();
    std::fs::write(dir.join("watch.sh"), script).unwrap();
    // The fakes go first on PATH from within bash: Git Bash puts its own tools first.
    let mut command = Command::new(bash);
    command
        .args([
            "--noprofile",
            "--norc",
            "-c",
            "PATH=\"$PWD/bin:$PATH\" exec bash --noprofile --norc -e watch.sh",
        ])
        .current_dir(dir)
        .env("FAKE", dir.to_string_lossy().replace('\\', "/"))
        .env("REPO", "o/r")
        .env("RUN", "7")
        .env("ATTEMPT", "1")
        .env("SECONDS", s.seconds.to_string())
        .stdin(Stdio::null())
        .stdout(std::fs::File::create(dir.join("stdout")).unwrap())
        .stderr(std::fs::File::create(dir.join("stderr")).unwrap());
    let mut child = command.spawn().unwrap();
    let read = |name: &str| std::fs::read_to_string(dir.join(name)).unwrap();
    let Some(status) = child.wait_timeout(Duration::from_secs(300)).unwrap() else {
        let _ = child.kill();
        let _ = child.wait();
        panic!(
            "{}: the watcher didn't stop\n{}\ncalls:\n{}",
            s.name,
            read("stdout"),
            read("calls")
        );
    };
    Watched {
        code: status.code().unwrap_or(-1),
        out: read("stdout"),
        err: read("stderr"),
        calls: read("calls").lines().map(str::to_string).collect(),
    }
}

/// Whether a logged call of a kind made the request it must have, or None for the fake sleeps.
fn made_its_request(kind: &str, args: &str) -> Option<bool> {
    let expected = match kind {
        "attempt" => "api repos/o/r/actions/runs/7 --jq .run_attempt",
        "status" => "api repos/o/r/actions/runs/7 --jq .status",
        "jobs" => "api repos/o/r/actions/runs/7/jobs?filter=latest&per_page=100",
        // A check run's annotations, from its URL.
        "notes" => {
            let id = args
                .strip_prefix("api repos/o/r/check-runs/")
                .and_then(|rest| rest.strip_suffix("/annotations --jq .[].message"));
            return Some(id.is_some_and(|id| id.parse::<u32>().is_ok()));
        }
        "info" => {
            r#"api repos/o/r/actions/runs/7 --jq "\(.workflow_id) \(.event) \(.head_repository.full_name) \(.head_branch)""#
        }
        "runs" => {
            "api -X GET repos/o/r/actions/workflows/42/runs -f branch=main -f event=push -f per_page=100"
        }
        "cancel" => "run cancel 7 --repo o/r",
        "rerun" => "run rerun 7 --failed --repo o/r",
        _ => return None,
    };
    Some(args == expected)
}

fn check(s: &Scenario, w: &Watched) {
    let context = format!(
        "{}: exit {}\nstdout:\n{}\nstderr:\n{}\ncalls:\n{}",
        s.name,
        w.code,
        w.out,
        w.err,
        w.calls.join("\n")
    );
    // It ends successfully, whatever the API answers.
    assert_eq!(w.code, 0, "{context}");
    for line in s.says {
        assert!(
            w.out.lines().any(|l| l == *line),
            "says {line:?}\n{context}"
        );
    }
    assert_eq!(
        w.out.contains("::warning::"),
        s.says.iter().any(|l| l.starts_with("::warning::")),
        "a warning only when a rerun can't be requested or ruled out\n{context}"
    );
    // The script itself never errs: the only errors are the API's.
    for line in w.err.lines() {
        assert!(
            line == "HTTP 502: Bad Gateway" || line.starts_with("jq: "),
            "{line:?}\n{context}"
        );
    }
    let actions: Vec<&str> = w
        .calls
        .iter()
        .filter(|c| c.starts_with("cancel ") || c.starts_with("rerun "))
        .map(|c| c.split('\t').next().unwrap())
        .collect();
    assert_eq!(actions, s.actions, "{context}");
    for call in &w.calls {
        let (what, args) = call.split_once('\t').unwrap_or((call, ""));
        match made_its_request(what.split(' ').next().unwrap(), args) {
            Some(made) => assert!(made, "{args:?}\n{context}"),
            // Polls every 20 seconds, checks every 5 while waiting, tries again after 10.
            None => assert!(
                ["sleep 20", "sleep 5", "sleep 10"].contains(&what),
                "{what}\n{context}"
            ),
        }
    }
    // The first poll waits 20 seconds, so the run's jobs exist.
    if let Some(first) = w.calls.iter().position(|c| c.starts_with("status ")) {
        assert_eq!(w.calls[first - 1], "sleep 20", "{context}");
    }
    // Every scripted answer was played: none of them made it stop early.
    for (kind, answers) in [("status", s.status), ("jobs", s.jobs)] {
        let prefix = format!("{kind} ");
        let played = w.calls.iter().filter(|c| c.starts_with(&prefix)).count();
        assert!(
            played >= answers.len(),
            "{played} of {} {kind} answers played\n{context}",
            answers.len()
        );
    }
}

#[test]
fn stranded_jobs_rerun() {
    let rerun = file(".github/workflows/rerun.yml");
    assert_has(
        "rerun.yml",
        &rerun,
        &[
            // Alongside every CI and release run, from the start and whenever an attempt ends:
            // GitHub sends no requested event for a rerun.
            "  workflow_run:\n    workflows: [ci, release]\n    types: [requested, completed]\n",
            // One watcher per run at a time.
            "\nconcurrency:\n  group: rerun-${{ github.event.workflow_run.id }}\n",
            // Above the 3 hours it watches for, so it never times out.
            "    timeout-minutes: 190\n",
            // It can cancel and rerun runs, and nothing else.
            "\npermissions:\n  actions: write\n  contents: read\n",
        ],
    );
    // No job widens or replaces those permissions.
    assert_eq!(
        rerun.matches("permissions:").count(),
        1,
        "rerun.yml sets permissions twice"
    );
    assert!(!rerun.contains("write-all"), "rerun.yml grants write-all");
    assert!(
        !rerun.contains("actions/checkout"),
        "rerun.yml runs no code from the repository"
    );
    // Nothing from the event is pasted into the script, where a branch name could run as code:
    // only the run's id and attempt reach it, through env; the rest it asks the API for.
    assert!(
        rerun.contains("RUN: ${{ github.event.workflow_run.id }}")
            && rerun.contains("ATTEMPT: ${{ github.event.workflow_run.run_attempt }}")
            && rerun.matches("github.event").count() == 3
            && !step_script(&rerun).contains("${{"),
        "only the run's id and attempt reach the script, through env"
    );

    let Some(bash) = bash() else {
        println!("bash isn't installed; skipped");
        return;
    };
    if !has_jq() {
        println!("jq isn't installed; skipped");
        return;
    }
    let script = step_script(&rerun);
    for s in scenarios() {
        check(&s, &watch(&bash, &script, &s));
    }
}
