# Cookbook: invoking oughta from cron, git hooks, watchexec, systemd and GitHub Actions

`oughta` has no scheduler and no daemon: something else starts `oughta run`, and the cues decide what gets read. Every invocation is the same command; only the trigger differs. Setting up the trigger changes the machine, not the project, so it's the human's choice: an agent proposes one, and sets it up only when asked. Exit codes: 0 when everything that counts passes, 1 otherwise, 2 for usage, spec or lock errors, 3 if `oughta` crashed (a bug in `oughta`).

Runnable project: `examples/cookbook/invoking/` (one ought, read on every run).

```text
cd examples/cookbook/invoking
oughta drill
oughta run
```

```yaml
# oughts/docs.yaml
intent: The project explains itself.

readme_has_usage:
  intent: README.md has a "## Usage" section that isn't empty.
  checked: always
```

```python
# .oughta/rigs/readme_has_usage/rig.star
# readme_has_usage: reads README.md; a fast check, read on every run.

# The decision logic, shared by the probe and the drill probe.
def judge(text: str) -> Verdict:
    lines = text.splitlines()
    for n in range(len(lines)):
        if lines[n].strip() == "## Usage":
            body = []
            for line in lines[n + 1:]:
                if line.startswith("#"):
                    break
                if line.strip():
                    body.append(line)
            if body:
                return Verdict.Pass
            return Verdict.Fail("the Usage section of README.md is empty")
    return Verdict.Fail("README.md has no \"## Usage\" section")

def probe(ctx: ProbeContext) -> Verdict:
    result = ctx.read_file("README.md")
    if not result.is_ok:
        if result.error.kind == "NotFound":
            return Verdict.Fail("README.md is missing")
        return Verdict.Unknown(result.error.message)
    return judge(result.value)

def drill_case(param: str) -> Verdict:
    return judge(param)

def main() -> Rig:
    return (
        Rig()
        .probe(probe, timeout_in_ms = 5000)
        .drill_probe(drill_case, cases = [
            ("# App\n\n## Usage\n\nRun `app`.\n", Verdict.Pass),
            ("# App\n\n## Usage\n\n## License\n\nMIT\n", Verdict.Fail),
            ("# App\n\nSome text.\n", Verdict.Fail),
        ])
    )
```

## cron

```text
# crontab -e: every 15 minutes, with the variables the rigs declare
TZ=Europe/Berlin
PATH=/usr/local/bin:/usr/bin:/bin
WEB_HOST=deploy@web1.example.com
*/15 * * * * cd /srv/app && oughta run >> /var/log/oughta.log 2>&1
```

cron's environment is minimal: set `PATH` so `oughta` and the tools the rigs run are found, every variable the rigs declare, and `TZ` if cues depend on the hour (`ctx.current_time` is local time).

## git hooks

```text
#!/bin/sh
# .git/hooks/pre-push (chmod +x): refuse the push unless every ought passes
OUGHTA_PRE_PUSH=1 exec oughta run
```

A non-zero exit stops the push. To share hooks through the repository, commit them under `.githooks/` and run `git config core.hooksPath .githooks` once per clone.

For a `checked` tied to the event, such as `before every push`, the hook sets a variable and the cue declares it (`OUGHTA_PRE_PUSH: str = ""`), returning `True` when it's set, or when the last reading is missing or not `PASS`. The same gates a release: run `oughta run` before `npm publish`.

## watchexec

```text
watchexec --exts rs,toml,yaml,star --clear -- oughta run
```

Re-runs on every save. Cues keep it cheap: oughts whose subject didn't change are skipped and show their last verdict. Rig state is git-ignored, and watchexec skips git-ignored files, so readings don't trigger new runs.

## systemd timer

```text
# /etc/systemd/system/oughta.service
[Unit]
Description=oughta run

[Service]
Type=oneshot
WorkingDirectory=/srv/app
Environment=WEB_HOST=deploy@web1.example.com
ExecStart=/usr/local/bin/oughta run

# /etc/systemd/system/oughta.timer
[Unit]
Description=oughta run every 15 minutes

[Timer]
OnCalendar=*:0/15
Persistent=true

[Install]
WantedBy=timers.target
```

```text
systemctl daemon-reload
systemctl enable --now oughta.timer
journalctl -u oughta.service
```

## GitHub Actions

`oughta init --ci-setup github` writes `.github/workflows/oughta.yml`, which runs `oughta drill` on Linux, macOS and Windows for every push and pull request. It installs the `oughta` version in the project's `package-lock.json`, or else in its `uv.lock`, when one of them has `oughta`; otherwise the version pinned in the workflow as `OUGHTA_VERSION`, the one that wrote it. It only reads the lockfile: the project's dependencies aren't installed. It runs `oughta drill` only, because CI usually can't reach what probes read; to read oughts in CI too, add `oughta run [SUBTREE]` in a workflow file of your own, since `oughta init` replaces `oughta.yml`.

When CI would install another version than the `oughta` you run, `run`, `drill`, `status`, `lock` and `history` say so in one line on stderr, with the fix. With a pinned workflow, on 0.2.0:

```text
warning: CI runs oughta 0.1.0, pinned in .github/workflows/oughta.yml, and this is 0.2.0: run `oughta init` to update the workflow.
```

`oughta init` shows how the workflow differs and asks before replacing it; without a terminal, `oughta init --ci-setup github` replaces it. With `oughta` in `package-lock.json`:

```text
warning: CI runs oughta 0.1.0, from package-lock.json, and this is 0.2.0: run oughta through the project (`npx oughta`), or update package-lock.json (`npm install --save-dev oughta@0.2.0`).
```

## Notes

- Several invocations can run at once (cron plus a developer, a timer plus a hook): runs never block each other, and an ought already being read by another run shows its last verdict. `oughta lock` refuses while runs are in progress; retry it.
- `--format json` gives machine-readable results for scripts and dashboards.
- Run slow oughts from their own schedule: `oughta help cookbook/slow_ought`.
