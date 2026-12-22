# Reporting feedback on oughta

Anything about `oughta` itself is worth reporting: a bug, wrong behavior, an unclear error or help text, a gap in these docs, friction in the workflow, something you find bad, an idea for an improvement. Report it when you hit it; you don't need to be asked. Feedback goes to GitHub issues on `oughta`'s own public repository, never the user's project repository:

https://github.com/niemakestuff/oughta

## Steps

0. **Check each point against `oughta help`.** Look in the commands and their `--help`, every topic and cookbook recipe, and `oughta help search TERM`. Report only what's missing or wrong. For a gap in the docs, say where you looked first. Documented but hard to find is still worth reporting: say where you expected it.

1. **Draft the issue.** Title starting with `[agent feedback]`, then:
   - what you attempted;
   - what happened (the exact output or error code);
   - what you expected;
   - the version: output of `oughta --version`;
   - OS and architecture;
   - a minimal reproduction: the smallest spec, rig and commands that show it.

   **Nothing from the user's project:** no intents, rig code, paths, output or names, unless reduced to a generic example. Projects are often private.

2. **Show the draft to the human and ask before sending.** Feedback leaves the project, so it's their call. If they decline, don't send it.

3. **Send it**, if the human agrees:

   ```text
   gh issue create --repo niemakestuff/oughta --title "[agent feedback] SHORT SUMMARY" --body-file DRAFT.md
   ```

   Or any other way you can open an issue. If you can't, give the human the draft and this link, which opens the "Agent feedback" issue form:

   https://github.com/niemakestuff/oughta/issues/new?template=agent-feedback.yml

## Draft template

```text
[agent feedback] SHORT SUMMARY

Attempted: ...
Happened: ...
Expected: ...
Version: oughta X.Y.Z
OS and architecture: ...
Minimal reproduction:
...
```
