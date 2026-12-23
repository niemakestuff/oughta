use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

use wait_timeout::ChildExt;

use crate::common;
use common::{assert_has, file};

/// Plays `gh`: each call of a kind (status, jobs, cancel, rerun) answers with the next line of
/// `$FAKE/KIND`, the last line answering every later call, and is logged to `$FAKE/calls`. A jobs
/// answer lists jobs as `status/conclusion/seconds since created`; `fail` fails the request and
/// `garbage` answers with something that isn't JSON.
const FAKE_GH: &str = r#"#!/usr/bin/env bash
case "$1 $2" in
  "run cancel") kind=cancel ;;
  "run rerun") kind=rerun ;;
  api\ */jobs*) kind=jobs ;;
  api\ *) kind=status ;;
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
    if [ "$kind" = jobs ]; then
      jq -n --arg jobs "$answer" '{jobs: [$jobs | splits(" ") | split("/") | {
        status: .[0],
        conclusion: (if .[1] == "" then null else .[1] end),
        runner_name: (if .[0] == "in_progress" or .[0] == "completed" then "runner" else null end),
        created_at: (now - (.[2] | tonumber) | todate)
      }]}'
    else
      echo "$answer"
    fi
    ;;
esac
"#;

const FAKE_SLEEP: &str = "#!/usr/bin/env bash\nprintf 'sleep %s\\n' \"$*\" >> \"$FAKE/calls\"\n";

/// A job queued with no runner for longer than the watcher waits, the run's others succeeded.
const STRANDED: &str = "completed/success/500 queued//370";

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
    status: &'static [&'static str],
    jobs: &'static [&'static str],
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
        status: &[],
        jobs: &[],
        cancel: OK,
        rerun: OK,
        seconds: 2900,
        actions: &[],
        says: &[],
    };
    vec![
        Scenario {
            name: "the run finishes",
            status: &["in_progress", "in_progress", "completed"],
            jobs: &[
                "in_progress//100 queued//50",
                "completed/success/200 in_progress//150",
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
            ],
            says: &["the run is over"],
            ..base()
        },
        Scenario {
            name: "a job gets no runner, the others succeeded",
            // Polled, waited for the cancel, waited for the rerun to start, polled twice.
            status: &[
                "in_progress",
                "in_progress",
                "completed",
                "completed",
                "queued",
                "in_progress",
                "completed",
            ],
            jobs: &[STRANDED, "completed/success/900 in_progress//30"],
            actions: &["cancel ok", "rerun ok"],
            says: &[
                "1 job(s) got no runner in 360 s: cancelling the run",
                "the run is over",
            ],
            ..base()
        },
        Scenario {
            name: "a job gets no runner while another is running",
            status: &["in_progress", "in_progress", "completed"],
            jobs: &[
                "in_progress//400 queued//370",
                "completed/success/500 in_progress//30",
            ],
            says: &["the run is over"],
            ..base()
        },
        Scenario {
            name: "a job gets no runner, another failed",
            status: &["in_progress", "completed"],
            jobs: &["completed/failure/500 queued//370"],
            actions: &["cancel ok"],
            says: &["a job failed: not rerunning"],
            ..base()
        },
        Scenario {
            name: "a job gets no runner, another timed out",
            status: &["in_progress", "completed"],
            jobs: &["completed/timed_out/500 queued//370"],
            actions: &["cancel ok"],
            says: &["a job failed: not rerunning"],
            ..base()
        },
        Scenario {
            name: "a job gets no runner in every attempt",
            status: &[
                "in_progress",
                "completed",
                "queued",
                "in_progress",
                "completed",
                "queued",
                "in_progress",
                "completed",
            ],
            jobs: &[STRANDED],
            actions: &[
                "cancel ok",
                "rerun ok",
                "cancel ok",
                "rerun ok",
                "cancel ok",
            ],
            says: &["rerun twice already: not rerunning"],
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
            // A failed poll, a failed and a garbled jobs list, then as above, with a failed
            // request in each wait.
            status: &[
                "fail",
                "in_progress",
                "in_progress",
                "in_progress",
                "fail",
                "completed",
                "fail",
                "completed",
                "queued",
                "in_progress",
                "completed",
            ],
            jobs: &[
                "fail",
                "garbage",
                STRANDED,
                "completed/success/900 in_progress//30",
            ],
            cancel: &["fail", "ok"],
            rerun: &["fail", "ok"],
            actions: &["cancel fail", "cancel ok", "rerun fail", "rerun ok"],
            says: &["the run is over"],
            ..base()
        },
        Scenario {
            name: "the cancel can't be requested",
            status: &[
                "in_progress",
                "in_progress",
                "completed",
                "queued",
                "completed",
            ],
            jobs: &[STRANDED],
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
            status: &["in_progress", "completed"],
            jobs: &[STRANDED],
            rerun: &["fail"],
            actions: &["cancel ok", "rerun fail", "rerun fail", "rerun fail"],
            says: &["::warning::couldn't rerun the failed jobs of run 7: rerun them by hand"],
            ..base()
        },
        Scenario {
            name: "50 minutes are up",
            seconds: 3000,
            says: &["stopped watching after 50 minutes"],
            ..base()
        },
        Scenario {
            name: "50 minutes are up while the cancel is awaited",
            status: &["in_progress"],
            jobs: &[STRANDED],
            seconds: 2995,
            actions: &["cancel ok"],
            says: &["stopped watching after 50 minutes"],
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
    for (name, text) in [("gh", FAKE_GH), ("sleep", FAKE_SLEEP)] {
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
        ("jobs", s.jobs),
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

/// The request each logged call of a kind must have made.
fn request(kind: &str) -> Option<&'static str> {
    match kind {
        "status" => Some("api repos/o/r/actions/runs/7 --jq .status"),
        "jobs" => Some("api repos/o/r/actions/runs/7/jobs?filter=latest&per_page=100"),
        "cancel" => Some("run cancel 7 --repo o/r"),
        "rerun" => Some("run rerun 7 --failed --repo o/r"),
        _ => None,
    }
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
        s.rerun == ["fail"],
        "a warning only when the rerun can't be requested\n{context}"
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
        match request(what.split(' ').next().unwrap()) {
            Some(expected) => assert_eq!(args, expected, "{context}"),
            // Polls every 20 seconds, checks every 5 while waiting, tries again after 10.
            None => assert!(
                ["sleep 20", "sleep 5", "sleep 10"].contains(&what),
                "{what}\n{context}"
            ),
        }
    }
    if s.seconds < 3000 {
        assert_eq!(
            w.calls.first().map(String::as_str),
            Some("sleep 20"),
            "{context}"
        );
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
            // Alongside every CI and release run, from the start, for its first attempt.
            "  workflow_run:\n    workflows: [ci, release]\n    types: [requested]\n",
            "github.event.workflow_run.run_attempt == 1",
            // Above the 50 minutes it watches for, so it never times out.
            "    timeout-minutes: 60\n",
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
    assert!(
        rerun.contains("RUN: ${{ github.event.workflow_run.id }}")
            && !rerun.contains("head_branch"),
        "only the run's id reaches the script, through env"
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
